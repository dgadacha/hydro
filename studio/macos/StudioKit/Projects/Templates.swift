import Foundation

/// `template.json`: what the New Project window shows for a template and
/// what the template needs. The format is described in `templates/README.md`.
public struct TemplateManifest: Codable, Equatable, Sendable {
    public static let supportedSchemaVersion = 1
    /// Newest scene format this version of Studio and its engine can read.
    public static let supportedSceneSchemaVersion = 1

    public enum Availability: String, Codable, Sendable {
        case available
        /// Shown, but cannot be chosen: the template does not exist yet.
        case comingSoon
    }

    public struct Requirements: Codable, Equatable, Sendable {
        public var sceneSchemaVersion: Int
    }

    public struct License: Codable, Equatable, Sendable {
        public var name: String
        /// Relative to the `project` folder, so that it is copied with it.
        public var file: String
        public var covers: String
    }

    public var schemaVersion: Int
    public var id: String
    public var name: String
    public var description: String
    public var category: String
    public var version: String
    public var availability: Availability
    public var order: Int
    /// SF Symbol shown when there is no preview.
    public var symbol: String
    /// Picture of the real scene, relative to the template folder.
    public var preview: String?
    public var requires: Requirements?
    /// Scene opened first, relative to `project`.
    public var startScene: String?
    public var licenses: [License]?
}

/// Why a template folder was left out.
public struct TemplateIssue: Error, Equatable, Sendable {
    public let folder: String
    public let reason: String
}

/// A template that passed validation.
public struct ProjectTemplate: Identifiable, Equatable, Sendable {
    public let manifest: TemplateManifest
    /// The template folder, which holds `template.json`.
    public let directory: URL

    public var id: String { manifest.id }
    public var title: String { manifest.name }
    public var summary: String { manifest.description }
    public var isAvailable: Bool { manifest.availability == .available }

    /// The project copied to create a new one. Nil for a coming-soon template.
    public var projectURL: URL? {
        isAvailable ? directory.appendingPathComponent(TemplateLibrary.projectFolder, isDirectory: true) : nil
    }

    public var previewURL: URL? {
        manifest.preview.map { directory.appendingPathComponent($0) }
    }
}

/// The templates found in a folder. Every template is validated when the
/// library is read; the ones that fail are left out, with the reason.
public struct TemplateLibrary: Sendable {
    public static let manifestName = "template.json"
    public static let projectFolder = "project"

    /// Valid templates in display order, coming-soon ones included.
    public let templates: [ProjectTemplate]
    public let issues: [TemplateIssue]

    /// Templates a project can be created from.
    public var available: [ProjectTemplate] { templates.filter(\.isAvailable) }

    public init(directory: URL?) {
        guard let directory,
            let entries = try? FileManager.default.contentsOfDirectory(
                at: directory, includingPropertiesForKeys: [.isDirectoryKey], options: [.skipsHiddenFiles])
        else {
            templates = []
            issues = []
            return
        }
        var found: [ProjectTemplate] = []
        var problems: [TemplateIssue] = []
        for entry in entries.sorted(by: { $0.lastPathComponent < $1.lastPathComponent }) {
            guard (try? entry.resourceValues(forKeys: [.isDirectoryKey]).isDirectory) == true else { continue }
            switch Self.read(entry) {
            case .success(let template):
                if found.contains(where: { $0.id == template.id }) {
                    problems.append(TemplateIssue(folder: entry.lastPathComponent, reason: "the id “\(template.id)” is used twice."))
                } else {
                    found.append(template)
                }
            case .failure(let issue):
                problems.append(issue)
            }
        }
        templates = found.sorted { ($0.manifest.order, $0.id) < ($1.manifest.order, $1.id) }
        issues = problems
    }

