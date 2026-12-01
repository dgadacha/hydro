import Foundation

/// The objects a link can ask something of, as the action picker lists
/// them: the object that holds the link first, then the objects whose
/// behaviors have actions of their own (a Score, a Game Flow, a UI Text),
/// then every object of the scene in the order of the object list.
public struct ActionTargets: Equatable, Sendable {
    public struct Row: Identifiable, Equatable, Sendable {
        public let object: SceneObject
        /// Groups above the object, outermost first: "Level › Corridor 2".
        public let path: [String]
        /// How deep the object is in the object list, for the indent.
        public let depth: Int
        /// Whether the object has children in the scene: a group.
        public let hasChildren: Bool
        public var id: UUID { object.id }
    }

    public let thisObject: Row?
    public let behaviors: [Row]
    public let all: [Row]

    public var isEmpty: Bool { thisObject == nil && behaviors.isEmpty && all.isEmpty }
}

extension ComponentCatalog {
    /// The targets offered to a link held by `holder`, filtered by `query`:
    /// a part of the name of the object, of one of its groups, or of one of
    /// its behaviors.
    public func actionTargets(in snapshot: SceneSnapshot, holder: UUID, matching query: String = "") -> ActionTargets {
        let needle = query.trimmingCharacters(in: .whitespaces).lowercased()
        var rows: [ActionTargets.Row] = []
        func walk(_ nodes: [SceneNode], path: [String]) {
            for node in nodes {
                let children = node.children ?? []
                rows.append(
                    ActionTargets.Row(
                        object: node.object, path: path, depth: path.count, hasChildren: !children.isEmpty))
                walk(children, path: path + [node.object.name])
            }
        }
        walk(snapshot.roots, path: [])

        func matches(_ row: ActionTargets.Row) -> Bool {
            guard !needle.isEmpty else { return true }
            let words = [row.object.name] + row.path
                + row.object.componentNames.compactMap { component($0)?.title }
            return words.contains { $0.lowercased().contains(needle) }
        }
        func hasBehaviorActions(_ object: SceneObject) -> Bool {
            object.componentNames.compactMap(component).contains { $0.behavior && !$0.actions.isEmpty }
        }
        let offered = rows.filter { !actions(of: $0.object).isEmpty && matches($0) }
        return ActionTargets(
            thisObject: offered.first { $0.object.id == holder },
            behaviors: offered.filter { $0.object.id != holder && hasBehaviorActions($0.object) },
            all: offered.filter { $0.object.id != holder })
    }
}
