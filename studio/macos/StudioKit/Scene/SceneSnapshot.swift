import Foundation

/// Any JSON value. Components the editor does not know are still shown.
public enum JSONValue: Codable, Equatable, Sendable {
    case null
    case bool(Bool)
    case number(Double)
    case string(String)
    case array([JSONValue])
    case object([String: JSONValue])

    public init(from decoder: Decoder) throws {
        let container = try decoder.singleValueContainer()
        if container.decodeNil() {
            self = .null
        } else if let value = try? container.decode(Bool.self) {
            self = .bool(value)
        } else if let value = try? container.decode(Double.self) {
            self = .number(value)
        } else if let value = try? container.decode(String.self) {
            self = .string(value)
        } else if let value = try? container.decode([JSONValue].self) {
            self = .array(value)
        } else {
            self = .object(try container.decode([String: JSONValue].self))
        }
    }

    public func encode(to encoder: Encoder) throws {
        var container = encoder.singleValueContainer()
        switch self {
        case .null: try container.encodeNil()
        case .bool(let value): try container.encode(value)
        case .number(let value): try container.encode(value)
        case .string(let value): try container.encode(value)
        case .array(let value): try container.encode(value)
        case .object(let value): try container.encode(value)
        }
    }

    /// The value found by walking object keys and list positions, if any.
    public func value(at path: [String]) -> JSONValue? {
        var current = self
        for key in path {
            switch current {
            case .object(let fields):
                guard let next = fields[key] else { return nil }
                current = next
            case .array(let items):
                guard let index = Int(key), items.indices.contains(index) else { return nil }
                current = items[index]
            default:
                return nil
            }
        }
        return current
    }

    public var number: Double? {
        if case .number(let value) = self { return value }
        return nil
    }

    public var string: String? {
        if case .string(let value) = self { return value }
        return nil
    }

    /// The path an asset reference shows (ADR 0007): a plain path, or the
    /// path a reference by identifier had when it was last saved. Only the
    /// engine finds the file; this is for display and choice lists.
    public var assetPath: String? {
        switch self {
        case .string(let path): return path
        case .object(let fields):
            guard case .string? = fields["asset"] else { return nil }
            return fields["path"]?.string ?? ""
        default: return nil
        }
    }

    public var bool: Bool? {
        if case .bool(let value) = self { return value }
        return nil
    }

    public var object: [String: JSONValue]? {
        if case .object(let value) = self { return value }
        return nil
    }

    public var numbers: [Double]? {
        guard case .array(let items) = self else { return nil }
        let values = items.compactMap { item -> Double? in
            if case .number(let value) = item { return value }
            return nil
        }
        return values.count == items.count ? values : nil
    }

    /// Short text for a property row.
    public var display: String {
        switch self {
        case .null: "None"
        case .bool(let value): value ? "Yes" : "No"
        case .number(let value): Self.format(value)
        case .string(let value): value
        case .array(let items): items.map(\.display).joined(separator: ", ")
        case .object(let fields):
            fields.sorted { $0.key < $1.key }.map { "\($0.key): \($0.value.display)" }.joined(separator: ", ")
        }
    }

    static func format(_ value: Double) -> String {
        DS.formatNumber(value)
    }
}

/// One object of the scene, as stored in the scene file.
public struct SceneObject: Decodable, Equatable, Identifiable, Sendable {
    public let id: UUID
    public let name: String
    public let parent: UUID?
    public let active: Bool
    public let components: [String: JSONValue]

    /// Component names, Transform first, then alphabetical.
    public var componentNames: [String] {
        components.keys.sorted { a, b in
            if a == "Transform" || b == "Transform" { return a == "Transform" && b != "Transform" }
            return a < b
        }
    }

    public var transform: TransformValues {
        TransformValues(components["Transform"])
    }

    /// False only when the component is there and switched off.
    public func isEnabled(_ component: String) -> Bool {
        components[component]?.value(at: ["enabled"])?.bool != false
    }

    /// SF Symbol that tells what the object is for, at a glance: its camera
    /// or light, else its main behavior, else its shape. An empty object
    /// with children is a group: a folder.
    public func systemImage(hasChildren: Bool) -> String {
        role.systemImage == Self.empty && hasChildren ? "folder" : role.systemImage
    }

    public var systemImage: String { role.systemImage }

    private static let empty = "circle.dotted"

    /// Words VoiceOver reads for the kind of object.
    public var kind: String { role.kind }

    /// The kind of object as the inspector names it: a group when it is an
    /// empty object with children.
    public func kind(hasChildren: Bool) -> String {
        role.systemImage == Self.empty && hasChildren ? "Group" : role.kind
    }

    private var role: (systemImage: String, kind: String) {
        // The first match wins: a mesh with a Score shows a number, not a cube.
        let roles: [(component: String, systemImage: String, kind: String)] = [
            ("Camera", "video", "Camera"),
            ("DirectionalLight", "sun.max", "Light"),
            ("FirstPersonController", "figure.walk", "Character"),
            ("CharacterMotor", "figure.walk", "Character"),
            ("UIText", "textformat", "Text"),
            ("Crosshair", "plus.viewfinder", "Crosshair"),
            ("GameFlow", "flag.checkered", "Game Flow"),
            ("Timer", "timer", "Timer"),
            ("Score", "number", "Score"),
            ("KillZone", "xmark.octagon", "Kill Zone"),
            ("Checkpoint", "flag", "Checkpoint"),
            ("Interactable", "hand.tap", "Interactable"),
            ("MeshRenderer", "cube", "Mesh"),
            ("Collider", "square.dashed", "Collider"),
        ]
        if let match = roles.first(where: { components[$0.component] != nil }) {
            return (match.systemImage, match.kind)
        }
        return (Self.empty, "Empty object")
    }
}

