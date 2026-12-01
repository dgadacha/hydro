import Foundation

/// One edit of the scene, as the engine reads it (crates/engine-core/src/commands.rs).
///
/// A command names the single thing that changes: setting the X position
/// sends the path `["position", "0"]` and one number.
public enum SceneCommand: Equatable, Sendable, Encodable {
    /// `id` left out: the engine picks one and reports it.
    case createObject(id: UUID? = nil, name: String, parent: UUID?, components: [String: JSONValue])
    case deleteObjects([UUID])
    case duplicateObjects([UUID])
    case rename(UUID, String)
    case setActive(UUID, Bool)
    /// Moves an object under `parent` (nil for the root), before `before` or at the end.
    case reparent(UUID, parent: UUID?, before: UUID?)
    case setProperty(UUID, component: String, path: [String], value: JSONValue)
    /// `value` nil gives the component its default data.
    case addComponent(UUID, component: String, value: JSONValue?)
    case removeComponent(UUID, component: String)
    /// Adds a link at the end of the links of an object.
    case addBinding(UUID, EventLink)
    /// Removes the link at this position in the links of an object.
    case removeBinding(UUID, index: Int)

    private enum Key: String, CodingKey {
        case type, id, ids, name, parent, before, components, component, path, value, active, binding, index
    }

    public func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: Key.self)
        switch self {
        case .createObject(let id, let name, let parent, let components):
            try container.encode("createObject", forKey: .type)
            try container.encodeIfPresent(id.map { $0.uuidString.lowercased() }, forKey: .id)
            try container.encode(name, forKey: .name)
            try container.encode(parent, forKey: .parent)
            try container.encode(components, forKey: .components)
        case .deleteObjects(let ids):
            try container.encode("deleteObjects", forKey: .type)
            try container.encode(ids, forKey: .ids)
        case .duplicateObjects(let ids):
            try container.encode("duplicateObjects", forKey: .type)
            try container.encode(ids, forKey: .ids)
        case .rename(let id, let name):
            try container.encode("rename", forKey: .type)
            try container.encode(id, forKey: .id)
            try container.encode(name, forKey: .name)
        case .setActive(let id, let active):
            try container.encode("setActive", forKey: .type)
            try container.encode(id, forKey: .id)
            try container.encode(active, forKey: .active)
        case .reparent(let id, let parent, let before):
            try container.encode("reparent", forKey: .type)
            try container.encode(id, forKey: .id)
            try container.encode(parent, forKey: .parent)
            try container.encode(before, forKey: .before)
        case .setProperty(let id, let component, let path, let value):
            try container.encode("setProperty", forKey: .type)
            try container.encode(id, forKey: .id)
            try container.encode(component, forKey: .component)
            try container.encode(path, forKey: .path)
            try container.encode(value, forKey: .value)
        case .addComponent(let id, let component, let value):
            try container.encode("addComponent", forKey: .type)
            try container.encode(id, forKey: .id)
            try container.encode(component, forKey: .component)
            try container.encodeIfPresent(value, forKey: .value)
        case .removeComponent(let id, let component):
            try container.encode("removeComponent", forKey: .type)
            try container.encode(id, forKey: .id)
            try container.encode(component, forKey: .component)
        case .addBinding(let id, let binding):
            try container.encode("addBinding", forKey: .type)
            try container.encode(id, forKey: .id)
            try container.encode(binding, forKey: .binding)
        case .removeBinding(let id, let index):
            try container.encode("removeBinding", forKey: .type)
            try container.encode(id, forKey: .id)
            try container.encode(index, forKey: .index)
        }
    }
}

/// A group of commands that the engine applies as one undoable step.
public struct SceneTransaction: Equatable, Sendable, Encodable {
    /// Shown in the Edit menu: "Undo Rename".
    public let label: String
    public let commands: [SceneCommand]

    public init(_ label: String, _ commands: [SceneCommand]) {
        self.label = label
        self.commands = commands
    }

    public func json() throws -> String {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        return String(decoding: try encoder.encode(self), as: UTF8.self)
    }
}

/// What the engine answers to a transaction.
public struct TransactionResult: Equatable, Sendable, Decodable {
    public let revision: UInt64
    public let created: [UUID]
    public let deleted: [UUID]

    public static func decode(_ json: String) throws -> TransactionResult {
        try JSONDecoder().decode(TransactionResult.self, from: Data(json.utf8))
    }
}

