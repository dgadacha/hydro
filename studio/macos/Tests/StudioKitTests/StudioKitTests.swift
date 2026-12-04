import XCTest

@testable import StudioKit

final class DesignTokenTests: XCTestCase {
    private let appearances: [NSAppearance.Name] = [
        .aqua, .darkAqua, .accessibilityHighContrastAqua, .accessibilityHighContrastDarkAqua,
    ]

    /// Text on the surfaces Studio draws, resolved by macOS in the light and
    /// dark appearances and with Increase Contrast: WCAG AA.
    func testTextContrastMeetsWCAGAAInEveryAppearance() {
        for appearance in appearances {
            for surface in [DS.Color.window, DS.Color.panel] {
                let below = surface.resolved(in: appearance)
                for text in [DS.Color.textPrimary, DS.Color.textSecondary] {
                    let ratio = DS.contrast(text.resolved(in: appearance, over: below), below)
                    XCTAssertGreaterThanOrEqual(ratio, 4.5, "\(appearance.rawValue)")
                }
            }
            // A selected row of the palette, and text on a drop target.
            let selection = DS.Color.selection.resolved(in: appearance)
            XCTAssertGreaterThanOrEqual(
                DS.contrast(DS.Color.onSelection.resolved(in: appearance, over: selection), selection), 4.5,
                "\(appearance.rawValue)")
            let drop = DS.Color.accentSubtle.resolved(in: appearance, over: DS.Color.panel.resolved(in: appearance))
            XCTAssertGreaterThanOrEqual(
                DS.contrast(DS.Color.textPrimary.resolved(in: appearance, over: drop), drop), 4.5, "\(appearance.rawValue)")
            // The accent as a line around something (a selected card, the Play frame): 3:1.
            let panel = DS.Color.panel.resolved(in: appearance)
            XCTAssertGreaterThanOrEqual(DS.contrast(DS.Color.accent.resolved(in: appearance), panel), 3, "\(appearance.rawValue)")
        }
    }

    /// The tokens are the colors of macOS, not values of their own: they
    /// change with the appearance.
    func testTokensFollowTheAppearance() {
        XCTAssertNotEqual(DS.Color.window.resolved(in: .aqua), DS.Color.window.resolved(in: .darkAqua))
        XCTAssertEqual(DS.Color.accent.nsColor, NSColor.controlAccentColor)
    }

    func testContrastBounds() {
        XCTAssertEqual(DS.contrast(0x000000, 0xFFFFFF), 21, accuracy: 0.01)
        XCTAssertEqual(DS.contrast(0x777777, 0x777777), 1, accuracy: 0.001)
    }
}

@MainActor
final class CommandRegistryTests: XCTestCase {
    func testDisabledCommandDoesNotRun() {
        let registry = CommandRegistry()
        var enabled = false
        var runs = 0
        registry.register(
            StudioCommand(
                id: "test.run", category: .file, title: { "Run" }, shortcut: KeyShortcut("r"),
                isEnabled: { enabled }, perform: { runs += 1 }))
        XCTAssertFalse(registry.perform("test.run"))
        XCTAssertEqual(runs, 0)
        enabled = true
        XCTAssertTrue(registry.perform("test.run"))
        XCTAssertEqual(runs, 1)
        XCTAssertFalse(registry.perform("missing"))
    }

    func testShortcutDisplayFollowsMacOrder() {
        XCTAssertEqual(KeyShortcut("n", [.command, .shift]).display, "⇧⌘N")
        XCTAssertEqual(KeyShortcut("0", [.command, .option]).display, "⌥⌘0")
        XCTAssertEqual(KeyShortcut("K").display, "⌘K")
    }
}

final class FuzzyMatchTests: XCTestCase {
    func testLettersMustAppearInOrder() {
        XCTAssertNotNil(FuzzyMatch.score("insp", in: "Hide Inspector"))
        XCTAssertNil(FuzzyMatch.score("xyz", in: "Hide Inspector"))
        XCTAssertNil(FuzzyMatch.score("rotcepsni", in: "Inspector"))
    }

    func testWordStartsAndShortTitlesRankFirst() {
        let titles = ["Open Project…", "Close Project", "Show Inspector", "New Project…", "Appearance: Dark"]
        XCTAssertEqual(FuzzyMatch.rank(titles, query: "np", limit: 5) { $0 }.first, "New Project…")
        XCTAssertEqual(FuzzyMatch.rank(titles, query: "insp", limit: 5) { $0 }, ["Show Inspector"])
        XCTAssertEqual(FuzzyMatch.rank(titles, query: "dark", limit: 5) { $0 }.first, "Appearance: Dark")
    }

    func testEmptyQueryKeepsOrderAndLimit() {
        XCTAssertEqual(FuzzyMatch.rank([1, 2, 3, 4], query: "  ", limit: 2) { "\($0)" }, [1, 2])
    }
}

final class ProjectTests: XCTestCase {
    private var folder: URL!
    private var defaults: UserDefaults!
    private let suite = "d2o-studiokit-tests-\(UUID().uuidString)"

    override func setUpWithError() throws {
        folder = FileManager.default.temporaryDirectory.appendingPathComponent("d2o kit tests é \(UUID().uuidString)")
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defaults = UserDefaults(suiteName: suite)
    }

    override func tearDown() {
        try? FileManager.default.removeItem(at: folder)
        defaults.removePersistentDomain(forName: suite)
    }

    /// Writes a template folder. `edit` can damage the manifest before it is written.
    @discardableResult
    private func writeTemplate(
        _ id: String = "empty-3d", available: Bool = true, edit: (inout [String: Any]) -> Void = { _ in }
    ) throws -> URL {
        let root = folder.appendingPathComponent("templates/\(id)")
        var manifest: [String: Any] = [
            "schemaVersion": 1, "id": id, "name": "Empty 3D", "description": "A camera and a light.",
            "category": "Blank", "version": "1.2.0", "availability": available ? "available" : "comingSoon",
            "order": 0, "symbol": "cube.transparent",
        ]
        if available {
            manifest["requires"] = ["sceneSchemaVersion": 1]
            manifest["startScene"] = "scenes/Main.scene.json"
            manifest["licenses"] = [["name": "MIT", "file": "LICENSES/MIT.txt", "covers": "Everything"]]
            let project = root.appendingPathComponent("project")
            try FileManager.default.createDirectory(
                at: project.appendingPathComponent("scenes"), withIntermediateDirectories: true)
            try FileManager.default.createDirectory(
                at: project.appendingPathComponent("LICENSES"), withIntermediateDirectories: true)
            try #"{"schemaVersion":1,"name":"Empty 3D","mainScene":"scenes/Main.scene.json"}"#
                .write(to: project.appendingPathComponent("project.json"), atomically: true, encoding: .utf8)
            try #"{"schemaVersion":1,"id":"scene-main","name":"Main","objects":[]}"#
                .write(to: project.appendingPathComponent("scenes/Main.scene.json"), atomically: true, encoding: .utf8)
            try "MIT".write(to: project.appendingPathComponent("LICENSES/MIT.txt"), atomically: true, encoding: .utf8)
        } else {
            try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        }
        edit(&manifest)
        try JSONSerialization.data(withJSONObject: manifest, options: [.sortedKeys])
            .write(to: root.appendingPathComponent("template.json"))
        return root
    }

    private var library: TemplateLibrary {
        TemplateLibrary(directory: folder.appendingPathComponent("templates"))
    }

    private func makeTemplate() throws -> ProjectTemplate {
        try writeTemplate()
        XCTAssertEqual(library.issues, [])
        XCTAssertEqual(library.templates.map(\.title), ["Empty 3D"])
        return try XCTUnwrap(library.available.first)
    }

    /// Every file under a folder with its content, to prove nothing changed.
    private func contents(of root: URL) throws -> [String: Data] {
        var result: [String: Data] = [:]
        let walker = try XCTUnwrap(FileManager.default.enumerator(at: root, includingPropertiesForKeys: nil))
        for case let url as URL in walker where !url.hasDirectoryPath {
            result[String(url.standardizedFileURL.path.dropFirst(root.standardizedFileURL.path.count))] = try Data(contentsOf: url)
        }
        return result
    }

    // MARK: Templates

    func testShippedTemplatesAreAllValid() throws {
        let repo = try XCTUnwrap(ProcessInfo.processInfo.environment["D2O_REPO_ROOT"], "run with scripts/build-studio.sh test")
        let shipped = TemplateLibrary(directory: URL(fileURLWithPath: repo).appendingPathComponent("templates"))
        XCTAssertEqual(shipped.issues, [])
        XCTAssertEqual(
            shipped.templates.map(\.id), ["empty-3d", "first-person", "third-person", "top-down", "platformer", "isometric"])
        // Only Empty 3D and First Person while First Person is being
        // validated. The others are announced, never selectable.
        XCTAssertEqual(shipped.available.map(\.id), ["empty-3d", "first-person"])
        for template in shipped.available {
            XCTAssertEqual(ProjectVerifier.problems(in: try XCTUnwrap(template.projectURL)), [], template.id)
        }
    }

