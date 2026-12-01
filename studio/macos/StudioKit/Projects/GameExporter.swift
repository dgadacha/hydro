import Foundation

public enum ExportError: LocalizedError, Equatable {
    case runtimeMissing
    case projectBroken(String)
    case destinationTaken(URL)
    case notWritable(URL)
    case signingFailed(String)

    public var errorDescription: String? {
        switch self {
        case .runtimeMissing:
            "This copy of Hydro Studio has no game runtime inside, so it cannot export. Build Studio with “scripts/build-studio.sh release”."
        case .projectBroken(let reason):
            "The project cannot be exported: \(reason)"
        case .destinationTaken(let url):
            "“\(url.lastPathComponent)” already exists and is not a game exported by Hydro Studio. Nothing was replaced; choose another name."
        case .notWritable(let folder):
            "You don’t have permission to write in “\(folder.lastPathComponent)”. Choose another location."
        case .signingFailed(let detail):
            "The game was built but could not be signed for this Mac: \(detail)"
        }
    }
}

/// Builds a standalone macOS application from a project: the game runtime,
/// the project files, and nothing of Studio.
///
/// ```text
/// Game.app/Contents/
///   Info.plist
///   MacOS/<name>            the runtime
///   Resources/project/      project.json, scenes, assets, licenses
/// ```
public enum GameExporter {
    /// Key written in Info.plist: lets a later export recognise, and replace,
    /// an application it made itself.
    public static let markerKey = "HydroExportedGame"
    /// The key games exported by D2O Studio, the former public name, carry.
    /// Still recognised, so that such a game can be exported over.
    public static let legacyMarkerKeys = ["D2OExportedGame"]
    /// Start of the bundle identifier of an exported game.
    public static let bundlePrefix = "com.hydro.game."
    public static let projectFolder = "project"

    /// Name of the executable and of the bundle identifier for a game name.
    public static func slug(_ name: String) -> String {
        let folded = name.folding(options: [.diacriticInsensitive, .caseInsensitive], locale: nil).lowercased()
        let mapped = folded.unicodeScalars.map { scalar -> Character in
            let isPlain = scalar.isASCII && (CharacterSet.alphanumerics.contains(scalar))
            return isPlain ? Character(scalar) : "-"
        }
        let collapsed = String(mapped).split(separator: "-", omittingEmptySubsequences: true).joined(separator: "-")
        return collapsed.isEmpty ? "game" : collapsed
    }

    /// True when `url` is an application a previous export produced.
    public static func isExportedGame(_ url: URL) -> Bool {
        guard let data = try? Data(contentsOf: url.appendingPathComponent("Contents/Info.plist")),
            let plist = try? PropertyListSerialization.propertyList(from: data, format: nil) as? [String: Any]
        else { return false }
        return ([markerKey] + legacyMarkerKeys).contains { plist[$0] as? Bool == true }
    }

    /// Exports `project` to `destination` (a path ending in `.app`).
    ///
    /// The application is assembled next to the destination and moved into
    /// place at the end. An existing destination is replaced only when it is
    /// a game exported by Studio; anything else is left alone. `sign` is
    /// replaceable for tests.
    public static func export(
        project: URL, to destination: URL, runtime: URL?,
        sign: (URL) throws -> Void = GameExporter.signAdHoc
    ) throws {
        let files = FileManager.default
        guard let runtime, files.isExecutableFile(atPath: runtime.path) else { throw ExportError.runtimeMissing }
        if let problem = ProjectVerifier.problems(in: project).first { throw ExportError.projectBroken(problem) }
        let manifest = try ProjectManifest.read(from: project)
        let parent = destination.deletingLastPathComponent()
        guard files.isWritableFile(atPath: parent.path) else { throw ExportError.notWritable(parent) }
        let replaces = files.fileExists(atPath: destination.path)
        if replaces, !isExportedGame(destination) { throw ExportError.destinationTaken(destination) }

        let executable = slug(manifest.name)
        let staging = parent.appendingPathComponent(".\(destination.lastPathComponent).exporting-\(UUID().uuidString)")
        do {
            let contents = staging.appendingPathComponent("Contents")
            try files.createDirectory(at: contents.appendingPathComponent("MacOS"), withIntermediateDirectories: true)
            try files.createDirectory(at: contents.appendingPathComponent("Resources"), withIntermediateDirectories: true)
            try files.copyItem(at: runtime, to: contents.appendingPathComponent("MacOS/\(executable)"))
            try copyProject(from: project, to: contents.appendingPathComponent("Resources/\(projectFolder)"))

            let plist: [String: Any] = [
                "CFBundleName": manifest.name,
                "CFBundleDisplayName": manifest.name,
                "CFBundleIdentifier": bundlePrefix + executable,
                "CFBundleExecutable": executable,
                "CFBundlePackageType": "APPL",
                "CFBundleShortVersionString": "1.0",
                "CFBundleVersion": "1",
                "LSMinimumSystemVersion": "14.0",
                "LSApplicationCategoryType": "public.app-category.games",
                "NSHighResolutionCapable": true,
                "NSPrincipalClass": "NSApplication",
                markerKey: true,
            ]
            try PropertyListSerialization.data(fromPropertyList: plist, format: .xml, options: 0)
                .write(to: contents.appendingPathComponent("Info.plist"))
            try sign(staging)

            if replaces {
                _ = try files.replaceItemAt(destination, withItemAt: staging)
            } else {
                try files.moveItem(at: staging, to: destination)
            }
        } catch {
            try? files.removeItem(at: staging)
            throw error
        }
    }

    /// Copies the project without hidden files (`.DS_Store`, editor leftovers).
    private static func copyProject(from source: URL, to target: URL) throws {
        let files = FileManager.default
        try files.createDirectory(at: target, withIntermediateDirectories: true)
        for entry in try files.contentsOfDirectory(at: source, includingPropertiesForKeys: [.isDirectoryKey], options: [.skipsHiddenFiles]) {
            let copy = target.appendingPathComponent(entry.lastPathComponent)
            if (try entry.resourceValues(forKeys: [.isDirectoryKey]).isDirectory) == true {
                try copyProject(from: entry, to: copy)
            } else {
                try files.copyItem(at: entry, to: copy)
            }
        }
    }

    /// Ad-hoc signature: macOS runs the game on this Mac. It is not a
    /// Developer ID signature, and the game is not notarized.
    public static func signAdHoc(_ app: URL) throws {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/codesign")
        process.arguments = ["--force", "--deep", "--sign", "-", app.path]
        let output = Pipe()
        process.standardError = output
        process.standardOutput = output
        try process.run()
        process.waitUntilExit()
        if process.terminationStatus != 0 {
            let text = String(decoding: output.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
            throw ExportError.signingFailed(text.trimmingCharacters(in: .whitespacesAndNewlines))
        }
    }
}
