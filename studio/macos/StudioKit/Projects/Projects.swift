import Foundation

/// `project.json`, as far as Studio needs it. The engine validates the rest.
public struct ProjectManifest: Codable, Equatable, Sendable {
    public var schemaVersion: Int
    public var name: String
    public var mainScene: String
    /// The template the project was created from, for later migrations.
    public var template: TemplateOrigin?

    public struct TemplateOrigin: Codable, Equatable, Sendable {
        public var id: String
        public var version: String
    }

    public static let fileName = "project.json"

    public static func read(from folder: URL) throws -> ProjectManifest {
        let url = folder.appendingPathComponent(fileName)
        guard let data = try? Data(contentsOf: url) else {
            throw ProjectError.notAProject(folder)
        }
        do {
            return try JSONDecoder().decode(ProjectManifest.self, from: data)
        } catch {
            throw ProjectError.unreadableManifest(folder, String(describing: error))
        }
    }
}

extension ProjectManifest {
    /// Whether the exported game opens on the "Made with Hydro" screen
    /// (`madeWithHydro`, on when absent).
    public static func showsMadeWithHydro(in folder: URL) -> Bool {
        let url = folder.appendingPathComponent(fileName)
        guard let data = try? Data(contentsOf: url),
            let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any]
        else { return true }
        return root["madeWithHydro"] as? Bool ?? true
    }

    /// Writes `madeWithHydro`, keeping every other key of `project.json`.
    /// Nothing is written when it already has that value.
    public static func setShowsMadeWithHydro(_ shown: Bool, in folder: URL) throws {
        guard showsMadeWithHydro(in: folder) != shown else { return }
        let url = folder.appendingPathComponent(fileName)
        guard var root = try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any] else {
            throw ProjectError.unreadableManifest(folder, "It is not a JSON object.")
        }
        root["madeWithHydro"] = shown
        let data = try JSONSerialization.data(withJSONObject: root, options: [.prettyPrinted, .sortedKeys])
        try (data + Data("\n".utf8)).write(to: url, options: .atomic)
    }
}

public enum ProjectError: LocalizedError, Equatable {
    case notAProject(URL)
    case unreadableManifest(URL, String)
    case invalidName(String)
    case alreadyExists(URL)
    case parentMissing(URL)
    case templateMissing(String)
    case templateUnavailable(String)
    case notWritable(URL)
    case brokenProject(String)

    public var errorDescription: String? {
        switch self {
        case .notAProject(let folder):
            "“\(folder.lastPathComponent)” is not a Hydro project: it has no project.json. Choose the folder that contains project.json."
        case .unreadableManifest(let folder, let detail):
            "The project.json of “\(folder.lastPathComponent)” cannot be read. \(detail)"
        case .invalidName(let reason):
            reason
        case .alreadyExists(let folder):
            "“\(folder.lastPathComponent)” already exists in that folder. Choose another name or another location; nothing was overwritten."
        case .parentMissing(let folder):
            "The folder “\(folder.path)” does not exist."
        case .templateMissing(let id):
            "The template “\(id)” is missing from this copy of Hydro Studio."
        case .templateUnavailable(let name):
            "“\(name)” is not available yet."
        case .notWritable(let folder):
            "You don’t have permission to create a project in “\(folder.lastPathComponent)”. Choose another location."
        case .brokenProject(let reason):
            "The project could not be prepared: \(reason) Nothing was created."
        }
    }
}

// Templates are in Templates.swift.

public enum ProjectCreator {
    /// Checks a project name: it becomes a folder name.
    public static func validate(name: String) throws -> String {
        let trimmed = name.trimmingCharacters(in: .whitespacesAndNewlines)
        if trimmed.isEmpty { throw ProjectError.invalidName("Give the project a name.") }
        if trimmed.contains("/") || trimmed.contains(":") {
            throw ProjectError.invalidName("A project name cannot contain “/” or “:”.")
        }
        if trimmed.hasPrefix(".") { throw ProjectError.invalidName("A project name cannot start with a dot.") }
        if trimmed.utf8.count > 200 { throw ProjectError.invalidName("This name is too long.") }
        return trimmed
    }