    func testComingSoonTemplateIsListedButCannotCreateAProject() throws {
        try writeTemplate()
        try writeTemplate("platformer", available: false) { $0["order"] = 4 }
        XCTAssertEqual(library.templates.map(\.id), ["empty-3d", "platformer"])
        XCTAssertEqual(library.available.map(\.id), ["empty-3d"])
        let soon = try XCTUnwrap(library.templates.last)
        XCTAssertNil(soon.projectURL)
        XCTAssertThrowsError(try ProjectCreator.create(name: "Jumper", in: folder, from: soon)) { error in
            XCTAssertEqual(error as? ProjectError, .templateUnavailable("Empty 3D"))
        }
        XCTAssertFalse(FileManager.default.fileExists(atPath: folder.appendingPathComponent("Jumper").path))
    }

    func testDamagedTemplatesAreLeftOutWithAReason() throws {
        let cases: [(String, (inout [String: Any]) -> Void, String)] = [
            ("newer", { $0["schemaVersion"] = 2 }, "newer version"),
            ("wrong-id", { $0["id"] = "something-else" }, "differs from its folder name"),
            ("no-scene", { $0["startScene"] = "scenes/Other.scene.json" }, "start scene differs"),
            ("escapes", { $0["preview"] = "../../secret.png" }, "stay inside the template"),
            ("no-preview", { $0["preview"] = "preview.png" }, "preview"),
            ("no-license", { $0["licenses"] = [[String: String]]() }, "license"),
            ("lost-license", { $0["licenses"] = [["name": "MIT", "file": "LICENSES/GONE.txt", "covers": "x"]] }, "GONE.txt"),
            ("future-scene", { $0["requires"] = ["sceneSchemaVersion": 99] }, "newer version"),
            ("no-name", { $0["name"] = " " }, "no name"),
        ]
        for (id, damage, _) in cases {
            try writeTemplate(id) { manifest in
                manifest["id"] = id
                damage(&manifest)
            }
        }
        let corrupt = folder.appendingPathComponent("templates/corrupt")
        try FileManager.default.createDirectory(at: corrupt, withIntermediateDirectories: true)
        try "{ not json".write(to: corrupt.appendingPathComponent("template.json"), atomically: true, encoding: .utf8)
        try FileManager.default.createDirectory(
            at: folder.appendingPathComponent("templates/empty-folder"), withIntermediateDirectories: true)
        try writeTemplate("good") { $0["id"] = "good" }

        let read = library
        XCTAssertEqual(read.templates.map(\.id), ["good"], "only the sound template is offered")
        for (id, _, expected) in cases {
            let issue = try XCTUnwrap(read.issues.first { $0.folder == id }, id)
            XCTAssertTrue(issue.reason.contains(expected), "\(id): \(issue.reason)")
        }
        XCTAssertTrue(try XCTUnwrap(read.issues.first { $0.folder == "corrupt" }).reason.contains("cannot be read"))
        XCTAssertTrue(try XCTUnwrap(read.issues.first { $0.folder == "empty-folder" }).reason.contains("no template.json"))
    }

    func testATemplateWhoseModelIsMissingIsRefused() throws {
        let root = try writeTemplate()
        let scene = #"{"schemaVersion":1,"id":"s","name":"Main","objects":[{"id":"00000000-0000-0000-0000-000000000001","name":"Rock","parent":null,"active":true,"components":{"MeshRenderer":{"mesh":{"model":"models/rock.glb"},"color":[1,1,1,1]}}}]}"#
        try scene.write(to: root.appendingPathComponent("project/scenes/Main.scene.json"), atomically: true, encoding: .utf8)
        XCTAssertTrue(try XCTUnwrap(library.issues.first).reason.contains("models/rock.glb"))
        let models = root.appendingPathComponent("project/assets/models")
        try FileManager.default.createDirectory(at: models, withIntermediateDirectories: true)
        try Data("glb".utf8).write(to: models.appendingPathComponent("rock.glb"))
        XCTAssertEqual(library.issues, [])
    }

    func testTwoProjectsFromOneTemplateAreIndependentAndTheTemplateIsUntouched() throws {
        let template = try makeTemplate()
        let before = try contents(of: template.directory)
        let first = try ProjectCreator.create(name: "First", in: folder, from: template)
        let second = try ProjectCreator.create(name: "Second", in: folder, from: template)
        try "changed".write(to: first.appendingPathComponent("scenes/Main.scene.json"), atomically: true, encoding: .utf8)
        try FileManager.default.removeItem(at: first.appendingPathComponent("LICENSES/MIT.txt"))

        XCTAssertEqual(try contents(of: template.directory), before, "the template is never modified")
        XCTAssertEqual(ProjectVerifier.problems(in: second), [])
        XCTAssertTrue(FileManager.default.fileExists(atPath: second.appendingPathComponent("LICENSES/MIT.txt").path))
        let manifest = try ProjectManifest.read(from: second)
        XCTAssertEqual(manifest.name, "Second")
        XCTAssertEqual(manifest.template, .init(id: "empty-3d", version: "1.2.0"))
        // No template.json in the project: it is a project, not a template.
        XCTAssertFalse(FileManager.default.fileExists(atPath: second.appendingPathComponent("template.json").path))
    }

    func testCreationInAFolderWithoutWritePermissionFailsCleanly() throws {
        let template = try makeTemplate()
        let locked = folder.appendingPathComponent("locked")
        try FileManager.default.createDirectory(at: locked, withIntermediateDirectories: true)
        try FileManager.default.setAttributes([.posixPermissions: 0o555], ofItemAtPath: locked.path)
        defer { try? FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: locked.path) }
        XCTAssertThrowsError(try ProjectCreator.create(name: "Game", in: locked, from: template)) { error in
            XCTAssertEqual(error as? ProjectError, .notWritable(locked))
            XCTAssertTrue(error.localizedDescription.contains("permission"))
        }
        XCTAssertEqual(try FileManager.default.contentsOfDirectory(atPath: locked.path), [])
    }

    func testATemplateDamagedAfterLaunchCreatesNothing() throws {
        let template = try makeTemplate()
        try FileManager.default.removeItem(at: template.directory.appendingPathComponent("project/scenes/Main.scene.json"))
        XCTAssertThrowsError(try ProjectCreator.create(name: "Game", in: folder, from: template)) { error in
            XCTAssertTrue(error.localizedDescription.contains("Nothing was created"), error.localizedDescription)
        }
        let left = try FileManager.default.contentsOfDirectory(atPath: folder.path).filter { $0 != "templates" }
        XCTAssertEqual(left, [], "no project and no staging folder")
    }

    func testSafeRelativePaths() {
        for good in ["preview.png", "scenes/Main.scene.json", "a/b/c.txt"] { XCTAssertTrue(TemplateLibrary.isSafeRelative(good), good) }
        for bad in ["", "/etc/passwd", "../x", "a/../../x", "~/x", "a//b"] { XCTAssertFalse(TemplateLibrary.isSafeRelative(bad), bad) }
    }

    func testCreateCopiesTheTemplateAndNamesTheProject() throws {
        let template = try makeTemplate()
        let created = try ProjectCreator.create(name: "  Île déserte ", in: folder, from: template)
        XCTAssertEqual(created.lastPathComponent, "Île déserte")
        XCTAssertEqual(try ProjectManifest.read(from: created).name, "Île déserte")
        XCTAssertTrue(FileManager.default.fileExists(atPath: created.appendingPathComponent("scenes/Main.scene.json").path))
        // The template itself is untouched.
        XCTAssertEqual(try ProjectManifest.read(from: try XCTUnwrap(template.projectURL)).name, "Empty 3D")
    }

    func testCreateNeverOverwrites() throws {
        let template = try makeTemplate()
        let existing = folder.appendingPathComponent("Taken", isDirectory: true)
        try FileManager.default.createDirectory(at: existing, withIntermediateDirectories: true)
        try "mine".write(to: existing.appendingPathComponent("note.txt"), atomically: true, encoding: .utf8)
        XCTAssertThrowsError(try ProjectCreator.create(name: "Taken", in: folder, from: template)) { error in
            XCTAssertEqual(error as? ProjectError, .alreadyExists(existing))
        }
        XCTAssertEqual(try String(contentsOf: existing.appendingPathComponent("note.txt"), encoding: .utf8), "mine")
        // No staging folder is left behind.
        let leftovers = try FileManager.default.contentsOfDirectory(atPath: folder.path).filter { $0.contains(".creating-") }
        XCTAssertEqual(leftovers, [])
    }

    func testInvalidNamesAndMissingParentAreRefused() throws {
        let template = try makeTemplate()
        for name in ["", "   ", "a/b", "a:b", ".hidden"] {
            XCTAssertThrowsError(try ProjectCreator.validate(name: name), name)
        }
        let missing = folder.appendingPathComponent("nowhere")
        XCTAssertThrowsError(try ProjectCreator.create(name: "Game", in: missing, from: template)) { error in
            XCTAssertEqual(error as? ProjectError, .parentMissing(missing))
        }
    }

    func testManifestErrorsAreReadable() throws {
        XCTAssertThrowsError(try ProjectManifest.read(from: folder)) { error in
            XCTAssertTrue(error.localizedDescription.contains("no project.json"), error.localizedDescription)
        }
        try "{ not json".write(to: folder.appendingPathComponent("project.json"), atomically: true, encoding: .utf8)
        XCTAssertThrowsError(try ProjectManifest.read(from: folder)) { error in
            XCTAssertTrue(error.localizedDescription.contains("cannot be read"), error.localizedDescription)
        }
    }

    func testRecentsAreOrderedDeduplicatedAndBounded() {
        let store = RecentProjectsStore(defaults: defaults)
        XCTAssertEqual(store.load(), [])
        for index in 0..<15 {
            store.noteOpened(URL(fileURLWithPath: "/tmp/p\(index)"), name: "P\(index)", at: Date(timeIntervalSince1970: Double(index)))
        }
        store.noteOpened(URL(fileURLWithPath: "/tmp/p10"), name: "P10 again")
        let list = store.load()
        XCTAssertEqual(list.count, RecentProjectsStore.limit)
        XCTAssertEqual(list.first?.name, "P10 again")
        XCTAssertEqual(list.filter { $0.path == "/tmp/p10" }.count, 1)
        XCTAssertEqual(store.remove(path: "/tmp/p10").first?.name, "P14")
    }

    func testRecentOnAMissingDiskIsKeptAndMarkedUnavailable() {
        let store = RecentProjectsStore(defaults: defaults)
        store.noteOpened(URL(fileURLWithPath: "/Volumes/NotMounted-\(UUID().uuidString)/Game"), name: "Game")
        let list = store.load()
        XCTAssertEqual(list.count, 1)
        XCTAssertFalse(list[0].isAvailable)
    }

    func testDamagedDefaultsGiveDefaultsNotErrors() {
        defaults.set(Data("garbage".utf8), forKey: "recentProjects")
        defaults.set(Data("garbage".utf8), forKey: "workspaceLayouts")
        defaults.set("neon", forKey: "appearance")
        XCTAssertEqual(RecentProjectsStore(defaults: defaults).load(), [])
        XCTAssertEqual(WorkspaceLayoutStore(defaults: defaults).layout(for: folder), WorkspaceLayout())
        XCTAssertEqual(PreferencesStore(defaults: defaults).appearance, .system)
    }

    func testLayoutIsStoredPerProjectAndClamped() {
        let store = WorkspaceLayoutStore(defaults: defaults)
        var layout = WorkspaceLayout()
        layout.inspectorVisible = false
        layout.navigatorWidth = 5000
        layout.drawerHeight = .nan
        let first = folder.appendingPathComponent("A"), second = folder.appendingPathComponent("B")
        store.save(layout, for: first)
        let read = store.layout(for: first)
        XCTAssertFalse(read.inspectorVisible)
        XCTAssertEqual(read.navigatorWidth, WorkspaceLayout.navigatorRange.upperBound)
        XCTAssertEqual(read.drawerHeight, 200)
        XCTAssertEqual(store.layout(for: second), WorkspaceLayout())
    }

    func testPreferencesRoundTrip() {
        let preferences = PreferencesStore(defaults: defaults)
        XCTAssertFalse(preferences.reopensLastProject)
        preferences.appearance = .dark
        preferences.reopensLastProject = true
        XCTAssertEqual(PreferencesStore(defaults: defaults).appearance, .dark)
        XCTAssertTrue(PreferencesStore(defaults: defaults).reopensLastProject)
    }
}

