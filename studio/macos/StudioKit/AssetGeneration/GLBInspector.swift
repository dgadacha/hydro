import Foundation
import simd

/// What a binary glTF file holds, read without the engine: enough to tell
/// whether Hydro can show it, and how big it is.
public struct GLBReport: Equatable, Sendable {
    public var triangles = 0
    /// Size of the model in meters, scene transforms applied. Nil without geometry.
    public var size: SIMD3<Double>?
    public var materials = 0
    /// MIME type of each texture image, in file order.
    public var imageTypes: [String] = []
    public var extensionsRequired: [String] = []
    /// Why Hydro would not show this file. Empty when it can.
    public var problems: [String] = []

    public var isUsable: Bool { problems.isEmpty }
}

public enum GLBInspector {
    /// Extensions the engine (Bevy 0.20) cannot read.
    static let unsupportedExtensions: [String: String] = [
        "KHR_draco_mesh_compression": "Draco mesh compression",
        "EXT_meshopt_compression": "meshopt compression",
        "KHR_texture_basisu": "Basis Universal textures",
    ]
    /// Texture formats the Hydro runtime decodes today.
    static let supportedImageTypes: Set<String> = ["image/png"]

    public static func inspect(_ url: URL) throws -> GLBReport {
        try inspect(Data(contentsOf: url, options: .mappedIfSafe))
    }

    public static func inspect(_ data: Data) throws -> GLBReport {
        let json = try jsonChunk(of: data)
        var report = GLBReport()
        let accessors = json["accessors"] as? [[String: Any]] ?? []
        let meshes = json["meshes"] as? [[String: Any]] ?? []
        let nodes = json["nodes"] as? [[String: Any]] ?? []
        report.materials = (json["materials"] as? [Any])?.count ?? 0
        report.extensionsRequired = json["extensionsRequired"] as? [String] ?? []

        // Triangles and local bounds of each mesh.
        var meshBounds: [(min: SIMD3<Double>, max: SIMD3<Double>)?] = []
        for mesh in meshes {
            var low: SIMD3<Double>?
            var high: SIMD3<Double>?
            for primitive in mesh["primitives"] as? [[String: Any]] ?? [] {
                let mode = primitive["mode"] as? Int ?? 4
                let attributes = primitive["attributes"] as? [String: Any] ?? [:]
                let position = (attributes["POSITION"] as? Int).flatMap { accessors[safe: $0] }
                if mode == 4 {
                    let count = (primitive["indices"] as? Int).flatMap { accessors[safe: $0]?["count"] as? Int }
                        ?? position?["count"] as? Int ?? 0
                    report.triangles += count / 3
                }
                if let position, let mn = vector(position["min"]), let mx = vector(position["max"]) {
                    low = low.map { simd_min($0, mn) } ?? mn
                    high = high.map { simd_max($0, mx) } ?? mx
                }
            }
            meshBounds.append(low.flatMap { l in high.map { (l, $0) } })
        }

        // Bounds in the scene: each mesh through the transforms of its nodes.
        var low: SIMD3<Double>?
        var high: SIMD3<Double>?
        func visit(_ index: Int, _ parent: simd_double4x4, _ depth: Int) {
            guard depth < 64, let node = nodes[safe: index] else { return }
            let world = parent * localMatrix(node)
            if let mesh = node["mesh"] as? Int, let bounds = meshBounds[safe: mesh] ?? nil {
                for corner in 0..<8 {
                    let p = SIMD3(
                        corner & 1 == 0 ? bounds.min.x : bounds.max.x, corner & 2 == 0 ? bounds.min.y : bounds.max.y,
                        corner & 4 == 0 ? bounds.min.z : bounds.max.z)
                    let w = world * SIMD4(p, 1)
                    let point = SIMD3(w.x, w.y, w.z)
                    low = low.map { simd_min($0, point) } ?? point
                    high = high.map { simd_max($0, point) } ?? point
                }
            }
            for child in node["children"] as? [Int] ?? [] { visit(child, world, depth + 1) }
        }
        let scenes = json["scenes"] as? [[String: Any]] ?? []
        let sceneIndex = json["scene"] as? Int ?? 0
        let roots = scenes[safe: sceneIndex]?["nodes"] as? [Int] ?? Array(nodes.indices)
        for root in roots { visit(root, matrix_identity_double4x4, 0) }
        if let low, let high { report.size = high - low }

        // Textures.
        for image in json["images"] as? [[String: Any]] ?? [] {
            if let uri = image["uri"] as? String, !uri.hasPrefix("data:") {
                report.problems.append("A texture is a separate file (\(uri)); Hydro needs it inside the .glb.")
                continue
            }
            let type = image["mimeType"] as? String ?? dataURIType(image["uri"] as? String) ?? "unknown"
            report.imageTypes.append(type)
        }
        for type in Set(report.imageTypes).sorted() where !supportedImageTypes.contains(type) {
            report.problems.append("Textures in \(type) cannot be shown by Hydro yet; only PNG can.")
        }
        for name in report.extensionsRequired {
            if let label = unsupportedExtensions[name] { report.problems.append("Hydro cannot read \(label) (\(name)).") }
        }
        if report.triangles == 0 { report.problems.append("The file has no triangles to show.") }
        return report
    }

