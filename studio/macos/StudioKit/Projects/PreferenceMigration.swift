import Foundation

/// Hydro Studio keeps its settings under its own identifier,
/// `com.deedoolabs.hydro.studio`. The first time it runs, it takes the
/// settings left by the same app when it was public as D2O Studio: recent
/// projects, last folder, appearance, panel layout.
public enum PreferenceMigration {
    /// Where D2O Studio kept its settings. Read, never changed or removed.
    public static let legacyDomain = "com.deedoolabs.d2o.studio"
    /// Set once the copy was done, so that it is done only once.
    public static let doneKey = "migratedPreferencesFromD2OStudio"

    /// Copies each old setting that is not set yet; a setting already there
    /// is never replaced. Returns the keys copied, in order. Running it again
    /// copies nothing.
    @discardableResult
    public static func run(from legacy: [String: Any]?, into defaults: UserDefaults) -> [String] {
        guard !defaults.bool(forKey: doneKey) else { return [] }
        var copied: [String] = []
        for (key, value) in legacy ?? [:] where defaults.object(forKey: key) == nil {
            defaults.set(value, forKey: key)
            copied.append(key)
        }
        defaults.set(true, forKey: doneKey)
        return copied.sorted()
    }
}