final class SceneSnapshotTests: XCTestCase {
    /// ADR 0007: a reference is a path, or an identifier with the path it
    /// had when saved. Studio shows the path of either form.
    func testAnAssetReferenceShowsItsPathInBothForms() {
        XCTAssertEqual(JSONValue.string("models/gem.glb").assetPath, "models/gem.glb")
        let byID = JSONValue.object([
            "asset": .string("0b6e1f0e-8a52-4c0f-9a43-5d1d7f3f2c11"), "path": .string("models/gem.glb"),
        ])
        XCTAssertEqual(byID.assetPath, "models/gem.glb")
        XCTAssertEqual(JSONValue.object(["asset": .string("0b6e1f0e-8a52-4c0f-9a43-5d1d7f3f2c11")]).assetPath, "")
        XCTAssertNil(JSONValue.object(["path": .string("models/gem.glb")]).assetPath)
        XCTAssertNil(JSONValue.number(3).assetPath)
    }

    private let json = """
        {"revision":3,"modified":true,"undoLabel":"Rename","redoLabel":null,"project":{"schemaVersion":1,"name":"Demo","mainScene":"scenes/Main.scene.json"},
         "scene":{"schemaVersion":1,"id":"scene-main","name":"Main","objects":[
          {"id":"00000000-0000-0000-0000-000000000001","name":"Rig","parent":null,"active":true,
           "components":{"Transform":{"position":[1,2,3],"rotation":[0,0.7071068,0,0.7071068],"scale":[1,1,1]}}},
          {"id":"00000000-0000-0000-0000-000000000002","name":"Camera","parent":"00000000-0000-0000-0000-000000000001","active":true,
           "components":{"Camera":{"fovY":0.785398,"near":0.1,"far":1000},"Transform":{}}},
          {"id":"00000000-0000-0000-0000-000000000003","name":"Crate","parent":null,"active":false,
           "components":{"MeshRenderer":{"mesh":{"primitive":"cube"},"color":[1,0.5,0,1]},"Mystery":{"level":7,"tags":["a","b"]}}},
          {"id":"00000000-0000-0000-0000-000000000004","name":"Orphan","parent":"00000000-0000-0000-0000-0000000000FF","active":true,"components":{}}
         ]}}
        """

    func testDecodesAndBuildsTheTreeInFileOrder() throws {
        let snapshot = try SceneSnapshot.decode(json)
        XCTAssertEqual(snapshot.revision, 3)
        XCTAssertEqual(snapshot.project.name, "Demo")
        XCTAssertEqual(snapshot.roots.map(\.object.name), ["Rig", "Crate", "Orphan"])
        XCTAssertEqual(snapshot.roots[0].children?.map(\.object.name), ["Camera"])
        XCTAssertNil(snapshot.roots[1].children)
    }

    func testFilterKeepsAncestors() throws {
        let snapshot = try SceneSnapshot.decode(json)
        let filtered = snapshot.roots(matching: "cam")
        XCTAssertEqual(filtered.map(\.object.name), ["Rig"])
        XCTAssertEqual(filtered[0].children?.map(\.object.name), ["Camera"])
        XCTAssertEqual(snapshot.roots(matching: "zzz"), [])
    }

    func testUnknownComponentsAreKeptAndDescribed() throws {
        let crate = try XCTUnwrap(try SceneSnapshot.decode(json).scene.objects.first { $0.name == "Crate" })
        XCTAssertEqual(crate.componentNames, ["MeshRenderer", "Mystery"])
        XCTAssertEqual(crate.components["Mystery"]?.display, "level: 7, tags: a, b")
        XCTAssertEqual(crate.systemImage, "cube")
        XCTAssertFalse(crate.active)
    }

    func testAutomaticSavingIsOnUntilTurnedOff() throws {
        let defaults = try XCTUnwrap(UserDefaults(suiteName: "hydro.tests.autosave.\(UUID().uuidString)"))
        let preferences = PreferencesStore(defaults: defaults)
        XCTAssertTrue(preferences.savesAutomatically, "on by default")
        preferences.savesAutomatically = false
        XCTAssertFalse(PreferencesStore(defaults: defaults).savesAutomatically, "remembered")
    }

    func testColorsAreReadAndWrittenAsHexCodes() {
        XCTAssertEqual(ColorHex.format([0.353, 0.165, 0.133], alpha: false), "#5A2A22")
        XCTAssertEqual(ColorHex.format([1, 1, 1, 1], alpha: true), "#FFFFFF", "opaque: no alpha digits")
        XCTAssertEqual(ColorHex.format([1, 1, 1, 0.9], alpha: true), "#FFFFFFE6")
        XCTAssertEqual(ColorHex.parse("#5A2A22", alpha: false), [0.353, 0.165, 0.133])
        XCTAssertEqual(ColorHex.parse("5a2a22", alpha: false), [0.353, 0.165, 0.133], "no # and lowercase")
        XCTAssertEqual(ColorHex.parse("#F80", alpha: false), [1, 0.533, 0])
        XCTAssertEqual(ColorHex.parse(" #FF8800 ", alpha: true, currentAlpha: 0.5), [1, 0.533, 0, 0.5], "keeps its opacity")
        XCTAssertEqual(ColorHex.parse("#FF880080", alpha: true), [1, 0.533, 0, 0.502])
        XCTAssertNil(ColorHex.parse("#FF880080", alpha: false), "no opacity to set")
        XCTAssertNil(ColorHex.parse("#GG0000", alpha: false))
        XCTAssertNil(ColorHex.parse("#12345", alpha: false))
        XCTAssertNil(ColorHex.parse("", alpha: false))
        // What is written reads back the same.
        let red = [0.875, 0, 0]
        XCTAssertEqual(ColorHex.format(ColorHex.parse(ColorHex.format(red, alpha: false), alpha: false)!, alpha: false), "#DF0000")
    }

    func testIconsTellWhatAnObjectIsFor() throws {
        let snapshot = try SceneSnapshot.decode(json)
        let rig = try XCTUnwrap(snapshot.scene.objects.first { $0.name == "Rig" })
        XCTAssertEqual(rig.systemImage(hasChildren: true), "folder", "an empty object with children is a group")
        XCTAssertEqual(rig.systemImage(hasChildren: false), "circle.dotted")
        XCTAssertEqual(rig.kind(hasChildren: true), "Group")
        let camera = try XCTUnwrap(snapshot.scene.objects.first { $0.name == "Camera" })
        XCTAssertEqual(camera.systemImage(hasChildren: true), "video")
        func object(_ components: [String]) throws -> SceneObject {
            let fields = components.map { "\"\($0)\":{}" }.joined(separator: ",")
            let text = """
                {"id":"00000000-0000-0000-0000-0000000000AA","name":"X","parent":null,"active":true,"components":{\(fields)}}
                """
            return try JSONDecoder().decode(SceneObject.self, from: Data(text.utf8))
        }
        XCTAssertEqual(try object(["Transform", "UIText"]).systemImage, "textformat")
        XCTAssertEqual(try object(["Transform", "Crosshair"]).systemImage, "plus.viewfinder")
        XCTAssertEqual(try object(["Transform", "GameFlow"]).systemImage, "flag.checkered")
        XCTAssertEqual(try object(["MeshRenderer", "Score", "Collider"]).systemImage, "number")
        XCTAssertEqual(try object(["MeshRenderer", "Collider", "FirstPersonController"]).systemImage, "figure.walk")
        XCTAssertEqual(try object(["Collider", "KillZone"]).kind, "Kill Zone")
    }

