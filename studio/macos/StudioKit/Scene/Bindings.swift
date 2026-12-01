import Foundation

/// One link of an object: an event of one of its behaviors asks an action
/// of a behavior of another object (crates/engine-core/src/bindings.rs).
public struct EventLink: Codable, Equatable, Sendable {
    /// The behavior of the object that announces the event.
    public var component: String
    public var event: String
    /// The object asked to act; nil until one is chosen.
    public var target: UUID?
    public var targetComponent: String
    public var action: String
    /// What the action is given, by parameter name.
    public var parameters: [String: JSONValue]

    public init(
        component: String, event: String, target: UUID?, targetComponent: String, action: String,
        parameters: [String: JSONValue] = [:]
    ) {
        self.component = component
        self.event = event
        self.target = target
        self.targetComponent = targetComponent
        self.action = action
        self.parameters = parameters
    }

    /// Reads a link from scene data. Nil when it does not have the shape of one.
    public init?(_ value: JSONValue) {
        guard let component = value.value(at: ["component"])?.string,
            let event = value.value(at: ["event"])?.string,
            let targetComponent = value.value(at: ["targetComponent"])?.string,
            let action = value.value(at: ["action"])?.string
        else { return nil }
        self.init(
            component: component, event: event,
            target: value.value(at: ["target"])?.string.flatMap(UUID.init(uuidString:)),
            targetComponent: targetComponent, action: action,
            parameters: value.value(at: ["parameters"])?.object ?? [:])
    }

    /// The link as scene data, to replace one in place.
    public var json: JSONValue {
        .object([
            "component": .string(component), "event": .string(event),
            "target": target.map { .string($0.uuidString.lowercased()) } ?? .null,
            "targetComponent": .string(targetComponent), "action": .string(action),
            "parameters": .object(parameters),
        ])
    }

    /// The same event asking another action. Parameters the new action also
    /// has keep their value; the others start at 1.
    public func retargeted(to target: UUID, component: ComponentInfo, action: SignalInfo) -> EventLink {
        var next = EventLink.new(from: self.component, event: event, to: target, component: component, action: action)
        for name in next.parameters.keys {
            if let kept = parameters[name] { next.parameters[name] = kept }
        }
        return next
    }

    /// A new link to `action` of `component`, each parameter starting at 1.
    public static func new(
        from source: String, event: String, to target: UUID, component: ComponentInfo, action: SignalInfo
    ) -> EventLink {
        EventLink(
            component: source, event: event, target: target, targetComponent: component.name, action: action.id,
            parameters: Dictionary(uniqueKeysWithValues: action.parameters.map { ($0.name, JSONValue.number(1)) }))
    }
}

/// Something wrong with a link, as the engine says it. Such a link is
/// skipped when the game runs; it never stops Play.
public struct BindingProblem: Decodable, Equatable, Sendable {
    public let object: UUID
    public let index: Int
    public let message: String
}

/// A link with its position in the list of its object.
public struct IndexedLink: Equatable, Identifiable, Sendable {
    public let index: Int
    public let binding: EventLink
    public var id: Int { index }
}

extension SceneObject {
    /// The links of the object, in the order they run. `container` is the
    /// name the catalog gives to the component that holds them.
    public func bindings(in container: String) -> [IndexedLink] {
        guard case .array(let links)? = components[container]?.value(at: ["links"]) else { return [] }
        return links.enumerated().compactMap { index, value in
            EventLink(value).map { IndexedLink(index: index, binding: $0) }
        }
    }
}

extension IndexedLink {
    /// The commands that swap two links of `object`, in one step: they then
    /// run in the other order.
    public static func swap(_ a: IndexedLink, _ b: IndexedLink, of object: UUID, in container: String) -> [SceneCommand] {
        [
            .setProperty(object, component: container, path: ["links", "\(a.index)"], value: b.binding.json),
            .setProperty(object, component: container, path: ["links", "\(b.index)"], value: a.binding.json),
        ]
    }
}

extension ComponentCatalog {
    /// What `object` can be asked to do: every action of its behaviors.
    /// Those of its behaviors first, then those every object has (Activate,
    /// Deactivate, on the Transform).
    public func actions(of object: SceneObject) -> [(component: ComponentInfo, action: SignalInfo)] {
        let infos = object.componentNames.compactMap(component)
        let ordered = infos.filter(\.behavior) + infos.filter { !$0.behavior }
        return ordered.flatMap { info in info.actions.map { (info, $0) } }
    }

    /// "Game ▸ Score ▸ Add", or what is left of it when the target is gone.
    public func describe(_ binding: EventLink, in snapshot: SceneSnapshot?) -> String {
        let target = snapshot?.object(binding.target)?.name ?? (binding.target == nil ? "No object" : "Missing object")
        let info = component(binding.targetComponent)
        let action = info?.actions.first { $0.id == binding.action }?.label ?? binding.action
        return "\(target) ▸ \(info?.title ?? binding.targetComponent) ▸ \(action)"
    }
}
