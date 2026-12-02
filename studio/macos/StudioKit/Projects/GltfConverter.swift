import Foundation

/// Turns a self-contained glTF (`.gltf` text, with its buffers and images
/// written inside as `data:` URIs) into the same model as one binary `.glb`
/// file. Nothing is changed but the packing: the buffers become the binary
/// chunk, and images given as `data:` URIs become views of it.
public enum GltfConverter {
    public enum Failure: Error, Equatable {
        /// Not a glTF 2 JSON document.
        case notGltf
        /// It needs files next to it: the `uri`s it names.
        case externalFiles([String])
    }

    public static func glb(fromGltf data: Data) throws -> Data {
        guard var root = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
            let asset = root["asset"] as? [String: Any], (asset["version"] as? String)?.hasPrefix("2") == true
        else { throw Failure.notGltf }

        // Everything it needs must be inside it.
        var external: [String] = []
        let buffers = root["buffers"] as? [[String: Any]] ?? []
        let images = root["images"] as? [[String: Any]] ?? []
        for entry in buffers + images {
            if let uri = entry["uri"] as? String, !uri.hasPrefix("data:") { external.append(uri) }
        }
        guard external.isEmpty else { throw Failure.externalFiles(external) }

        // The buffers, one after the other, each on a 4 byte boundary.
        var binary = Data()
        var offsets: [Int] = []
        for buffer in buffers {
            pad(&binary, with: 0)
            offsets.append(binary.count)
            guard let uri = buffer["uri"] as? String, let bytes = decode(uri) else {
                throw Failure.notGltf
            }
            binary.append(bytes)
        }
        var views = root["bufferViews"] as? [[String: Any]] ?? []
        for index in views.indices {
            let buffer = views[index]["buffer"] as? Int ?? 0
            guard offsets.indices.contains(buffer) else { throw Failure.notGltf }
            views[index]["buffer"] = 0
            views[index]["byteOffset"] = (views[index]["byteOffset"] as? Int ?? 0) + offsets[buffer]
        }
        // An image written as a data: URI becomes a view of the binary chunk.
        var packedImages = images
        for index in packedImages.indices {
            guard let uri = packedImages[index]["uri"] as? String, let bytes = decode(uri) else { continue }
            pad(&binary, with: 0)
            views.append(["buffer": 0, "byteOffset": binary.count, "byteLength": bytes.count])
            binary.append(bytes)
            packedImages[index]["uri"] = nil
            packedImages[index]["bufferView"] = views.count - 1
            packedImages[index]["mimeType"] = mimeType(uri) ?? packedImages[index]["mimeType"]
        }
        pad(&binary, with: 0)
        if !binary.isEmpty { root["buffers"] = [["byteLength": binary.count]] } else { root["buffers"] = nil }
        if !views.isEmpty { root["bufferViews"] = views }
        if !packedImages.isEmpty { root["images"] = packedImages }

        var json = try JSONSerialization.data(withJSONObject: root, options: [.sortedKeys])
        pad(&json, with: 0x20)
        var out = Data()
        let total = 12 + 8 + json.count + (binary.isEmpty ? 0 : 8 + binary.count)
        append(&out, "glTF")
        append(&out, UInt32(2))
        append(&out, UInt32(total))
        append(&out, UInt32(json.count))
        append(&out, "JSON")
        out.append(json)
        if !binary.isEmpty {
            append(&out, UInt32(binary.count))
            append(&out, "BIN\0")
            out.append(binary)
        }
        return out
    }

    /// The bytes of a `data:…;base64,…` URI.
    private static func decode(_ uri: String) -> Data? {
        guard uri.hasPrefix("data:"), let comma = uri.firstIndex(of: ","),
            uri[..<comma].hasSuffix(";base64")
        else { return nil }
        return Data(base64Encoded: String(uri[uri.index(after: comma)...]))
    }

    private static func mimeType(_ uri: String) -> String? {
        guard let colon = uri.firstIndex(of: ":"), let semicolon = uri.firstIndex(of: ";") else { return nil }
        let type = String(uri[uri.index(after: colon)..<semicolon])
        return type.isEmpty ? nil : type
    }

    private static func pad(_ data: inout Data, with byte: UInt8) {
        while data.count % 4 != 0 { data.append(byte) }
    }

    private static func append(_ data: inout Data, _ value: UInt32) {
        withUnsafeBytes(of: value.littleEndian) { data.append(contentsOf: $0) }
    }

    private static func append(_ data: inout Data, _ text: String) {
        data.append(Data(text.utf8))
    }
}
