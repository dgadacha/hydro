import Foundation

/// The engine's description of the built-in components
/// (crates/engine-core/src/catalog.rs). The inspector is built from it.
public struct ComponentCatalog: Decodable, Equatable, Sendable {
    public static let supportedVersion = 20

    public let version: Int
    public let components: [ComponentInfo]
    /// Name of the component that holds the links of an object. It is not
    /// shown as a component: its links appear under each behavior.
    public let bindingsComponent: String?

    public static let empty = ComponentCatalog(version: supportedVersion, components: [], bindingsComponent: nil)

    public static func decode(_ json: String) throws -> ComponentCatalog {
        try JSONDecoder().decode(ComponentCatalog.self, from: Data(json.utf8))
    }

    public func component(_ name: String) -> ComponentInfo? {
        components.first { $0.name == name }
    }

    /// A value of the running game an interface can show, `Component.key`.
    public struct LiveChoice: Equatable, Sendable {
        public let value: String
        public let label: String

        public init(value: String, label: String) {
            self.value = value
            self.label = label
        }
    }

    /// The live values of the behaviors `components` holds, in catalog
    /// order: what a UI Text can follow on that object.
    public func liveChoices(for components: [String: JSONValue]) -> [LiveChoice] {
        self.components
            .filter { components[$0.name] != nil }
            .flatMap { info in
                info.live.map { LiveChoice(value: "\(info.name).\($0.key)", label: "\(info.title) › \($0.label)") }
            }
    }

    /// Components an object does not have yet, grouped by category in
    /// catalog order, filtered by a search text.
    public func addable(to present: Set<String>, matching query: String = "") -> [(category: String, items: [ComponentInfo])] {
        let needle = query.trimmingCharacters(in: .whitespaces).lowercased()
        let candidates = components.filter { info in
            info.removable && !present.contains(info.name)
                && (needle.isEmpty || info.title.lowercased().contains(needle)
                    || info.description.lowercased().contains(needle)
                    || info.synonyms.contains { $0.lowercased().contains(needle) })
        }
        var order: [String] = []
        var groups: [String: [ComponentInfo]] = [:]
        for info in candidates {
            if groups[info.category] == nil { order.append(info.category) }
            groups[info.category, default: []].append(info)
        }
        return order.map { ($0, groups[$0] ?? []) }
    }
}

public struct ComponentInfo: Decodable, Equatable, Identifiable, Sendable {
    /// Stable public identifier of the component, such as `hydro.health`.
    public let stableID: String
    public let version: Int
    /// Key of the component in the `components` table of an object.
    public let name: String
    public let title: String
    public let category: String
    public let description: String
    public let `default`: JSONValue
    public let requires: [String]
    public let removable: Bool
    /// A behavior can be switched off without being removed.
    public let behavior: Bool
    public let synonyms: [String]
    public let fields: [FieldInfo]
    /// Values that only exist while the game runs.
    public let live: [LiveInfo]
    public let events: [SignalInfo]
    public let actions: [SignalInfo]
    /// Values computed from properties, shown read-only.
    public let readouts: [ReadoutInfo]
    /// Named sets of values the component can be switched to.
    public let presets: PresetInfo?
    /// Sections shown open in the inspector, besides the first one.
    public let openSections: [String]

    public var id: String { name }

    /// The option `value` of the choice at `path`, when that field is a choice.
    public func choiceOption(at path: [String], value: String) -> ChoiceOption? {
        guard let field = fields.first(where: { $0.path == path }), case .choice(let options) = field.kind else {
            return nil
        }
        return options.first { $0.value == value }
    }

    /// The properties shown before any section, then each section in the
    /// order its first property appears.
    public var groups: [FieldGroup] {
        var order: [String?] = []
        var groups: [String?: [FieldInfo]] = [:]
        for field in fields {
            if groups[field.section] == nil { order.append(field.section) }
            groups[field.section, default: []].append(field)
        }
        // Ungrouped properties come first wherever the catalog lists them.
        return (order.filter { $0 == nil } + order.filter { $0 != nil }).map {
            FieldGroup(section: $0, fields: groups[$0] ?? [])
        }
    }

