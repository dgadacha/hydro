import Foundation

/// A file of the project's `assets` folder.
public struct AssetItem: Identifiable, Equatable, Sendable {
    public enum Kind: String, Sendable {
        case model, prefab, image, audio, other
    }

    /// Path relative to `assets`, with forward slashes: what scenes store.
    public let path: String
    public let kind: Kind

    public var id: String { path }
    /// The file name; a prefab is called by its object's name.
    public var name: String {
        let file = (path as NSString).lastPathComponent
        guard kind == .prefab else { return file }
        return String(file.dropLast(AssetLibrary.prefabSuffix.count))
    }
}

public enum AssetError: LocalizedError, Equatable {
    case unsupported(String)
    case unreadable(String)

    public var errorDescription: String? {
        switch self {
        case .unsupported(let name):
            "“\(name)” cannot be imported. Hydro Studio imports binary glTF models (.glb). A .gltf file keeps its data in separate files: export it as .glb first."
        case .unreadable(let name):
            "“\(name)” could not be read."
        }
    }
}

public enum AssetLibrary {
    public static let folderName = "assets"
    public static let modelsFolder = "models"
    /// End of a prefab file name, under `assets/prefabs`.
    public static let prefabSuffix = ".prefab.json"

    /// The kind of a file, from its path under `assets`.
    public static func kind(ofPath path: String) -> AssetItem.Kind {
        path.lowercased().hasSuffix(prefabSuffix) ? .prefab : kind(ofExtension: (path as NSString).pathExtension)
    }

    public static func kind(ofExtension ext: String) -> AssetItem.Kind {
        switch ext.lowercased() {
        case "glb": .model
        case "png", "jpg", "jpeg": .image
        case "wav", "ogg", "mp3", "flac": .audio
        default: .other
        }
    }

    /// Every file under `assets`, sorted by path. Hidden files are skipped.
    /// A project without an `assets` folder has no assets; it is not an error.
    public static func list(projectRoot: URL) -> [AssetItem] {
        let root = projectRoot.appendingPathComponent(folderName, isDirectory: true).standardizedFileURL
        guard
            let walker = FileManager.default.enumerator(
                at: root, includingPropertiesForKeys: [.isRegularFileKey], options: [.skipsHiddenFiles])
        else { return [] }
        var items: [AssetItem] = []
        let prefix = root.path.hasSuffix("/") ? root.path : root.path + "/"
        for case let url as URL in walker {
            guard (try? url.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile) == true else { continue }
            let full = url.standardizedFileURL.path
            guard full.hasPrefix(prefix) else { continue }
            let path = String(full.dropFirst(prefix.count))
            items.append(AssetItem(path: path, kind: kind(ofPath: path)))
        }
        // Same order on every Mac, whatever its language.
        return items.sorted { $0.path.compare($1.path, options: [.caseInsensitive, .numeric]) == .orderedAscending }
    }

    /// Copies a model into `assets/models` and returns its path relative to
    /// `assets`. Never overwrites: a name already taken gets a number
    /// ("gem 2.glb"). The source file is left where it is.
    public static func importModel(from source: URL, projectRoot: URL) throws -> String {
        let name = source.lastPathComponent
        guard source.pathExtension.lowercased() == "glb" else { throw AssetError.unsupported(name) }
        let files = FileManager.default
        guard files.isReadableFile(atPath: source.path) else { throw AssetError.unreadable(name) }
        let folder = projectRoot.appendingPathComponent(folderName).appendingPathComponent(modelsFolder)
        try files.createDirectory(at: folder, withIntermediateDirectories: true)

        // Importing a file that is already in place changes nothing.
        if source.standardizedFileURL.deletingLastPathComponent().path == folder.standardizedFileURL.path {
            return "\(modelsFolder)/\(name)"
        }
        let stem = source.deletingPathExtension().lastPathComponent
        var candidate = name
        var number = 1
        while files.fileExists(atPath: folder.appendingPathComponent(candidate).path) {
            number += 1
            candidate = "\(stem) \(number).glb"
        }
        try files.copyItem(at: source, to: folder.appendingPathComponent(candidate))
        return "\(modelsFolder)/\(candidate)"
    }
}
