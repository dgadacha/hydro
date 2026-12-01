import Foundation

/// A key combination, shown the same way in menus and in the palette.
public struct KeyShortcut: Hashable, Sendable {
    public struct Modifiers: OptionSet, Hashable, Sendable {
        public let rawValue: Int
        public init(rawValue: Int) { self.rawValue = rawValue }
        public static let command = Modifiers(rawValue: 1)
        public static let shift = Modifiers(rawValue: 2)
        public static let option = Modifiers(rawValue: 4)
        public static let control = Modifiers(rawValue: 8)
    }

    /// Lowercase character of the key, as AppKit's `keyEquivalent`.
    public let key: String
    public let modifiers: Modifiers

    public init(_ key: String, _ modifiers: Modifiers = .command) {
        self.key = key.lowercased()
        self.modifiers = modifiers
    }

    /// For example "⇧⌘N", in the order macOS uses.
    public var display: String {
        var text = ""
        if modifiers.contains(.control) { text += "⌃" }
        if modifiers.contains(.option) { text += "⌥" }
        if modifiers.contains(.shift) { text += "⇧" }
        if modifiers.contains(.command) { text += "⌘" }
        // Backspace has no letter: macOS draws it as ⌫.
        return text + (key == "\u{8}" ? "⌫" : key.uppercased())
    }
}

public enum CommandCategory: String, CaseIterable, Sendable {
    case app = "Hydro Studio"
    case file = "File"
    case edit = "Edit"
    case object = "Object"
    case run = "Run"
    case view = "View"
    case window = "Window"
}

/// One action of Studio. Menus, the toolbar, the command palette and
/// shortcuts all run the same command, with the same enabling condition.
@MainActor
public struct StudioCommand: Identifiable {
    public let id: String
    public let category: CommandCategory
    /// The title can depend on state ("Hide Inspector" / "Show Inspector").
    public let title: () -> String
    public let systemImage: String?
    public let shortcut: KeyShortcut?
    public let isEnabled: () -> Bool
    /// Non-nil for commands that show a check mark.
    public let isOn: (() -> Bool)?
    public let perform: () -> Void

    public init(
        id: String, category: CommandCategory, title: @escaping () -> String, systemImage: String? = nil,
        shortcut: KeyShortcut? = nil, isEnabled: @escaping () -> Bool = { true }, isOn: (() -> Bool)? = nil,
        perform: @escaping () -> Void
    ) {
        self.id = id
        self.category = category
        self.title = title
        self.systemImage = systemImage
        self.shortcut = shortcut
        self.isEnabled = isEnabled
        self.isOn = isOn
        self.perform = perform
    }
}

@MainActor
public final class CommandRegistry {
    public private(set) var commands: [StudioCommand] = []
    private var index: [String: Int] = [:]

    public init() {}

    /// Adds a command. Ids and shortcuts are unique: a duplicate is a
    /// programming error and stops debug builds.
    public func register(_ command: StudioCommand) {
        assert(index[command.id] == nil, "command \(command.id) registered twice")
        assert(
            command.shortcut == nil || !commands.contains { $0.shortcut == command.shortcut },
            "shortcut \(command.shortcut?.display ?? "") used twice")
        index[command.id] = commands.count
        commands.append(command)
    }

    public func command(_ id: String) -> StudioCommand? {
        index[id].map { commands[$0] }
    }

    public func isEnabled(_ id: String) -> Bool {
        command(id)?.isEnabled() ?? false
    }

    /// Runs a command if it exists and is enabled. Returns whether it ran.
    @discardableResult
    public func perform(_ id: String) -> Bool {
        guard let command = command(id), command.isEnabled() else { return false }
        command.perform()
        return true
    }
}