    private enum Key: String, CodingKey {
        case id, version, name, title, category, description, `default`, requires, removable, behavior, synonyms
        case fields, live, events, actions, readouts, presets, openSections
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: Key.self)
        name = try container.decode(String.self, forKey: .name)
        stableID = try container.decodeIfPresent(String.self, forKey: .id) ?? name
        version = try container.decodeIfPresent(Int.self, forKey: .version) ?? 1
        title = try container.decode(String.self, forKey: .title)
        category = try container.decode(String.self, forKey: .category)
        description = try container.decode(String.self, forKey: .description)
        `default` = try container.decode(JSONValue.self, forKey: .default)
        requires = try container.decodeIfPresent([String].self, forKey: .requires) ?? []
        removable = try container.decodeIfPresent(Bool.self, forKey: .removable) ?? true
        behavior = try container.decodeIfPresent(Bool.self, forKey: .behavior) ?? false
        synonyms = try container.decodeIfPresent([String].self, forKey: .synonyms) ?? []
        fields = try container.decodeIfPresent([FieldInfo].self, forKey: .fields) ?? []
        live = try container.decodeIfPresent([LiveInfo].self, forKey: .live) ?? []
        events = try container.decodeIfPresent([SignalInfo].self, forKey: .events) ?? []
        actions = try container.decodeIfPresent([SignalInfo].self, forKey: .actions) ?? []
        readouts = try container.decodeIfPresent([ReadoutInfo].self, forKey: .readouts) ?? []
        presets = try container.decodeIfPresent(PresetInfo.self, forKey: .presets)
        openSections = try container.decodeIfPresent([String].self, forKey: .openSections) ?? []
    }
}

/// The properties of one section of a component, or the ungrouped ones.
public struct FieldGroup: Equatable, Identifiable, Sendable {
    public let section: String?
    public let fields: [FieldInfo]
    public var id: String { section ?? "" }
}

/// A value computed from properties of a component, read-only.
public struct ReadoutInfo: Decodable, Equatable, Identifiable, Sendable {
    public let label: String
    public let unit: String
    public let section: String
    public let formula: String
    /// Where the inputs of the formula live inside the component data.
    public let inputs: [[String]]
    public let help: String
    public var id: String { label }

    /// The value for this component data, or nil when an input is missing,
    /// the formula is unknown or the result is not a number.
    public func value(in data: JSONValue?) -> Double? {
        let numbers = inputs.compactMap { data?.value(at: $0)?.number }
        guard numbers.count == inputs.count, numbers.count == 2, numbers[1] != 0 else { return nil }
        let (a, b) = (numbers[0], numbers[1])
        switch formula {
        case "jumpHeight": return a * a / (2 * b)
        case "jumpDuration": return 2 * a / b
        default: return nil
        }
    }
}

/// The named sets of values of a component. The engine writes the values
/// when one is chosen and switches to `custom` when one is changed by hand.
public struct PresetInfo: Decodable, Equatable, Sendable {
    public struct Value: Decodable, Equatable, Sendable {
        public let value: String
        public let label: String
    }

    /// Property that holds the name of the preset.
    public let field: String
    /// Property that remembers the last named preset.
    public let baseField: String
    public let custom: String
    public let values: [Value]

    public func label(_ value: String) -> String {
        values.first { $0.value == value }?.label ?? value
    }
}

/// A property that only matters while another one has a given value, or,
/// with `present`, while there is a value at `path` at all (a choice stored
/// as an object with one key, such as `{"primitive": "cube"}`).
public struct EnabledBy: Decodable, Equatable, Sendable {
    public let path: [String]
    public let equals: JSONValue?
    public let present: Bool?

    public func isMet(in data: JSONValue?) -> Bool {
        let value = data?.value(at: path)
        if present == true { return value != nil }
        return value == equals
    }
}

/// A value of the running game, shown read-only during Play.
public struct LiveInfo: Decodable, Equatable, Identifiable, Sendable {
    public let key: String
    public let label: String
    public let unit: String
    public var id: String { key }
}

/// An event a behavior announces, or an action it accepts.
public struct SignalInfo: Decodable, Equatable, Identifiable, Sendable {
    public struct Parameter: Decodable, Equatable, Sendable {
        public let name: String
        public let label: String
        public let kind: String
    }

    public let id: String
    public let label: String
    public let description: String
    public let parameters: [Parameter]
}

public struct ChoiceOption: Decodable, Equatable, Hashable, Sendable {
    public let value: String
    public let label: String
    /// Listed but not selectable yet. A stored value that already uses it
    /// stays valid; the engine refuses choosing it.
    public let comingSoon: Bool

    public init(value: String, label: String, comingSoon: Bool = false) {
        self.value = value
        self.label = label
        self.comingSoon = comingSoon
    }

    private enum CodingKeys: String, CodingKey {
        case value, label, comingSoon
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        value = try container.decode(String.self, forKey: .value)
        label = try container.decode(String.self, forKey: .label)
        comingSoon = try container.decodeIfPresent(Bool.self, forKey: .comingSoon) ?? false
    }

    /// What a menu shows for this option.
    public var menuTitle: String { comingSoon ? "\(label) — Coming Soon" : label }
}

public struct VariantOption: Decodable, Equatable, Sendable {
    public let key: String
    public let label: String
    public let `default`: JSONValue
    public let fields: [FieldInfo]
}