/// Position, rotation in degrees and scale of an object.
public struct TransformValues: Equatable, Sendable {
    public var position: [Double] = [0, 0, 0]
    public var rotationDegrees: [Double] = [0, 0, 0]
    public var scale: [Double] = [1, 1, 1]

    public init(_ value: JSONValue?) {
        guard case .object(let fields)? = value else { return }
        if let numbers = fields["position"]?.numbers, numbers.count == 3 { position = numbers }
        if let numbers = fields["scale"]?.numbers, numbers.count == 3 { scale = numbers }
        if let q = fields["rotation"]?.numbers, q.count == 4 {
            rotationDegrees = Self.eulerDegrees(x: q[0], y: q[1], z: q[2], w: q[3])
        }
    }

    /// Euler angles in degrees for a quaternion, applied in Y, X, Z order
    /// (yaw, pitch, roll), the order the engine uses.
    public static func eulerDegrees(x: Double, y: Double, z: Double, w: Double) -> [Double] {
        let length = (x * x + y * y + z * z + w * w).squareRoot()
        guard length > 0 else { return [0, 0, 0] }
        let (x, y, z, w) = (x / length, y / length, z / length, w / length)
        let sinPitch = max(-1, min(1, 2 * (w * x - y * z)))
        let pitch = asin(sinPitch)
        let yaw: Double
        let roll: Double
        if abs(sinPitch) > 0.999_999 {
            // Looking straight up or down: yaw and roll turn around the same axis.
            yaw = atan2(2 * (w * y - x * z), 1 - 2 * (y * y + z * z))
            roll = 0
        } else {
            yaw = atan2(2 * (x * z + w * y), 1 - 2 * (x * x + y * y))
            roll = atan2(2 * (x * y + w * z), 1 - 2 * (x * x + z * z))
        }
        // A half turn is 180, never -180: the same angle, shown as typed.
        return [pitch, yaw, roll].map { $0 * 180 / .pi }.map { $0 <= -179.9995 ? 180 : $0 }
    }
}

/// An object and its children, in file order.
public struct SceneNode: Identifiable, Equatable, Sendable {
    public let object: SceneObject
    /// Nil for a leaf, so that the outline shows no disclosure triangle.
    public let children: [SceneNode]?

    public var id: UUID { object.id }
}

/// What the engine reports about the open scene.
public struct SceneSnapshot: Decodable, Equatable, Sendable {
    public struct Project: Decodable, Equatable, Sendable {
        public let name: String
    }

    public struct Scene: Decodable, Equatable, Sendable {
        public let id: String
        public let name: String
        public let objects: [SceneObject]
    }

    public let revision: UInt64
    /// The scene differs from its file.
    public let modified: Bool
    /// Name of the step Undo would revert, if any.
    public let undoLabel: String?
    public let redoLabel: String?
    public let project: Project
    public let scene: Scene
    /// Links that will not run as written. Absent from older engines.
    public let bindingProblems: [BindingProblem]?

    /// What is wrong with a link of an object, if anything.
    public func bindingProblem(of object: UUID, at index: Int) -> String? {
        bindingProblems?.first { $0.object == object && $0.index == index }?.message
    }

    public static func decode(_ json: String) throws -> SceneSnapshot {
        try JSONDecoder().decode(SceneSnapshot.self, from: Data(json.utf8))
    }

    public func object(_ id: UUID?) -> SceneObject? {
        guard let id else { return nil }
        return scene.objects.first { $0.id == id }
    }

    /// Root objects with their descendants. An object whose parent is missing
    /// is shown at the root rather than hidden.
    public var roots: [SceneNode] {
        let ids = Set(scene.objects.map(\.id))
        var childrenOf: [UUID: [SceneObject]] = [:]
        var top: [SceneObject] = []
        for object in scene.objects {
            if let parent = object.parent, ids.contains(parent), parent != object.id {
                childrenOf[parent, default: []].append(object)
            } else {
                top.append(object)
            }
        }
        func node(_ object: SceneObject, depth: Int) -> SceneNode {
            // The engine refuses cycles; the depth limit only guards the UI.
            let children = depth < 256 ? (childrenOf[object.id] ?? []).map { node($0, depth: depth + 1) } : []
            return SceneNode(object: object, children: children.isEmpty ? nil : children)
        }
        return top.map { node($0, depth: 0) }
    }

    /// Roots restricted to the objects whose name contains `query`, with
    /// their ancestors kept so that the hierarchy stays readable.
    public func roots(matching query: String) -> [SceneNode] {
        let needle = query.trimmingCharacters(in: .whitespaces).lowercased()
        guard !needle.isEmpty else { return roots }
        func filter(_ node: SceneNode) -> SceneNode? {
            let kept = (node.children ?? []).compactMap(filter)
            guard node.object.name.lowercased().contains(needle) || !kept.isEmpty else { return nil }
            return SceneNode(object: node.object, children: kept.isEmpty ? nil : kept)
        }
        return roots.compactMap(filter)
    }
}