    func testGroupingPutsTheRootsOfTheSelectionUnderANewObject() throws {
        let snapshot = try SceneSnapshot.decode(json)
        let ids = snapshot.scene.objects.map(\.id)
        let group = UUID()
        // Rig and its Camera, and Crate: Camera goes with Rig. Mixed
        // parents are not the case here: both are at the root.
        let commands = try XCTUnwrap(snapshot.groupCommands([ids[2], ids[1], ids[0]], group: group, name: "Group"))
        XCTAssertEqual(
            commands,
            [
                .createObject(id: group, name: "Group", parent: nil, components: [:]),
                .reparent(group, parent: nil, before: ids[0]),
                .reparent(ids[0], parent: group, before: nil),
                .reparent(ids[2], parent: group, before: nil),
            ])
        // Under different parents: the group goes to the root, at the end.
        let mixed = try XCTUnwrap(snapshot.groupCommands([ids[1], ids[2]], group: group, name: "Group"))
        XCTAssertEqual(mixed[1], .reparent(group, parent: nil, before: nil))
        XCTAssertNil(snapshot.groupCommands([], group: group, name: "Group"))
    }

    func testTransformDefaultsAndDegrees() throws {
        let snapshot = try SceneSnapshot.decode(json)
        let rig = snapshot.scene.objects[0].transform
        XCTAssertEqual(rig.position, [1, 2, 3])
        XCTAssertEqual(rig.rotationDegrees[0], 0, accuracy: 0.001)
        XCTAssertEqual(rig.rotationDegrees[1], 90, accuracy: 0.001)
        XCTAssertEqual(rig.rotationDegrees[2], 0, accuracy: 0.001)
        XCTAssertEqual(snapshot.scene.objects[1].transform, TransformValues(nil))
    }

    func testEulerAnglesMatchKnownQuaternions() {
        func quaternion(yaw: Double, pitch: Double, roll: Double) -> (Double, Double, Double, Double) {
            // q = Ry(yaw) * Rx(pitch) * Rz(roll)
            let (cy, sy) = (cos(yaw / 2), sin(yaw / 2))
            let (cx, sx) = (cos(pitch / 2), sin(pitch / 2))
            let (cz, sz) = (cos(roll / 2), sin(roll / 2))
            return (
                cy * sx * cz + sy * cx * sz, sy * cx * cz - cy * sx * sz, cy * cx * sz - sy * sx * cz,
                cy * cx * cz + sy * sx * sz
            )
        }
        for (pitch, yaw, roll) in [(30.0, 45.0, 10.0), (-60.0, 170.0, -25.0), (0.0, -90.0, 0.0), (89.0, 12.0, 3.0)] {
            let q = quaternion(yaw: yaw * .pi / 180, pitch: pitch * .pi / 180, roll: roll * .pi / 180)
            let euler = TransformValues.eulerDegrees(x: q.0, y: q.1, z: q.2, w: q.3)
            XCTAssertEqual(euler[0], pitch, accuracy: 0.001)
            XCTAssertEqual(euler[1], yaw, accuracy: 0.001)
            XCTAssertEqual(euler[2], roll, accuracy: 0.001)
        }
        XCTAssertEqual(TransformValues.eulerDegrees(x: 0, y: 0, z: 0, w: 0), [0, 0, 0])
        // A half turn around Y is shown as typed: 180, whatever the sign of the quaternion.
        for sign in [1.0, -1.0] {
            XCTAssertEqual(TransformValues.eulerDegrees(x: 0, y: sign, z: 0, w: 0)[1], 180, accuracy: 0.001)
            XCTAssertEqual(TransformValues.eulerDegrees(x: 0, y: sign, z: 0, w: -0.0000001)[1], 180, accuracy: 0.01)
        }
        // Straight up: no NaN, pitch 90.
        let up = quaternion(yaw: 0.5, pitch: .pi / 2, roll: 0)
        XCTAssertEqual(TransformValues.eulerDegrees(x: up.0, y: up.1, z: up.2, w: up.3)[0], 90, accuracy: 0.01)
    }

    func testNumberFormatting() {
        XCTAssertEqual(DS.formatNumber(-0.00001), "0")
        XCTAssertEqual(DS.formatNumber(1.23456), "1.235")
        XCTAssertEqual(DS.formatNumber(12000), "12000")
    }

    func testKnownComponentsGetLabelsAndUnits() throws {
        let objects = try SceneSnapshot.decode(json).scene.objects
        let camera = ComponentPresentation.lines(component: "Camera", value: try XCTUnwrap(objects[1].components["Camera"]))
        XCTAssertEqual(camera.map(\.label), ["Far", "Field of View", "Near"])
        XCTAssertEqual(camera[1].value, .text("45°"))
        XCTAssertEqual(camera[0].value, .text("1000 m"))
        let mesh = ComponentPresentation.lines(component: "MeshRenderer", value: try XCTUnwrap(objects[2].components["MeshRenderer"]))
        XCTAssertEqual(mesh, [
            PropertyLine(label: "Color", value: .color([1, 0.5, 0, 1])), PropertyLine(label: "Mesh", value: .text("Cube")),
        ])
        let unknown = ComponentPresentation.lines(component: "Mystery", value: try XCTUnwrap(objects[2].components["Mystery"]))
        XCTAssertEqual(unknown.map(\.label), ["Level", "Tags"])
    }