public struct FieldInfo: Decodable, Equatable, Identifiable, Sendable {
    public enum Kind: Equatable, Sendable {
        case number(unit: String, min: Double?)
        /// Stored in radians, edited in degrees. `min` is the smallest
        /// accepted value in degrees; nil means the angle must be above 0.
        case angle(min: Double?)
        case vector3(unit: String)
        /// Euler angles in degrees, backed by the quaternion of the transform.
        case rotationDegrees
        case color(alpha: Bool)
        case bool
        case choice([ChoiceOption])
        case mesh(primitives: [ChoiceOption])
        case variant([VariantOption])
        /// Another object of the scene, stored as its id or null.
        case object(required: Bool)
        /// The name of an animation of the model of the object's Mesh Renderer.
        case clip
        /// A file of the project's `assets` folder, stored as its path there;
        /// `assetKind` says which files fit (`prefab`).
        case asset(assetKind: String, required: Bool)
        /// Free text of at most `maxLength` characters. With `valuesFrom`, it
        /// can name live values as `{Component.key}`, read from the object
        /// chosen in that property, or from the object itself.
        case text(maxLength: Int, valuesFrom: String? = nil)
        /// A value of the running game, `Component.key`, of the object chosen
        /// in the property `objectField` of the same component, or of the
        /// object itself when that property is empty.
        case liveValue(objectField: String)
        /// A kind this version of Studio does not know: shown read-only.
        case unknown(String)
    }

    public let path: [String]
    public let label: String
    public let kind: Kind
    /// Group the property is shown in; nil comes first, ungrouped.
    public let section: String?
    /// One sentence shown when the pointer rests on the property.
    public let help: String?
    /// Shown dimmed unless this is met. The value is kept either way.
    public let enabledBy: EnabledBy?

    public var id: String { path.joined(separator: ".") }

    private enum Key: String, CodingKey {
        case path, label, kind, unit, min, alpha, options, primitives, required, section, help, enabledBy
        case maxLength, objectField, valuesFrom, assetKind
    }

    public init(
        path: [String], label: String, kind: Kind, section: String? = nil, help: String? = nil,
        enabledBy: EnabledBy? = nil
    ) {
        self.path = path
        self.label = label
        self.kind = kind
        self.section = section
        self.help = help
        self.enabledBy = enabledBy
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: Key.self)
        path = try container.decode([String].self, forKey: .path)
        label = try container.decode(String.self, forKey: .label)
        section = try container.decodeIfPresent(String.self, forKey: .section)
        help = try container.decodeIfPresent(String.self, forKey: .help)
        enabledBy = try container.decodeIfPresent(EnabledBy.self, forKey: .enabledBy)
        let name = try container.decode(String.self, forKey: .kind)
        switch name {
        case "number":
            kind = .number(
                unit: try container.decodeIfPresent(String.self, forKey: .unit) ?? "",
                min: try container.decodeIfPresent(Double.self, forKey: .min))
        case "angle": kind = .angle(min: try container.decodeIfPresent(Double.self, forKey: .min))
        case "vector3": kind = .vector3(unit: try container.decodeIfPresent(String.self, forKey: .unit) ?? "")
        case "rotationDegrees": kind = .rotationDegrees
        case "color": kind = .color(alpha: try container.decodeIfPresent(Bool.self, forKey: .alpha) ?? false)
        case "bool": kind = .bool
        case "choice": kind = .choice(try container.decode([ChoiceOption].self, forKey: .options))
        case "mesh": kind = .mesh(primitives: try container.decode([ChoiceOption].self, forKey: .primitives))
        case "variant": kind = .variant(try container.decode([VariantOption].self, forKey: .options))
        case "object": kind = .object(required: try container.decodeIfPresent(Bool.self, forKey: .required) ?? false)
        case "clip": kind = .clip
        case "asset":
            kind = .asset(
                assetKind: try container.decode(String.self, forKey: .assetKind),
                required: try container.decodeIfPresent(Bool.self, forKey: .required) ?? false)
        case "text":
            kind = .text(
                maxLength: try container.decode(Int.self, forKey: .maxLength),
                valuesFrom: try container.decodeIfPresent(String.self, forKey: .valuesFrom))
        case "liveValue": kind = .liveValue(objectField: try container.decode(String.self, forKey: .objectField))
        default: kind = .unknown(name)
        }
    }
}

/// The value several objects share for a property, or the fact that they differ.
public enum SharedValue<Value: Equatable>: Equatable {
    case same(Value)
    case mixed
    /// No object has the property.
    case missing

    public init(_ values: [Value?]) {
        let present = values.compactMap { $0 }
        guard let first = present.first, present.count == values.count else {
            self = .missing
            return
        }
        self = present.allSatisfy { $0 == first } ? .same(first) : .mixed
    }

    public var value: Value? {
        if case .same(let value) = self { return value }
        return nil
    }

    public var isMixed: Bool { self == .mixed }
}