    /// Copies a template to `parent/name` and names the project. Never
    /// overwrites: fails if the destination exists. The copy is made next to
    /// the destination, checked, then renamed: a creation that fails leaves
    /// nothing under the final name, and only its own staging folder is
    /// removed. The template itself is never modified.
    public static func create(name: String, in parent: URL, from template: ProjectTemplate) throws -> URL {
        let name = try validate(name: name)
        let files = FileManager.default
        var isDirectory: ObjCBool = false
        guard files.fileExists(atPath: parent.path, isDirectory: &isDirectory), isDirectory.boolValue else {
            throw ProjectError.parentMissing(parent)
        }
        guard files.isWritableFile(atPath: parent.path) else { throw ProjectError.notWritable(parent) }
        let destination = parent.appendingPathComponent(name, isDirectory: true)
        if files.fileExists(atPath: destination.path) { throw ProjectError.alreadyExists(destination) }
        guard template.isAvailable, let source = template.projectURL else {
            throw ProjectError.templateUnavailable(template.title)
        }
        // The template may have changed on disk since Studio listed it.
        guard files.fileExists(atPath: source.path) else { throw ProjectError.templateMissing(template.id) }
        if case .failure(let issue) = TemplateLibrary.read(template.directory) {
            throw ProjectError.brokenProject(issue.reason)
        }

        let staging = parent.appendingPathComponent(".\(name).creating-\(UUID().uuidString)", isDirectory: true)
        do {
            try files.copyItem(at: source, to: staging)
            var manifest = try ProjectManifest.read(from: staging)
            manifest.name = name
            manifest.template = .init(id: template.id, version: template.manifest.version)
            let encoder = JSONEncoder()
            encoder.outputFormatting = [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
            try encoder.encode(manifest).write(
                to: staging.appendingPathComponent(ProjectManifest.fileName), options: .atomic)
            let problems = ProjectVerifier.problems(in: staging)
            if let first = problems.first { throw ProjectError.brokenProject(first) }
            try files.moveItem(at: staging, to: destination)
        } catch {
            try? files.removeItem(at: staging)
            let code = (error as NSError).code
            if files.fileExists(atPath: destination.path), code == NSFileWriteFileExistsError {
                throw ProjectError.alreadyExists(destination)
            }
            if code == NSFileWriteNoPermissionError { throw ProjectError.notWritable(parent) }
            throw error
        }
        return destination
    }
}

/// Checks that a project folder is complete before it is handed to the user.
public enum ProjectVerifier {
    /// What is wrong with the project, in words. Empty when it is sound:
    /// readable `project.json`, main scene present and readable, and every
    /// model the scene refers to present under `assets`.
    public static func problems(in projectRoot: URL) -> [String] {
        let manifest: ProjectManifest
        do {
            manifest = try ProjectManifest.read(from: projectRoot)
        } catch {
            return [(error as? LocalizedError)?.errorDescription ?? String(describing: error)]
        }
        let sceneURL = projectRoot.appendingPathComponent(manifest.mainScene)
        guard let data = try? Data(contentsOf: sceneURL) else {
            return ["the main scene “\(manifest.mainScene)” is missing."]
        }
        guard let scene = try? JSONDecoder().decode(SceneSnapshot.Scene.self, from: data) else {
            return ["the main scene “\(manifest.mainScene)” cannot be read."]
        }
        let assets = projectRoot.appendingPathComponent(AssetLibrary.folderName)
        var problems: [String] = []
        for object in scene.objects {
            if let model = object.components["MeshRenderer"]?.value(at: ["mesh", "model"])?.assetPath,
                !FileManager.default.fileExists(atPath: assets.appendingPathComponent(model).path)
            {
                problems.append("the model “\(model)” used by “\(object.name)” is missing.")
            }
        }
        return problems
    }
}

/// One line of the recent projects list.
public struct RecentProject: Codable, Equatable, Identifiable, Sendable {
    public var path: String
    public var name: String
    public var lastOpened: Date

    public var id: String { path }
    public var url: URL { URL(fileURLWithPath: path, isDirectory: true) }

    /// False when the folder is gone or its disk is not mounted. The entry is
    /// kept: the disk may come back.
    public var isAvailable: Bool {
        FileManager.default.fileExists(atPath: url.appendingPathComponent(ProjectManifest.fileName).path)
    }
}

/// Recent projects, stored in the user defaults of the application.
public struct RecentProjectsStore {
    public static let limit = 12
    private static let key = "recentProjects"
    private let defaults: UserDefaults

    public init(defaults: UserDefaults) {
        self.defaults = defaults
    }

    /// Most recent first. Unreadable data gives an empty list, never an error.
    public func load() -> [RecentProject] {
        guard let data = defaults.data(forKey: Self.key),
            let list = try? JSONDecoder().decode([RecentProject].self, from: data)
        else { return [] }
        return list
    }

    @discardableResult
    public func noteOpened(_ folder: URL, name: String, at date: Date = Date()) -> [RecentProject] {
        let path = folder.standardizedFileURL.path
        var list = load().filter { $0.path != path }
        list.insert(RecentProject(path: path, name: name, lastOpened: date), at: 0)
        return save(Array(list.prefix(Self.limit)))
    }

    @discardableResult
    public func remove(path: String) -> [RecentProject] {
        save(load().filter { $0.path != path })
    }

    @discardableResult
    public func clear() -> [RecentProject] {
        save([])
    }

    private func save(_ list: [RecentProject]) -> [RecentProject] {
        if let data = try? JSONEncoder().encode(list) { defaults.set(data, forKey: Self.key) }
        return list
    }
}