    func testColliderShapeIsUnfolded() throws {
        let value = try JSONDecoder().decode(
            JSONValue.self, from: Data(#"{"shape":{"capsule":{"radius":0.4,"height":1.8}},"sensor":false}"#.utf8))
        let lines = ComponentPresentation.lines(component: "Collider", value: value)
        XCTAssertEqual(lines.map(\.label), ["Sensor", "Shape", "Height", "Radius"])
        XCTAssertEqual(lines[1].value, .text("Capsule"))
        XCTAssertEqual(lines[0].value, .text("No"))
    }

    func testHumanize() {
        XCTAssertEqual(ComponentPresentation.humanize("fovY"), "Fov Y")
        XCTAssertEqual(ComponentPresentation.humanize("MeshRenderer"), "Mesh Renderer")
        XCTAssertEqual(ComponentPresentation.humanize("rigid_body"), "Rigid Body")
        XCTAssertEqual(ComponentPresentation.humanize("dynamic"), "Dynamic")
    }
}

final class SceneCommandTests: XCTestCase {
    private let a = UUID(uuidString: "00000000-0000-0000-0000-000000000001")!
    private let b = UUID(uuidString: "00000000-0000-0000-0000-000000000002")!

    private func object(_ transaction: SceneTransaction) throws -> [String: Any] {
        try XCTUnwrap(JSONSerialization.jsonObject(with: Data(try transaction.json().utf8)) as? [String: Any])
    }

    func testTransactionMatchesTheEngineFormat() throws {
        let root = try object(
            SceneTransaction("Move", [.setProperty(a, component: "Transform", path: ["position", "0"], value: .number(2.5))]))
        XCTAssertEqual(root["label"] as? String, "Move")
        let command = try XCTUnwrap((root["commands"] as? [[String: Any]])?.first)
        XCTAssertEqual(command["type"] as? String, "setProperty")
        XCTAssertEqual(command["id"] as? String, a.uuidString)
        XCTAssertEqual(command["path"] as? [String], ["position", "0"])
        XCTAssertEqual(command["value"] as? Double, 2.5)
    }

    func testEveryCommandCarriesItsType() throws {
        let commands: [(SceneCommand, String)] = [
            (.createObject(name: "Cube", parent: nil, components: [:]), "createObject"),
            (.deleteObjects([a]), "deleteObjects"), (.duplicateObjects([a, b]), "duplicateObjects"),
            (.rename(a, "Box"), "rename"), (.setActive(a, false), "setActive"),
            (.reparent(a, parent: b, before: nil), "reparent"),
            (.addComponent(a, component: "Camera", value: nil), "addComponent"),
            (.removeComponent(a, component: "Camera"), "removeComponent"),
        ]
        for (command, type) in commands {
            let encoded = try XCTUnwrap((try object(SceneTransaction("x", [command]))["commands"] as? [[String: Any]])?.first)
            XCTAssertEqual(encoded["type"] as? String, type)
        }
        // A root parent is written as null, not left out: the engine reads it either way.
        let reparent = try object(SceneTransaction("x", [.reparent(a, parent: nil, before: nil)]))
        let fields = try XCTUnwrap((reparent["commands"] as? [[String: Any]])?.first)
        XCTAssertTrue(fields["parent"] is NSNull)
        let add = try object(SceneTransaction("x", [.addComponent(a, component: "Camera", value: nil)]))
        XCTAssertNil(((add["commands"] as? [[String: Any]])?.first)?["value"])
    }

    func testResultDecodes() throws {
        let result = try TransactionResult.decode(#"{"revision":4,"created":["\#(a.uuidString)"],"deleted":[]}"#)
        XCTAssertEqual(result, TransactionResult(revision: 4, created: [a], deleted: []))
    }

    func testPresetsAreDistinctAndModelsAreNamedAfterTheFile() {
        XCTAssertEqual(Set(ObjectPreset.all.map(\.id)).count, ObjectPreset.all.count)
        let model = ObjectPreset.model(path: "models/Old Tree.glb")
        XCTAssertEqual(model.title, "Old Tree")
        XCTAssertEqual(model.components["MeshRenderer"]?.value(at: ["mesh", "model"]), .string("models/Old Tree.glb"))
    }

    func testJSONValueRoundTripsAndWalksPaths() throws {
        let text = #"{"a":[1,{"b":true}],"c":null,"d":"x"}"#
        let value = try JSONDecoder().decode(JSONValue.self, from: Data(text.utf8))
        XCTAssertEqual(value.value(at: ["a", "1", "b"]), .bool(true))
        XCTAssertEqual(value.value(at: ["a", "0"])?.number, 1)
        XCTAssertNil(value.value(at: ["a", "7"]))
        XCTAssertNil(value.value(at: ["d", "x"]))
        let again = try JSONDecoder().decode(JSONValue.self, from: try JSONEncoder().encode(value))
        XCTAssertEqual(again, value)
    }

    func testNumberParsing() {
        XCTAssertEqual(DS.parseNumber(" 2,5 "), 2.5)
        XCTAssertEqual(DS.parseNumber("-0.125"), -0.125)
        XCTAssertEqual(DS.parseNumber("1e2"), 100)
        for bad in ["", "abc", "1.2.3", "nan", "inf", "1 000"] { XCTAssertNil(DS.parseNumber(bad), bad) }
    }
}

final class SceneOrderTests: XCTestCase {
    private func id(_ n: Int) -> UUID { UUID(uuidString: String(format: "00000000-0000-0000-0000-%012d", n))! }

    /// A(1) > B(2) > C(3); D(4); E(5)
    private func snapshot() throws -> SceneSnapshot {
        func object(_ n: Int, _ name: String, _ parent: Int?) -> String {
            let parentText = parent.map { "\"\(id($0).uuidString)\"" } ?? "null"
            return "{\"id\":\"\(id(n).uuidString)\",\"name\":\"\(name)\",\"parent\":\(parentText),\"active\":true,\"components\":{}}"
        }
        let objects = [object(1, "A", nil), object(2, "B", 1), object(3, "C", 2), object(4, "D", nil), object(5, "E", nil)]
        return try SceneSnapshot.decode(
            "{\"revision\":0,\"modified\":false,\"undoLabel\":null,\"redoLabel\":null,\"project\":{\"name\":\"P\"},"
                + "\"scene\":{\"id\":\"s\",\"name\":\"Main\",\"objects\":[\(objects.joined(separator: ","))]}}")
    }

    func testRootsDropDescendantsOfSelectedObjects() throws {
        let scene = try snapshot()
        XCTAssertEqual(scene.roots(of: [id(3), id(1), id(4)]), [id(1), id(4)])
        XCTAssertEqual(scene.roots(of: [id(3), id(2)]), [id(2)])
        XCTAssertEqual(scene.roots(of: [id(3)]), [id(3)])
    }

    func testMoveUpAndDownAmongSiblings() throws {
        let scene = try snapshot()
        XCTAssertNil(scene.moveCommand(id(1), up: true))
        XCTAssertEqual(scene.moveCommand(id(4), up: true), .reparent(id(4), parent: nil, before: id(1)))
        XCTAssertEqual(scene.moveCommand(id(1), up: false), .reparent(id(1), parent: nil, before: id(5)))
        XCTAssertEqual(scene.moveCommand(id(4), up: false), .reparent(id(4), parent: nil, before: nil))
        XCTAssertNil(scene.moveCommand(id(5), up: false))
        XCTAssertNil(scene.moveCommand(id(3), up: true), "an only child cannot move")
    }

    func testSnapshotCarriesTheEditState() throws {
        let scene = try snapshot()
        XCTAssertFalse(scene.modified)
        XCTAssertNil(scene.undoLabel)
    }
}

final class CatalogTests: XCTestCase {
    private let json = """
        {"version":1,"components":[
          {"name":"Transform","title":"Transform","category":"General","description":"Place.","default":{},"requires":[],"removable":false,
           "fields":[{"path":["position"],"label":"Position","kind":"vector3","unit":""},
                     {"path":["rotationDegrees"],"label":"Rotation","kind":"rotationDegrees"}]},
          {"name":"Camera","title":"Camera","category":"Rendering","description":"The point of view.","default":{"fovY":0.785},"requires":[],"removable":true,
           "fields":[{"path":["fovY"],"label":"Field of View","kind":"angle"},
                     {"path":["near"],"label":"Near","kind":"number","unit":"m","min":0.001},
                     {"path":["later"],"label":"Later","kind":"hologram"}]},
          {"name":"Collider","title":"Collider","category":"Physics","description":"Shape.","default":{},"requires":[],"removable":true,
           "fields":[{"path":["shape"],"label":"Shape","kind":"variant","options":[
               {"key":"box","label":"Box","default":{"size":[1,1,1]},"fields":[{"path":["size"],"label":"Size","kind":"vector3","unit":"m"}]}]},
             {"path":["sensor"],"label":"Sensor","kind":"bool"}]},
          {"name":"RigidBody","title":"Rigid Body","category":"Physics","description":"Moves.","default":{},"requires":["Collider"],"removable":true,
           "fields":[{"path":["type"],"label":"Body Type","kind":"choice","options":[{"value":"dynamic","label":"Dynamic"}]}]}
        ]}
        """

    func testDecodesEveryKindAndKeepsUnknownOnes() throws {
        let catalog = try ComponentCatalog.decode(json)
        XCTAssertEqual(catalog.components.count, 4)
        let camera = try XCTUnwrap(catalog.component("Camera"))
        XCTAssertEqual(camera.fields[0].kind, .angle(min: nil))
        XCTAssertEqual(camera.fields[1].kind, .number(unit: "m", min: 0.001))
        XCTAssertEqual(camera.fields[2].kind, .unknown("hologram"))
        guard case .variant(let options) = try XCTUnwrap(catalog.component("Collider")).fields[0].kind else {
            return XCTFail("shape should be a variant")
        }
        XCTAssertEqual(options.first?.fields.first?.kind, .vector3(unit: "m"))
        XCTAssertEqual(catalog.component("RigidBody")?.requires, ["Collider"])
    }

    func testAddableLeavesOutWhatIsPresentAndWhatCannotBeRemoved() throws {
        let catalog = try ComponentCatalog.decode(json)
        let groups = catalog.addable(to: ["Transform", "Camera"])
        XCTAssertEqual(groups.map(\.category), ["Physics"])
        XCTAssertEqual(groups.first?.items.map(\.name), ["Collider", "RigidBody"])
        XCTAssertEqual(catalog.addable(to: [], matching: "view").flatMap(\.items).map(\.name), ["Camera"])
        XCTAssertTrue(catalog.addable(to: [], matching: "zzz").isEmpty)
    }

    func testBehaviorMetadataAndSynonymSearch() throws {
        let json = """
            {"version":2,"components":[
              {"id":"hydro.score","version":1,"name":"Score","title":"Score","category":"Gameplay","description":"A number.",
               "default":{"initial":0},"requires":[],"removable":true,"behavior":true,"synonyms":["points","counter"],
               "fields":[{"path":["initial"],"label":"Initial","kind":"number","unit":""}],
               "live":[{"key":"value","label":"Value","unit":""}],
               "events":[{"id":"changed","label":"On Changed","description":"Changed.","parameters":[]}],
               "actions":[{"id":"add","label":"Add","description":"Adds.","parameters":[{"name":"amount","label":"Amount","kind":"float"}]}]}
            ]}
            """
        let catalog = try ComponentCatalog.decode(json)
        let score = try XCTUnwrap(catalog.component("Score"))
        XCTAssertEqual(score.stableID, "hydro.score")
        XCTAssertTrue(score.behavior)
        XCTAssertEqual(score.live.map(\.key), ["value"])
        XCTAssertEqual(score.events.map(\.id), ["changed"])
        XCTAssertEqual(score.actions.first?.parameters.first?.name, "amount")
        XCTAssertEqual(catalog.addable(to: [], matching: "points").flatMap(\.items).map(\.name), ["Score"])
        // The older catalog shape still decodes, with plain defaults.
        let old = try ComponentCatalog.decode(self.json)
        XCTAssertFalse(try XCTUnwrap(old.component("Camera")).behavior)
        XCTAssertEqual(old.component("Camera")?.stableID, "Camera")
    }

    /// A rule with `present` is met when there is a value at its path at all:
    /// the color of a primitive matters, the color of a model does not.
    func testDimmingByThePresenceOfAKey() throws {
        let json = """
            {"version":7,"components":[
              {"name":"Renderer","title":"Renderer","category":"Rendering","description":"Draws.",
               "default":{"mesh":{"primitive":"cube"},"color":[1,1,1,1]},
               "fields":[
                 {"path":["color"],"label":"Color","kind":"color","alpha":true,
                  "enabledBy":{"path":["mesh","primitive"],"present":true}}]}
            ]}
            """
        let renderer = try XCTUnwrap(try ComponentCatalog.decode(json).component("Renderer"))
        let rule = try XCTUnwrap(renderer.fields[0].enabledBy)
        XCTAssertTrue(rule.isMet(in: renderer.default))
        let model = JSONValue.object(["mesh": .object(["model": .string("models/gem.glb")])])
        XCTAssertFalse(rule.isMet(in: model))
        XCTAssertFalse(rule.isMet(in: nil))
    }

    func testSectionsHelpDimmingAndComputedValues() throws {
        let json = """
            {"version":5,"components":[
              {"name":"Jumper","title":"Jumper","category":"Movement","description":"Jumps.",
               "default":{"preset":"fast","basedOn":"fast","jump":{"on":true,"velocity":5,"gravity":10},"model":"arena","limit":3},
               "fields":[
                 {"path":["jump","velocity"],"label":"Velocity","kind":"number","unit":"m/s","section":"Jump","help":"Upward speed.",
                  "enabledBy":{"path":["jump","on"],"equals":true}},
                 {"path":["preset"],"label":"Preset","kind":"choice","options":[{"value":"fast","label":"Fast"}]},
                 {"path":["limit"],"label":"Limit","kind":"angle","min":0,"section":"Advanced",
                  "enabledBy":{"path":["model"],"equals":"arena"}},
                 {"path":["jump","on"],"label":"Jump","kind":"bool","section":"Jump"}],
               "readouts":[
                 {"label":"Height","unit":"m","section":"Jump","formula":"jumpHeight","inputs":[["jump","velocity"],["jump","gravity"]],"help":"h"},
                 {"label":"Duration","unit":"s","section":"Jump","formula":"jumpDuration","inputs":[["jump","velocity"],["jump","gravity"]],"help":"d"},
                 {"label":"Odd","unit":"","section":"Jump","formula":"unknown","inputs":[["jump","velocity"],["jump","gravity"]],"help":""}],
               "presets":{"field":"preset","baseField":"basedOn","custom":"custom","owned":["jump"],
                          "values":[{"value":"fast","label":"Fast","data":{"jump":{}}}]}}
            ]}
            """
        let mover = try XCTUnwrap(try ComponentCatalog.decode(json).component("Jumper"))
        // Ungrouped properties first, then the sections in the order they appear.
        XCTAssertEqual(mover.groups.map(\.section), [nil, "Jump", "Advanced"])
        XCTAssertEqual(mover.groups[1].fields.map(\.label), ["Velocity", "Jump"])
        XCTAssertEqual(mover.fields[0].help, "Upward speed.")
        XCTAssertEqual(mover.fields[2].kind, .angle(min: 0))

        let velocity = try XCTUnwrap(mover.fields[0].enabledBy)
        XCTAssertTrue(velocity.isMet(in: mover.default))
        let off = JSONValue.object(["jump": .object(["on": .bool(false)])])
        XCTAssertFalse(velocity.isMet(in: off))
        XCTAssertFalse(velocity.isMet(in: nil))
        XCTAssertTrue(try XCTUnwrap(mover.fields[2].enabledBy).isMet(in: mover.default))

        XCTAssertEqual(mover.readouts[0].value(in: mover.default), 1.25)
        XCTAssertEqual(mover.readouts[1].value(in: mover.default), 1)
        XCTAssertNil(mover.readouts[2].value(in: mover.default), "an unknown formula shows nothing")
        XCTAssertNil(mover.readouts[0].value(in: off), "a missing input shows nothing")
        let weightless = JSONValue.object(["jump": .object(["velocity": .number(5), "gravity": .number(0)])])
        XCTAssertNil(mover.readouts[0].value(in: weightless), "no division by zero")

        XCTAssertEqual(mover.presets?.label("fast"), "Fast")
        XCTAssertEqual(mover.presets?.label("gone"), "gone")
    }

    func testLinksAreReadFromTheSceneAndWrittenAsCommands() throws {
        let target = UUID()
        let json = """
            {"id":"\(UUID().uuidString)","name":"Button","parent":null,"active":true,"components":{
              "Interactable":{},
              "Bindings":{"links":[
                {"component":"Interactable","event":"interacted","target":"\(target.uuidString.lowercased())",
                 "targetComponent":"Score","action":"add","parameters":{"amount":3}},
                {"component":"Interactable","event":"interacted","target":null,"targetComponent":"Timer","action":"stop"},
                {"broken":true}]}}}
            """
        let button = try JSONDecoder().decode(SceneObject.self, from: Data(json.utf8))
        let links = button.bindings(in: "Bindings")
        // What is not a link is left out; the others keep their place in the list.
        XCTAssertEqual(links.map(\.index), [0, 1])
        XCTAssertEqual(links[0].binding.target, target)
        XCTAssertEqual(links[0].binding.parameters, ["amount": .number(3)])
        XCTAssertNil(links[1].binding.target)
        XCTAssertEqual(links[1].binding.parameters, [:])
        XCTAssertTrue(button.bindings(in: "Elsewhere").isEmpty)

        let object = UUID()
        let add = try SceneTransaction("Link", [.addBinding(object, links[0].binding)]).json()
        XCTAssertTrue(add.contains(#""type":"addBinding""#), add)
        XCTAssertTrue(add.contains(#""targetComponent":"Score""#) && add.contains(#""amount":3"#), add)
        let remove = try SceneTransaction("Unlink", [.removeBinding(object, index: 2)]).json()
        XCTAssertTrue(remove.contains(#""type":"removeBinding""#) && remove.contains(#""index":2"#), remove)
    }

    func testSettingsOfD2OStudioAreTakenOverOnceWithoutReplacingAny() throws {
        let legacyName = "hydro-migration-legacy-\(UUID().uuidString)"
        let currentName = "hydro-migration-current-\(UUID().uuidString)"
        let legacy = try XCTUnwrap(UserDefaults(suiteName: legacyName))
        let current = try XCTUnwrap(UserDefaults(suiteName: currentName))
        defer {
            UserDefaults.standard.removePersistentDomain(forName: legacyName)
            UserDefaults.standard.removePersistentDomain(forName: currentName)
        }
        legacy.set("/Users/me/Games", forKey: "lastProjectLocation")
        legacy.set("dark", forKey: "appearance")
        legacy.set(Data("recents".utf8), forKey: "recentProjects")
        current.set("light", forKey: "appearance")

        let copied = PreferenceMigration.run(from: legacy.dictionaryRepresentation().filter { ["lastProjectLocation", "appearance", "recentProjects"].contains($0.key) }, into: current)
        XCTAssertEqual(copied, ["lastProjectLocation", "recentProjects"])
        XCTAssertEqual(current.string(forKey: "lastProjectLocation"), "/Users/me/Games")
        XCTAssertEqual(current.data(forKey: "recentProjects"), Data("recents".utf8))
        XCTAssertEqual(current.string(forKey: "appearance"), "light", "a setting already there is kept")
        XCTAssertEqual(legacy.string(forKey: "appearance"), "dark", "the old settings are not touched")

        // Once only: a later change of the old settings is not copied again.
        legacy.set("/elsewhere", forKey: "lastProjectLocation")
        current.removeObject(forKey: "lastProjectLocation")
        XCTAssertEqual(PreferenceMigration.run(from: ["lastProjectLocation": "/elsewhere"], into: current), [])
        XCTAssertNil(current.string(forKey: "lastProjectLocation"))
        // Nothing to take over: done all the same.
        let fresh = try XCTUnwrap(UserDefaults(suiteName: currentName + "-fresh"))
        defer { UserDefaults.standard.removePersistentDomain(forName: currentName + "-fresh") }
        XCTAssertEqual(PreferenceMigration.run(from: nil, into: fresh), [])
        XCTAssertTrue(fresh.bool(forKey: PreferenceMigration.doneKey))
    }

    func testSharedValue() {
        XCTAssertEqual(SharedValue([1.0, 1.0]), .same(1.0))
        XCTAssertEqual(SharedValue([1.0, 2.0]), .mixed)
        XCTAssertEqual(SharedValue<Double>([1.0, nil]), .missing)
        XCTAssertEqual(SharedValue<Double>([]), .missing)
    }
}

final class AssetTests: XCTestCase {
    private var project: URL!
    private var outside: URL!

    override func setUpWithError() throws {
        let base = FileManager.default.temporaryDirectory.appendingPathComponent("d2o assets \(UUID().uuidString)")
        project = base.appendingPathComponent("Game")
        outside = base.appendingPathComponent("Downloads")
        try FileManager.default.createDirectory(at: project, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: outside, withIntermediateDirectories: true)
    }

    override func tearDown() {
        try? FileManager.default.removeItem(at: project.deletingLastPathComponent())
    }

    func testImportCopiesWithoutOverwriting() throws {
        let source = outside.appendingPathComponent("gem.glb")
        try Data("one".utf8).write(to: source)
        XCTAssertEqual(try AssetLibrary.importModel(from: source, projectRoot: project), "models/gem.glb")
        try Data("two".utf8).write(to: source)
        XCTAssertEqual(try AssetLibrary.importModel(from: source, projectRoot: project), "models/gem 2.glb")
        let models = project.appendingPathComponent("assets/models")
        XCTAssertEqual(try String(contentsOf: models.appendingPathComponent("gem.glb"), encoding: .utf8), "one")
        XCTAssertEqual(try String(contentsOf: models.appendingPathComponent("gem 2.glb"), encoding: .utf8), "two")
        XCTAssertTrue(FileManager.default.fileExists(atPath: source.path), "the source stays")
        // A file already in the project is not copied onto itself.
        XCTAssertEqual(
            try AssetLibrary.importModel(from: models.appendingPathComponent("gem.glb"), projectRoot: project), "models/gem.glb")
        XCTAssertEqual(AssetLibrary.list(projectRoot: project).map(\.path), ["models/gem 2.glb", "models/gem.glb"])
        // The file that holds an asset's identity is not listed as an asset.
        try Data("{}".utf8).write(to: models.appendingPathComponent("gem.glb.meta.json"))
        XCTAssertEqual(AssetLibrary.list(projectRoot: project).map(\.path), ["models/gem 2.glb", "models/gem.glb"])
    }

    /// A .gltf with everything inside becomes one .glb: same content, the
    /// buffers in the binary chunk, a data: image as a view of it.
    func testASelfContainedGltfIsImportedAsGlb() throws {
        let bytes = Data([1, 2, 3, 4, 5])
        let png = Data([0x89, 0x50, 0x4E, 0x47])
        let json = """
            {"asset": {"version": "2.0"}, "animations": [{"name": "Walk"}],
             "buffers": [{"uri": "data:application/octet-stream;base64,\(bytes.base64EncodedString())", "byteLength": 5}],
             "bufferViews": [{"buffer": 0, "byteOffset": 1, "byteLength": 4}],
             "images": [{"uri": "data:image/png;base64,\(png.base64EncodedString())"}]}
            """
        let source = outside.appendingPathComponent("Zombie Basic.gltf")
        try Data(json.utf8).write(to: source)
        XCTAssertEqual(try AssetLibrary.importModel(from: source, projectRoot: project), "models/Zombie Basic.glb")
        let glb = try Data(contentsOf: project.appendingPathComponent("assets/models/Zombie Basic.glb"))
        XCTAssertEqual(glb.prefix(4), Data("glTF".utf8))
        let word = { (at: Int) in glb[at..<at + 4].withUnsafeBytes { UInt32(littleEndian: $0.loadUnaligned(as: UInt32.self)) } }
        XCTAssertEqual(Int(word(8)), glb.count, "total length")
        let jsonLength = Int(word(12))
        let root = try XCTUnwrap(JSONSerialization.jsonObject(with: glb[20..<20 + jsonLength]) as? [String: Any])
        let buffers = try XCTUnwrap(root["buffers"] as? [[String: Any]])
        XCTAssertEqual(buffers.count, 1)
        XCTAssertNil(buffers[0]["uri"], "the binary chunk, not a URI")
        let image = try XCTUnwrap((root["images"] as? [[String: Any]])?.first)
        XCTAssertNil(image["uri"])
        XCTAssertEqual(image["mimeType"] as? String, "image/png")
        let views = try XCTUnwrap(root["bufferViews"] as? [[String: Any]])
        let binary = glb[(20 + jsonLength + 8)...]
        let view = views[try XCTUnwrap(image["bufferView"] as? Int)]
        let start = binary.startIndex + (view["byteOffset"] as? Int ?? 0)
        XCTAssertEqual(binary[start..<start + png.count], png, "the image bytes")
        XCTAssertEqual(binary[binary.startIndex + 1..<binary.startIndex + 5], bytes[1...], "the first view still points at its bytes")
        XCTAssertEqual((root["animations"] as? [[String: Any]])?.first?["name"] as? String, "Walk")
    }

    func testAGltfThatNeedsOtherFilesIsRefused() throws {
        let source = outside.appendingPathComponent("scene.gltf")
        try Data(#"{"asset": {"version": "2.0"}, "buffers": [{"uri": "scene.bin", "byteLength": 4}]}"#.utf8).write(to: source)
        XCTAssertThrowsError(try AssetLibrary.importModel(from: source, projectRoot: project)) { error in
            XCTAssertEqual(error as? AssetError, .externalFiles("scene.gltf", ["scene.bin"]))
            XCTAssertTrue(error.localizedDescription.contains("scene.bin"))
        }
        XCTAssertEqual(AssetLibrary.list(projectRoot: project), [])
    }

    func testOtherFormatsAreRefusedWithAReason() throws {
        let gltf = outside.appendingPathComponent("scene.gltf")
        try Data("{}".utf8).write(to: gltf)
        XCTAssertThrowsError(try AssetLibrary.importModel(from: gltf, projectRoot: project)) { error in
            XCTAssertEqual(error as? AssetError, .unsupported("scene.gltf"))
            XCTAssertTrue(error.localizedDescription.contains(".glb"))
        }
        XCTAssertThrowsError(
            try AssetLibrary.importModel(from: outside.appendingPathComponent("missing.glb"), projectRoot: project))
        XCTAssertEqual(AssetLibrary.list(projectRoot: project), [])
    }

    func testListSkipsHiddenFilesAndTellsKinds() throws {
        let assets = project.appendingPathComponent("assets")
        try FileManager.default.createDirectory(at: assets.appendingPathComponent("textures"), withIntermediateDirectories: true)
        try Data().write(to: assets.appendingPathComponent("textures/wall.PNG"))
        try Data().write(to: assets.appendingPathComponent(".DS_Store"))
        try Data().write(to: assets.appendingPathComponent("notes.txt"))
        let items = AssetLibrary.list(projectRoot: project)
        XCTAssertEqual(items.map(\.path), ["notes.txt", "textures/wall.PNG"])
        XCTAssertEqual(items.map(\.kind), [.other, .image])
    }
}

final class NumberRuleTests: XCTestCase {
    func testAcceptsNumbersAndExplainsRefusals() {
        XCTAssertEqual(NumberRule().check("-3,5"), .success(-3.5))
        XCTAssertEqual(NumberRule().check("fast"), .failure(.notANumber))
        XCTAssertEqual(NumberRule(minimum: 0.001).check("0"), .failure(.belowMinimum(0.001)))
        XCTAssertEqual(NumberRule(minimum: 0).check("0"), .success(0))
        XCTAssertEqual(NumberProblem.belowMinimum(0.5).message, "The smallest value is 0.5.")
    }
}

final class GameExporterTests: XCTestCase {
    private var folder: URL!
    private var project: URL!
    private var runtime: URL!

    override func setUpWithError() throws {
        folder = FileManager.default.temporaryDirectory.appendingPathComponent("d2o export \(UUID().uuidString)")
        project = folder.appendingPathComponent("My Île")
        try FileManager.default.createDirectory(at: project.appendingPathComponent("scenes"), withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: project.appendingPathComponent("assets/models"), withIntermediateDirectories: true)
        try #"{"schemaVersion":1,"name":"My Île","mainScene":"scenes/Main.scene.json"}"#
            .write(to: project.appendingPathComponent("project.json"), atomically: true, encoding: .utf8)
        try #"{"schemaVersion":1,"id":"s","name":"Main","objects":[]}"#
            .write(to: project.appendingPathComponent("scenes/Main.scene.json"), atomically: true, encoding: .utf8)
        try Data("glb".utf8).write(to: project.appendingPathComponent("assets/models/rock.glb"))
        try Data("x".utf8).write(to: project.appendingPathComponent(".DS_Store"))
        runtime = folder.appendingPathComponent("player")
        try "#!/bin/sh\nexit 0\n".write(to: runtime, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: runtime.path)
    }

    override func tearDown() {
        try? FileManager.default.removeItem(at: folder)
    }

    private func exists(_ url: URL, _ path: String) -> Bool {
        FileManager.default.fileExists(atPath: url.appendingPathComponent(path).path)
    }

    /// What the engine would list for the test project.
    private let closure = ProjectClosure(files: ["project.json", "scenes/Main.scene.json", "assets/models/rock.glb"])

    func testExportBuildsAStandaloneBundle() throws {
        let app = folder.appendingPathComponent("My Île.app")
        var signed: URL?
        try Data("glb".utf8).write(to: project.appendingPathComponent("assets/models/unused.glb"))
        try GameExporter.export(project: project, closure: closure, to: app, runtime: runtime) { signed = $0 }
        XCTAssertNotNil(signed, "the bundle is signed before it is moved into place")
        XCTAssertTrue(exists(app, "Contents/MacOS/my-ile"))
        XCTAssertTrue(FileManager.default.isExecutableFile(atPath: app.appendingPathComponent("Contents/MacOS/my-ile").path))
        XCTAssertTrue(exists(app, "Contents/Resources/project/project.json"))
        XCTAssertTrue(exists(app, "Contents/Resources/project/scenes/Main.scene.json"))
        XCTAssertTrue(exists(app, "Contents/Resources/project/assets/models/rock.glb"))
        XCTAssertFalse(exists(app, "Contents/Resources/project/.DS_Store"), "hidden files stay behind")
        XCTAssertFalse(exists(app, "Contents/Resources/project/assets/models/unused.glb"), "only the closure ships")
        XCTAssertTrue(GameExporter.isExportedGame(app))
        let plist = try XCTUnwrap(
            PropertyListSerialization.propertyList(
                from: Data(contentsOf: app.appendingPathComponent("Contents/Info.plist")), format: nil) as? [String: Any])
        XCTAssertEqual(plist["CFBundleExecutable"] as? String, "my-ile")
        XCTAssertEqual(plist["CFBundleName"] as? String, "My Île")
        XCTAssertEqual(plist["CFBundleIdentifier"] as? String, "com.hydro.game.my-ile")
        XCTAssertEqual(plist["HydroExportedGame"] as? Bool, true)
        XCTAssertNil(plist["D2OExportedGame"], "a new export carries only the current key")
        // The project is untouched and no staging folder is left.
        XCTAssertTrue(exists(project, ".DS_Store"))
        XCTAssertEqual(try FileManager.default.contentsOfDirectory(atPath: folder.path).filter { $0.contains(".exporting-") }, [])
    }

    func testExportReplacesItsOwnGameButNeverSomethingElse() throws {
        let app = folder.appendingPathComponent("Game.app")
        try GameExporter.export(project: project, closure: closure, to: app, runtime: runtime) { _ in }
        try Data("new".utf8).write(to: project.appendingPathComponent("assets/models/tree.glb"))
        var grown = closure
        grown.files.append("assets/models/tree.glb")
        try GameExporter.export(project: project, closure: grown, to: app, runtime: runtime) { _ in }
        XCTAssertTrue(exists(app, "Contents/Resources/project/assets/models/tree.glb"))

        let foreign = folder.appendingPathComponent("Photos.app")
        try FileManager.default.createDirectory(at: foreign.appendingPathComponent("Contents"), withIntermediateDirectories: true)
        try "mine".write(to: foreign.appendingPathComponent("Contents/keep.txt"), atomically: true, encoding: .utf8)
        XCTAssertThrowsError(try GameExporter.export(project: project, closure: closure, to: foreign, runtime: runtime) { _ in }) { error in
            XCTAssertEqual(error as? ExportError, .destinationTaken(foreign))
        }
        XCTAssertTrue(exists(foreign, "Contents/keep.txt"))
    }

    /// A game exported when the app was public as D2O Studio is still
    /// recognised as one of ours, and can be exported over.
    func testAGameExportedByD2OStudioIsReplacedByANewExport() throws {
        let old = folder.appendingPathComponent("Old Game.app")
        try FileManager.default.createDirectory(at: old.appendingPathComponent("Contents/MacOS"), withIntermediateDirectories: true)
        let legacy: [String: Any] = ["CFBundleIdentifier": "com.d2o.game.old-game", "D2OExportedGame": true]
        try PropertyListSerialization.data(fromPropertyList: legacy, format: .xml, options: 0)
            .write(to: old.appendingPathComponent("Contents/Info.plist"))
        XCTAssertTrue(GameExporter.isExportedGame(old))
        try GameExporter.export(project: project, closure: closure, to: old, runtime: runtime) { _ in }
        let plist = try XCTUnwrap(
            PropertyListSerialization.propertyList(
                from: Data(contentsOf: old.appendingPathComponent("Contents/Info.plist")), format: nil) as? [String: Any])
        // Replaced: the identifier now comes from the project, under the Hydro prefix.
        XCTAssertEqual(plist["CFBundleIdentifier"] as? String, "com.hydro.game.my-ile")
        XCTAssertEqual(plist["HydroExportedGame"] as? Bool, true)
        XCTAssertNil(plist["D2OExportedGame"])
    }

    func testExportFailsCleanly() throws {
        let app = folder.appendingPathComponent("Game.app")
        XCTAssertThrowsError(try GameExporter.export(project: project, closure: closure, to: app, runtime: nil)) {
            XCTAssertEqual($0 as? ExportError, .runtimeMissing)
        }
        XCTAssertThrowsError(
            try GameExporter.export(project: project, closure: closure, to: app, runtime: folder.appendingPathComponent("nope"))
        ) { XCTAssertEqual($0 as? ExportError, .runtimeMissing) }

        // Signing fails: nothing is left at the destination.
        struct Refused: Error {}
        XCTAssertThrowsError(try GameExporter.export(project: project, closure: closure, to: app, runtime: runtime) { _ in throw Refused() })
        XCTAssertFalse(FileManager.default.fileExists(atPath: app.path))
        XCTAssertEqual(try FileManager.default.contentsOfDirectory(atPath: folder.path).filter { $0.contains(".exporting-") }, [])

        // A problem the engine lists blocks the export, in its words.
        let missing = ProjectClosure(files: closure.files, problems: ["Mesh Renderer of “Rock”: its Model models/rock.glb is missing."])
        XCTAssertThrowsError(try GameExporter.export(project: project, closure: missing, to: app, runtime: runtime) { _ in }) { error in
            XCTAssertTrue(error.localizedDescription.contains("models/rock.glb is missing"), error.localizedDescription)
        }
        // A path that leaves the project is refused.
        let escaping = ProjectClosure(files: ["project.json", "../secret.txt"])
        XCTAssertThrowsError(try GameExporter.export(project: project, closure: escaping, to: app, runtime: runtime) { _ in })
        XCTAssertFalse(FileManager.default.fileExists(atPath: app.path))
    }

    func testSlug() {
        XCTAssertEqual(GameExporter.slug("My Île déserte!"), "my-ile-deserte")
        XCTAssertEqual(GameExporter.slug("  "), "game")
        XCTAssertEqual(GameExporter.slug("STARHOP 2"), "starhop-2")
        XCTAssertEqual(GameExporter.slug("日本"), "game")
    }
}

final class TemplateChooserTests: XCTestCase {
    private func template(_ id: String, available: Bool) -> ProjectTemplate {
        ProjectTemplate(
            manifest: TemplateManifest(
                schemaVersion: 1, id: id, name: id, description: "", category: "", version: "1.0.0",
                availability: available ? .available : .comingSoon, order: 0, symbol: "cube", preview: nil,
                requires: nil, startScene: nil, licenses: nil),
            directory: URL(fileURLWithPath: "/tmp/\(id)"))
    }

    /// Row 1: empty, fp, tp(soon). Row 2: td(soon), plat(soon), iso.
    private var chooser: TemplateChooser {
        TemplateChooser(templates: [
            template("empty", available: true), template("fp", available: true), template("tp", available: false),
            template("td", available: false), template("plat", available: false), template("iso", available: true),
        ])
    }

    func testStartsOnTheFirstAvailableTemplate() {
        XCTAssertEqual(chooser.selectedID, "empty")
        XCTAssertTrue(chooser.canContinue)
        let none = TemplateChooser(templates: [template("soon", available: false)])
        XCTAssertNil(none.selectedID)
        XCTAssertFalse(none.canContinue)
        XCTAssertEqual(TemplateChooser(templates: chooser.templates, selectedID: "fp").selectedID, "fp")
        XCTAssertEqual(TemplateChooser(templates: chooser.templates, selectedID: "tp").selectedID, "empty")
    }

    func testAComingSoonTemplateCannotBeSelected() {
        var c = chooser
        XCTAssertFalse(c.select("tp"))
        XCTAssertFalse(c.select("unknown"))
        XCTAssertEqual(c.selectedID, "empty")
        XCTAssertTrue(c.select("iso"))
        XCTAssertEqual(c.selected?.id, "iso")
    }

    func testArrowsSkipComingSoonCardsAndStopAtTheEdges() {
        var c = chooser
        c.move(.right, columns: 3)
        XCTAssertEqual(c.selectedID, "fp")
        c.move(.right, columns: 3)
        XCTAssertEqual(c.selectedID, "fp", "the next card is coming soon and the row ends")
        c.move(.down, columns: 3)
        XCTAssertEqual(c.selectedID, "fp", "the card below is coming soon and nothing follows in the column")
        c.move(.left, columns: 3)
        c.move(.left, columns: 3)
        XCTAssertEqual(c.selectedID, "empty")
        c.move(.up, columns: 3)
        XCTAssertEqual(c.selectedID, "empty")
        XCTAssertTrue(c.select("iso"))
        c.move(.up, columns: 3)
        XCTAssertEqual(c.selectedID, "iso", "the card above is coming soon")
        c.move(.left, columns: 3)
        XCTAssertEqual(c.selectedID, "iso", "nothing available to the left on this row")
    }
}

final class MadeWithHydroSettingTests: XCTestCase {
    /// On when project.json does not say; written without touching the rest.
    func testTheSettingIsOnByDefaultAndKeepsTheOtherKeys() throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent("hydro splash \(UUID().uuidString)")
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        addTeardownBlock { try? FileManager.default.removeItem(at: folder) }
        let file = folder.appendingPathComponent(ProjectManifest.fileName)
        try Data(
            #"{"schemaVersion": 1, "name": "Last Stand", "mainScene": "scenes/Main.scene.json", "template": {"id": "first-person", "version": "1.1.0"}}"#
                .utf8
        ).write(to: file)
        XCTAssertTrue(ProjectManifest.showsMadeWithHydro(in: folder))
        let before = try Data(contentsOf: file)
        try ProjectManifest.setShowsMadeWithHydro(true, in: folder)
        XCTAssertEqual(try Data(contentsOf: file), before, "already on: nothing written")

        try ProjectManifest.setShowsMadeWithHydro(false, in: folder)
        XCTAssertFalse(ProjectManifest.showsMadeWithHydro(in: folder))
        let manifest = try ProjectManifest.read(from: folder)
        XCTAssertEqual(manifest.name, "Last Stand")
        XCTAssertEqual(manifest.template?.id, "first-person")
        try ProjectManifest.setShowsMadeWithHydro(true, in: folder)
        XCTAssertTrue(ProjectManifest.showsMadeWithHydro(in: folder))
    }
}