    struct FormatError: Error, LocalizedError {
        let errorDescription: String?
    }

    private static func jsonChunk(of data: Data) throws -> [String: Any] {
        func word(_ offset: Int) -> UInt32? {
            guard offset + 4 <= data.count else { return nil }
            return data.withUnsafeBytes { $0.loadUnaligned(fromByteOffset: offset, as: UInt32.self) }
        }
        guard word(0) == 0x4654_6C67, word(4) == 2 else { throw FormatError(errorDescription: "This is not a binary glTF 2.0 file (.glb).") }
        guard let length = word(12), word(16) == 0x4E4F_534A, 20 + Int(length) <= data.count,
            let json = try? JSONSerialization.jsonObject(with: data.subdata(in: 20..<(20 + Int(length)))) as? [String: Any]
        else { throw FormatError(errorDescription: "The .glb file is damaged: its description cannot be read.") }
        return json
    }

    private static func vector(_ value: Any?) -> SIMD3<Double>? {
        guard let array = value as? [Any], array.count >= 3 else { return nil }
        let numbers = array.prefix(3).compactMap { ($0 as? NSNumber)?.doubleValue }
        return numbers.count == 3 ? SIMD3(numbers[0], numbers[1], numbers[2]) : nil
    }

    private static func localMatrix(_ node: [String: Any]) -> simd_double4x4 {
        if let m = node["matrix"] as? [Any], m.count == 16 {
            let v = m.compactMap { ($0 as? NSNumber)?.doubleValue }
            if v.count == 16 {
                return simd_double4x4(
                    SIMD4(v[0], v[1], v[2], v[3]), SIMD4(v[4], v[5], v[6], v[7]), SIMD4(v[8], v[9], v[10], v[11]),
                    SIMD4(v[12], v[13], v[14], v[15]))
            }
        }
        let t = vector(node["translation"]) ?? .zero
        let s = vector(node["scale"]) ?? SIMD3(1, 1, 1)
        var r = simd_quatd(ix: 0, iy: 0, iz: 0, r: 1)
        if let q = node["rotation"] as? [Any], q.count == 4 {
            let v = q.compactMap { ($0 as? NSNumber)?.doubleValue }
            if v.count == 4 { r = simd_quatd(ix: v[0], iy: v[1], iz: v[2], r: v[3]) }
        }
        var m = simd_double4x4(r)
        m.columns.0 *= s.x
        m.columns.1 *= s.y
        m.columns.2 *= s.z
        m.columns.3 = SIMD4(t, 1)
        return m
    }

    private static func dataURIType(_ uri: String?) -> String? {
        guard let uri, uri.hasPrefix("data:"), let end = uri.firstIndex(of: ";") else { return nil }
        return String(uri[uri.index(uri.startIndex, offsetBy: 5)..<end])
    }
}

extension Array {
    fileprivate subscript(safe index: Int) -> Element? { indices.contains(index) ? self[index] : nil }
}