/// Ready-made objects of the Object menu.
public struct ObjectPreset: Identifiable, Equatable, Sendable {
    public let id: String
    public let title: String
    public let systemImage: String
    public let components: [String: JSONValue]

    private static func mesh(_ primitive: String) -> [String: JSONValue] {
        [
            "MeshRenderer": .object([
                "mesh": .object(["primitive": .string(primitive)]),
                "color": .array([.number(0.8), .number(0.8), .number(0.8), .number(1)]),
            ])
        ]
    }

    public static let all: [ObjectPreset] = [
        ObjectPreset(id: "empty", title: "Empty", systemImage: "circle.dotted", components: [:]),
        ObjectPreset(id: "cube", title: "Cube", systemImage: "cube", components: mesh("cube")),
        ObjectPreset(id: "sphere", title: "Sphere", systemImage: "circle", components: mesh("sphere")),
        ObjectPreset(id: "plane", title: "Plane", systemImage: "square", components: mesh("plane")),
        ObjectPreset(id: "capsule", title: "Capsule", systemImage: "capsule", components: mesh("capsule")),
        ObjectPreset(id: "cylinder", title: "Cylinder", systemImage: "cylinder", components: mesh("cylinder")),
        // An empty component takes the defaults of the engine.
        ObjectPreset(id: "camera", title: "Camera", systemImage: "video", components: ["Camera": .object([:])]),
        ObjectPreset(
            id: "light", title: "Directional Light", systemImage: "sun.max",
            components: ["DirectionalLight": .object([:])]),
    ]

    /// An object that shows a model file of the project.
    public static func model(path: String) -> ObjectPreset {
        let name = ((path as NSString).lastPathComponent as NSString).deletingPathExtension
        return ObjectPreset(
            id: "model:\(path)", title: name.isEmpty ? "Model" : name, systemImage: "cube.transparent",
            components: [
                "MeshRenderer": .object([
                    "mesh": .object(["model": .string(path)]),
                    "color": .array([.number(1), .number(1), .number(1), .number(1)]),
                ])
            ])
    }
}

extension SceneSnapshot {
    /// Ids without the ones whose ancestor is also in the list: acting on a
    /// parent already acts on its children.
    public func roots(of ids: [UUID]) -> [UUID] {
        let chosen = Set(ids)
        let parents = Dictionary(uniqueKeysWithValues: scene.objects.map { ($0.id, $0.parent) })
        return ids.filter { id in
            var current = parents[id] ?? nil
            var steps = 0
            while let ancestor = current, steps <= scene.objects.count {
                if chosen.contains(ancestor) { return false }
                current = parents[ancestor] ?? nil
                steps += 1
            }
            return true
        }
    }

    /// The commands that put `ids` under a new empty object `group`, named
    /// `name`, in one step. The group takes the place of the first of them
    /// in the list, under their parent when they share one, at the root
    /// otherwise. Nothing moves in the world. Nil when nothing is selected.
    public func groupCommands(_ ids: [UUID], group: UUID, name: String) -> [SceneCommand]? {
        let chosen = Set(roots(of: ids))
        // In list order, not in the order they were selected.
        let members = scene.objects.filter { chosen.contains($0.id) }
        guard let first = members.first else { return nil }
        let parents = Set(members.map(\.parent))
        let parent = parents.count == 1 ? first.parent : nil
        var commands: [SceneCommand] = [
            .createObject(id: group, name: name, parent: parent, components: [:]),
            .reparent(group, parent: parent, before: parents.count == 1 ? first.id : nil),
        ]
        commands += members.map { .reparent($0.id, parent: group, before: nil) }
        return commands
    }

    /// Siblings of an object, itself included, in display order.
    public func siblings(of id: UUID) -> [SceneObject] {
        guard let object = object(id) else { return [] }
        return scene.objects.filter { $0.parent == object.parent }
    }

    /// The command that moves an object one place up or down among its
    /// siblings, or nil at the end of the list.
    public func moveCommand(_ id: UUID, up: Bool) -> SceneCommand? {
        guard let object = object(id) else { return nil }
        let family = siblings(of: id)
        guard let index = family.firstIndex(where: { $0.id == id }) else { return nil }
        if up {
            guard index > 0 else { return nil }
            return .reparent(id, parent: object.parent, before: family[index - 1].id)
        }
        guard index + 1 < family.count else { return nil }
        // Before the sibling after the next one, or at the end.
        let before = index + 2 < family.count ? family[index + 2].id : nil
        return .reparent(id, parent: object.parent, before: before)
    }
}