    /// Reads and validates one template folder.
    public static func read(_ directory: URL) -> Result<ProjectTemplate, TemplateIssue> {
        let folder = directory.lastPathComponent
        func fail(_ reason: String) -> Result<ProjectTemplate, TemplateIssue> {
            .failure(TemplateIssue(folder: folder, reason: reason))
        }
        guard let data = try? Data(contentsOf: directory.appendingPathComponent(manifestName)) else {
            return fail("it has no template.json.")
        }
        // The version first: a newer format may not decode at all.
        if let header = try? JSONDecoder().decode([String: JSONValue].self, from: data),
            let version = header["schemaVersion"]?.number, version > Double(TemplateManifest.supportedSchemaVersion)
        {
            return fail("it was made for a newer version of Hydro Studio.")
        }
        let manifest: TemplateManifest
        do {
            manifest = try JSONDecoder().decode(TemplateManifest.self, from: data)
        } catch {
            return fail("its template.json cannot be read: \(describe(error))")
        }
        guard manifest.id == folder else { return fail("its id “\(manifest.id)” differs from its folder name.") }
        guard manifest.id.range(of: "^[a-z0-9]+(-[a-z0-9]+)*$", options: .regularExpression) != nil else {
            return fail("its id must be lowercase letters, digits and hyphens.")
        }
        guard !manifest.name.trimmingCharacters(in: .whitespaces).isEmpty else { return fail("it has no name.") }

        let files = FileManager.default
        for path in [manifest.preview, manifest.startScene].compactMap({ $0 }) + (manifest.licenses ?? []).map(\.file) {
            if !isSafeRelative(path) { return fail("the path “\(path)” must be relative and stay inside the template.") }
        }
        if let preview = manifest.preview, !files.fileExists(atPath: directory.appendingPathComponent(preview).path) {
            return fail("its preview “\(preview)” is missing.")
        }
        let template = ProjectTemplate(manifest: manifest, directory: directory)
        guard let project = template.projectURL else { return .success(template) }

        // An available template must be a complete project.
        if let needed = manifest.requires?.sceneSchemaVersion, needed > TemplateManifest.supportedSceneSchemaVersion {
            return fail("it needs a newer version of Hydro Studio.")
        }
        guard let startScene = manifest.startScene else { return fail("it does not name its start scene.") }
        let projectManifest: ProjectManifest
        do {
            projectManifest = try ProjectManifest.read(from: project)
        } catch {
            return fail("its project folder is incomplete: \(describe(error))")
        }
        guard projectManifest.mainScene == startScene else {
            return fail("its start scene differs from the main scene of its project.json.")
        }
        if let problem = ProjectVerifier.problems(in: project).first { return fail(problem) }
        for license in manifest.licenses ?? []
        where !files.fileExists(atPath: project.appendingPathComponent(license.file).path) {
            return fail("its license file “\(license.file)” is missing.")
        }
        guard !(manifest.licenses ?? []).isEmpty else { return fail("it does not state its license.") }
        return .success(template)
    }

    private static func describe(_ error: Error) -> String {
        (error as? LocalizedError)?.errorDescription ?? String(describing: error)
    }

    /// A relative path with no `..` and no leading slash.
    static func isSafeRelative(_ path: String) -> Bool {
        !path.isEmpty && !path.hasPrefix("/") && !path.hasPrefix("~")
            && !path.split(separator: "/", omittingEmptySubsequences: false).contains { $0 == ".." || $0.isEmpty }
    }
}

/// Selection in the grid of the New Project window. Only an available
/// template can be selected: the arrows skip the coming-soon cards.
public struct TemplateChooser: Equatable, Sendable {
    public enum Direction: Sendable {
        case left, right, up, down
    }

    public let templates: [ProjectTemplate]
    public private(set) var selectedID: String?

    /// Starts on the first available template.
    public init(templates: [ProjectTemplate], selectedID: String? = nil) {
        self.templates = templates
        let wanted = templates.first { $0.id == selectedID && $0.isAvailable }
        self.selectedID = (wanted ?? templates.first(where: \.isAvailable))?.id
    }

    public var selected: ProjectTemplate? {
        templates.first { $0.id == selectedID }
    }

    /// Continue is possible only with an available template selected.
    public var canContinue: Bool { selected?.isAvailable == true }

    /// Selects a template if it can be chosen. Returns whether it was.
    @discardableResult
    public mutating func select(_ id: String) -> Bool {
        guard templates.contains(where: { $0.id == id && $0.isAvailable }) else { return false }
        selectedID = id
        return true
    }

    /// Moves the selection in a grid of `columns` columns to the next
    /// available template in that direction. Stays put at the edge.
    public mutating func move(_ direction: Direction, columns: Int) {
        guard let current = templates.firstIndex(where: { $0.id == selectedID }) else {
            selectedID = templates.first(where: \.isAvailable)?.id
            return
        }
        let columns = max(columns, 1)
        let step: Int
        switch direction {
        case .left: step = -1
        case .right: step = 1
        case .up: step = -columns
        case .down: step = columns
        }
        var index = current + step
        while templates.indices.contains(index) {
            // Left and right stay on their row.
            if abs(step) == 1, index / columns != current / columns { break }
            if templates[index].isAvailable {
                selectedID = templates[index].id
                return
            }
            index += step
        }
    }
}
