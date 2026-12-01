import Foundation

/// Sizes and visibility of the workspace panels, in points.
public struct WorkspaceLayout: Codable, Equatable, Sendable {
    public var navigatorVisible = true
    public var inspectorVisible = true
    public var drawerVisible = true
    public var navigatorWidth: Double = 220
    public var inspectorWidth: Double = 300
    public var drawerHeight: Double = 200

    public static let navigatorRange = 170.0...420.0
    public static let inspectorRange = 250.0...520.0
    public static let drawerRange = 120.0...480.0
    public static let viewportMinimum = (width: 320.0, height: 240.0)
    public static let windowMinimum = (width: 1024.0, height: 640.0)
    public static let windowDefault = (width: 1440.0, height: 900.0)

    public init() {}

    /// The same layout with every size inside its allowed range. Stored
    /// values can come from an older version or a damaged file.
    public var clamped: WorkspaceLayout {
        var copy = self
        func clamp(_ value: Double, _ range: ClosedRange<Double>, _ fallback: Double) -> Double {
            value.isFinite ? min(max(value, range.lowerBound), range.upperBound) : fallback
        }
        copy.navigatorWidth = clamp(navigatorWidth, Self.navigatorRange, 220)
        copy.inspectorWidth = clamp(inspectorWidth, Self.inspectorRange, 300)
        copy.drawerHeight = clamp(drawerHeight, Self.drawerRange, 200)
        return copy
    }
}

/// Keeps one layout per project, in the user defaults of the application.
/// The project folder itself stays free of editor state.
public struct WorkspaceLayoutStore {
    private static let key = "workspaceLayouts"
    private static let limit = 50
    private let defaults: UserDefaults

    public init(defaults: UserDefaults) {
        self.defaults = defaults
    }

    private struct Entry: Codable {
        var path: String
        var layout: WorkspaceLayout
    }

    private func entries() -> [Entry] {
        guard let data = defaults.data(forKey: Self.key),
            let list = try? JSONDecoder().decode([Entry].self, from: data)
        else { return [] }
        return list
    }

    public func layout(for project: URL) -> WorkspaceLayout {
        let path = project.standardizedFileURL.path
        return entries().first { $0.path == path }?.layout.clamped ?? WorkspaceLayout()
    }

    public func save(_ layout: WorkspaceLayout, for project: URL) {
        let path = project.standardizedFileURL.path
        var list = entries().filter { $0.path != path }
        list.insert(Entry(path: path, layout: layout.clamped), at: 0)
        if let data = try? JSONEncoder().encode(Array(list.prefix(Self.limit))) {
            defaults.set(data, forKey: Self.key)
        }
    }
}

public enum AppearanceMode: String, CaseIterable, Identifiable, Sendable {
    case system, light, dark

    public var id: String { rawValue }

    public var title: String {
        switch self {
        case .system: "System"
        case .light: "Light"
        case .dark: "Dark"
        }
    }
}

/// Preferences of the application, in its user defaults.
public struct PreferencesStore {
    private let defaults: UserDefaults

    public init(defaults: UserDefaults) {
        self.defaults = defaults
    }

    public var appearance: AppearanceMode {
        get { defaults.string(forKey: "appearance").flatMap(AppearanceMode.init) ?? .system }
        nonmutating set { defaults.set(newValue.rawValue, forKey: "appearance") }
    }

    /// Every change to the scene is saved a moment after it is made. On
    /// unless the user turned it off.
    public var savesAutomatically: Bool {
        get { defaults.object(forKey: "savesAutomatically") as? Bool ?? true }
        nonmutating set { defaults.set(newValue, forKey: "savesAutomatically") }
    }

    /// Reopen the last project at launch instead of showing Welcome.
    public var reopensLastProject: Bool {
        get { defaults.bool(forKey: "reopensLastProject") }
        nonmutating set { defaults.set(newValue, forKey: "reopensLastProject") }
    }
}
