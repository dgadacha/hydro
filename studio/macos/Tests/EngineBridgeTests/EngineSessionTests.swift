import StudioKit
import XCTest

@testable import EngineBridge

/// Runs against the real Rust library. `D2O_REPO_ROOT` is set by scripts/build-studio.sh.
@MainActor
final class EngineSessionTests: XCTestCase {
    private var repoRoot: URL {
        get throws {
            let path = try XCTUnwrap(
                ProcessInfo.processInfo.environment["D2O_REPO_ROOT"],
                "run the tests with scripts/build-studio.sh test")
            return URL(fileURLWithPath: path)
        }
    }

    func testABIVersionMatchesTheHeader() {
        XCTAssertEqual(EngineSession.abiVersion, EngineSession.expectedABIVersion)
    }

    func testMissingProjectIsAReadableError() {
        XCTAssertThrowsError(try EngineSession(projectRoot: URL(fileURLWithPath: "/nonexistent/d2o"))) { error in
            let message = String(describing: error)
            XCTAssertTrue(message.contains("does not exist"), message)
            XCTAssertFalse((error as? EngineError)?.isFatal ?? true)
        }
    }

    func testFolderWithoutProjectFileIsAReadableError() throws {
        let folder = FileManager.default.temporaryDirectory
            .appendingPathComponent("d2o-empty-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        XCTAssertThrowsError(try EngineSession(projectRoot: folder)) { error in
            XCTAssertTrue(String(describing: error).contains("project.json"), "\(error)")
        }
    }

    func testSessionLoadsTheSceneAndTicksWithoutAViewport() throws {
        let session = try EngineSession(
            projectRoot: try repoRoot.appendingPathComponent("examples/basic-scene"))
        defer { session.close() }

        let before = try session.stats()
        XCTAssertEqual(before.objects, 8)
        XCTAssertFalse(before.viewportAttached)
        for _ in 0..<30 { try session.tick() }
        let after = try session.stats()
        XCTAssertEqual(after.ticks, before.ticks + 30)

        XCTAssertThrowsError(try session.resizeViewport(ViewportSize(widthPx: 10, heightPx: 10, scale: 2)))
        XCTAssertThrowsError(try session.requestScreenshot(to: URL(fileURLWithPath: "/tmp/never.png")))
        try session.detachViewport()  // no viewport: allowed, does nothing
    }

    func testInputMovesTheEditorCamera() throws {
        let session = try EngineSession(
            projectRoot: try repoRoot.appendingPathComponent("templates/empty-3d/project"))
        defer { session.close() }
        let start = try session.cameraState()

        try session.pointerMoved(x: 100, y: 100)
        try session.pointerButton(.primary, pressed: true)
        try session.pointerMoved(x: 180, y: 130)
        try session.pointerButton(.primary, pressed: false)
        try session.scroll(dx: 0, dy: 120)
        try session.tick()

        let end = try session.cameraState()
        XCTAssertNotEqual(end.yaw, start.yaw)
        XCTAssertNotEqual(end.pitch, start.pitch)
        XCTAssertLessThan(end.distance, start.distance)
        XCTAssertEqual(end.pivot, start.pivot)
    }

    func testClosedSessionReportsErrorsInsteadOfCrashing() throws {
        let session = try EngineSession(
            projectRoot: try repoRoot.appendingPathComponent("templates/empty-3d/project"))
        session.close()
        session.close()
        XCTAssertFalse(session.isOpen)
        XCTAssertThrowsError(try session.tick())
    }

    func testTwentySessionsCanBeOpenedAndClosed() throws {
        let root = try repoRoot.appendingPathComponent("templates/empty-3d/project")
        for _ in 0..<20 {
            let session = try EngineSession(projectRoot: root)
            try session.tick()
            session.close()
        }
    }

    func testSceneSnapshotDescribesTheLoadedScene() throws {
        let session = try EngineSession(
            projectRoot: try repoRoot.appendingPathComponent("examples/basic-scene"))
        defer { session.close() }
        let json = try session.sceneSnapshotJSON()
        let root = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(json.utf8)) as? [String: Any])
        XCTAssertEqual(root["revision"] as? Int, 0)
        XCTAssertEqual(try session.editorState().sceneRevision, 0)
        let scene = try XCTUnwrap(root["scene"] as? [String: Any])
        let objects = try XCTUnwrap(scene["objects"] as? [[String: Any]])
        XCTAssertEqual(objects.count, try session.stats().objects)
        XCTAssertNotNil((root["project"] as? [String: Any])?["name"] as? String)
        XCTAssertNotNil(UUID(uuidString: try XCTUnwrap(objects.first?["id"] as? String)))
    }

    // MARK: Editing

    /// A private copy of the example: these tests edit and save.
    private func scratchProject() throws -> URL {
        let copy = FileManager.default.temporaryDirectory.appendingPathComponent("d2o-bridge-\(UUID().uuidString)")
        try FileManager.default.copyItem(at: try repoRoot.appendingPathComponent("examples/basic-scene"), to: copy)
        addTeardownBlock { try? FileManager.default.removeItem(at: copy) }
        return copy
    }

    private func objects(_ session: EngineSession) throws -> [[String: Any]] {
        let root = try XCTUnwrap(
            JSONSerialization.jsonObject(with: Data(try session.sceneSnapshotJSON().utf8)) as? [String: Any])
        return try XCTUnwrap((root["scene"] as? [String: Any])?["objects"] as? [[String: Any]])
    }

    private func id(named name: String, in session: EngineSession) throws -> String {
        try XCTUnwrap(try objects(session).first { $0["name"] as? String == name }?["id"] as? String)
    }

    func testCatalogListsTheBuiltInComponents() throws {
        let root = try XCTUnwrap(
            JSONSerialization.jsonObject(with: Data(try EngineSession.catalogJSON().utf8)) as? [String: Any])
        let names = (root["components"] as? [[String: Any]])?.compactMap { $0["name"] as? String }
        XCTAssertEqual(
            names,
            [
                "Transform", "MeshRenderer", "Camera", "DirectionalLight", "Collider", "RigidBody",
                "CharacterMotor", "PlayerInput", "FirstPersonCamera", "FirstPersonController", "ThirdPersonCamera",
                "TopDownCamera", "AimController", "Score", "Timer", "FollowTarget", "Interactable", "Spawner",
                "Animator", "GameFlow", "UIText", "Crosshair", "KillZone", "Checkpoint",
            ])
    }

    /// The catalog the engine really sends decodes, with the presets,
    /// sections and computed values of the First Person Controller.
    func testEngineCatalogDecodesWithPresetsAndSections() throws {
        let catalog = try ComponentCatalog.decode(try EngineSession.catalogJSON())
        XCTAssertEqual(catalog.version, ComponentCatalog.supportedVersion)
        let controller = try XCTUnwrap(catalog.component("FirstPersonController"))
        XCTAssertEqual(
            controller.groups.map(\.section),
            [nil, "Movement", "Jump & Gravity", "Camera", "Collision", "Advanced"])
        XCTAssertEqual(controller.groups[0].fields.map(\.label), ["Preset", "Camera"])
        guard case .choice(let options) = controller.fields[0].kind else { return XCTFail("a choice") }
        XCTAssertEqual(options.map(\.value), ["tactical", "modern", "arena", "realistic", "retro", "custom"])
        // Only Modern (and Custom, after a change by hand) can be chosen.
        XCTAssertEqual(options.filter { !$0.comingSoon }.map(\.value), ["modern", "custom"])
        XCTAssertEqual(
            controller.choiceOption(at: ["preset"], value: "retro"),
            ChoiceOption(value: "retro", label: "Retro", comingSoon: true))
        XCTAssertEqual(options[2].menuTitle, "Arena — Coming Soon")
        let presets = try XCTUnwrap(controller.presets)
        XCTAssertEqual(presets.values.map(\.label), ["Tactical", "Modern", "Arena", "Realistic", "Retro"])
        XCTAssertEqual(presets.custom, "custom")
        // Modern by default: a jump of 0.76 m that lasts 0.55 s.
        let values = controller.readouts.map { $0.value(in: controller.default) ?? -1 }
        XCTAssertEqual(values[0], 0.756, accuracy: 0.001)
        XCTAssertEqual(values[1], 0.55, accuracy: 0.001)
        let sprintSpeed = try XCTUnwrap(controller.fields.first { $0.label == "Sprint Speed" })
        XCTAssertEqual(sprintSpeed.enabledBy?.isMet(in: controller.default), true)
        XCTAssertNotNil(controller.fields.first { $0.label == "Jump Velocity" }?.help)
        // Components without sections are one ungrouped list, as before.
        XCTAssertEqual(catalog.component("Score")?.groups.map(\.section), [nil])
        // The color of a Mesh Renderer counts for a primitive, not for a model.
        let renderer = try XCTUnwrap(catalog.component("MeshRenderer"))
        let color = try XCTUnwrap(renderer.fields.first { $0.label == "Color" })
        XCTAssertEqual(color.enabledBy?.isMet(in: renderer.default), true)
        let model = JSONValue.object(["mesh": .object(["model": .string("models/gem.glb")])])
        XCTAssertEqual(color.enabledBy?.isMet(in: model), false)
        XCTAssertNotNil(color.help)
    }

    /// The game interface: a UI Text has a text, a source and a value of the
    /// running game, which Studio offers from the behaviors of the source.
    func testUITextFieldsAndTheValuesItCanFollow() throws {
        let catalog = try ComponentCatalog.decode(try EngineSession.catalogJSON())
        let text = try XCTUnwrap(catalog.component("UIText"))
        XCTAssertEqual(text.category, "Interface")
        XCTAssertEqual(text.fields.first { $0.label == "Text" }?.kind, .text(maxLength: 200, valuesFrom: "source"))
        XCTAssertEqual(text.fields.first { $0.label == "Value" }?.kind, .liveValue(objectField: "source"))
        XCTAssertEqual(text.fields.first { $0.label == "Source" }?.kind, .object(required: false))
        XCTAssertEqual(text.actions.map(\.id), ["show", "hide"])
        XCTAssertNotNil(catalog.component("Crosshair"))
        let flow = try XCTUnwrap(catalog.component("GameFlow"))
        XCTAssertEqual(flow.actions.map(\.id), ["pause", "resume", "setTimeScale", "end", "restart"])
        XCTAssertEqual(flow.actions.first { $0.id == "setTimeScale" }?.parameters.map(\.name), ["scale"])
        XCTAssertEqual(flow.actions.first { $0.id == "restart" }?.parameters.map(\.name), ["delay"])

        let player: [String: JSONValue] = [
            "Transform": .object([:]), "Score": .object([:]), "Timer": .object([:]),
        ]
        let choices = catalog.liveChoices(for: player)
        XCTAssertEqual(choices.first, ComponentCatalog.LiveChoice(value: "Score.value", label: "Score › Value"))
        XCTAssertTrue(choices.contains { $0.value == "Timer.time" })
        XCTAssertFalse(choices.contains { $0.value.hasPrefix("Spawner.") })
    }

    /// The action picker lists the object that holds the link first, then
    /// the objects with behavior actions, then every object, with their groups.
    func testActionTargetsPutTheHolderAndBehaviorsFirst() throws {
        let session = try EngineSession(projectRoot: try scratchProject())
        defer { session.close() }
        let catalog = try ComponentCatalog.decode(try EngineSession.catalogJSON())
        func snapshot() throws -> SceneSnapshot { try SceneSnapshot.decode(try session.sceneSnapshotJSON()) }
        func run(_ label: String, _ commands: [SceneCommand]) throws {
            _ = try session.execute(requestJSON: try SceneTransaction(label, commands).json())
        }
        let objects = try snapshot().scene.objects
        let cube = try XCTUnwrap(objects.first { $0.name == "Cube" })
        let holder = try XCTUnwrap(objects.first { $0.id != cube.id && $0.components["Camera"] == nil })
        try run("Add Score", [.addComponent(cube.id, component: "Score", value: nil)])
        let group = UUID()
        try run("Group", try XCTUnwrap(try snapshot().groupCommands([cube.id], group: group, name: "Level")))

        let targets = catalog.actionTargets(in: try snapshot(), holder: holder.id)
        XCTAssertEqual(targets.thisObject?.object.id, holder.id)
        XCTAssertEqual(targets.behaviors.map(\.object.id), [cube.id], "only what has actions of its own")
        let cubeRow = try XCTUnwrap(targets.all.first { $0.object.id == cube.id })
        XCTAssertEqual(cubeRow.path, ["Level"])
        XCTAssertEqual(cubeRow.depth, 1)
        XCTAssertTrue(targets.all.contains { $0.object.id == group && $0.hasChildren })
        XCTAssertFalse(targets.all.contains { $0.object.id == holder.id }, "listed once, at the top")

        let found = catalog.actionTargets(in: try snapshot(), holder: holder.id, matching: "score")
        XCTAssertNil(found.thisObject)
        XCTAssertEqual(found.all.map(\.object.id), [cube.id], "found by its behavior")
        XCTAssertTrue(catalog.actionTargets(in: try snapshot(), holder: holder.id, matching: "zzz").isEmpty)
    }

    /// The top view, snapping and the game interface are switches of the
    /// editing session: off and on, as the toolbar and the View menu send them.
    func testTopViewSnapAndInterfaceAreSwitches() throws {
        let session = try EngineSession(projectRoot: try scratchProject())
        defer { session.close() }
        var state = try session.editorState()
        XCTAssertFalse(state.topView)
        XCTAssertTrue(state.snap, "on for a new session")
        XCTAssertTrue(state.showInterface, "on for a new session")
        try session.setTopView(true)
        try session.setSnap(false)
        try session.setShowInterface(false)
        state = try session.editorState()
        XCTAssertTrue(state.topView)
        XCTAssertFalse(state.snap)
        XCTAssertFalse(state.showInterface)
        try session.setTopView(false)
        XCTAssertFalse(try session.editorState().topView)
    }

    /// Group: the objects go under a new empty object in one step, keep
    /// their place in the world, and one Undo takes the group away.
    func testGroupingKeepsObjectsInPlaceAndIsOneUndoStep() throws {
        let session = try EngineSession(projectRoot: try scratchProject())
        defer { session.close() }
        func snapshot() throws -> SceneSnapshot { try SceneSnapshot.decode(try session.sceneSnapshotJSON()) }
        let before = try snapshot()
        let roots = before.scene.objects.filter { $0.parent == nil }
        XCTAssertGreaterThanOrEqual(roots.count, 2)
        let chosen = Array(roots.prefix(2))
        let group = UUID()
        let commands = try XCTUnwrap(before.groupCommands(chosen.map(\.id), group: group, name: "Group"))
        _ = try session.execute(requestJSON: try SceneTransaction("Group", commands).json())
        let after = try snapshot()
        XCTAssertEqual(after.object(group)?.name, "Group")
        XCTAssertEqual(after.scene.objects.filter { $0.parent == nil }.first?.id, group, "in the place of the first")
        for object in chosen {
            let moved = try XCTUnwrap(after.object(object.id))
            XCTAssertEqual(moved.parent, group)
            XCTAssertEqual(moved.transform.position, object.transform.position, "\(object.name) did not move")
        }
        XCTAssertTrue(try session.undo())
        XCTAssertEqual(try snapshot().scene.objects, before.scene.objects)
    }

    /// An object saved as a prefab lands in assets/prefabs, is listed as a
    /// prefab, and each copy added to the scene is new and one undo step.
    func testAnObjectBecomesAPrefabThatCanBePlacedAgain() throws {
        let project = try scratchProject()
        let session = try EngineSession(projectRoot: project)
        defer { session.close() }
        func snapshot() throws -> SceneSnapshot { try SceneSnapshot.decode(try session.sceneSnapshotJSON()) }
        let source = try XCTUnwrap(try snapshot().scene.objects.first { $0.parent == nil })
        let before = try snapshot().scene.objects.count
        let target = try session.prefabTarget(source.id)
        XCTAssertEqual(target.path, "prefabs/\(source.name).prefab.json")
        XCTAssertFalse(target.exists)
        let saved = try session.savePrefab(source.id)
        XCTAssertEqual(saved.path, target.path)
        XCTAssertTrue(try session.prefabTarget(source.id).exists)
        let listed = AssetLibrary.list(projectRoot: project).first { $0.path == saved.path }
        XCTAssertEqual(listed?.kind, .prefab)
        XCTAssertEqual(listed?.name, source.name)

        let answer = try TransactionResult.decode(try session.addPrefab(path: saved.path))
        let copy = try XCTUnwrap(answer.created.first)
        XCTAssertNotEqual(copy, source.id)
        XCTAssertEqual(try snapshot().object(copy)?.name, source.name)
        let added = try session.prefabCount(saved.path, project)
        XCTAssertEqual(try snapshot().scene.objects.count, before + added)
        XCTAssertTrue(try session.undo())
        XCTAssertEqual(try snapshot().scene.objects.count, before)
        // A path outside the project is refused.
        XCTAssertThrowsError(try session.addPrefab(path: "../outside.prefab.json"))
    }

    /// Two links of one event change places in one step, and one Undo puts
    /// them back: the order they run in is the order shown.
    func testLinksOfAnEventCanBeReordered() throws {
        let session = try EngineSession(projectRoot: try scratchProject())
        defer { session.close() }
        let catalog = try ComponentCatalog.decode(try EngineSession.catalogJSON())
        let container = try XCTUnwrap(catalog.bindingsComponent)
        func snapshot() throws -> SceneSnapshot { try SceneSnapshot.decode(try session.sceneSnapshotJSON()) }
        func run(_ label: String, _ commands: [SceneCommand]) throws {
            _ = try session.execute(requestJSON: try SceneTransaction(label, commands).json())
        }
        let cube = try XCTUnwrap(try snapshot().scene.objects.first { $0.name == "Cube" })
        try run("Add", [.addComponent(cube.id, component: "Timer", value: nil), .addComponent(cube.id, component: "Score", value: nil)])
        let timer = try XCTUnwrap(catalog.component("Timer"))
        let score = try XCTUnwrap(catalog.component("Score"))
        let add = EventLink.new(from: "Timer", event: "finished", to: cube.id, component: score, action: score.actions[0])
        let reset = EventLink.new(from: "Timer", event: "finished", to: cube.id, component: score, action: score.actions[1])
        try run("Link", [.addBinding(cube.id, add), .addBinding(cube.id, reset)])
        let links = try XCTUnwrap(try snapshot().object(cube.id)).bindings(in: container)
        XCTAssertEqual(links.map(\.binding.action), ["add", "reset"])
        XCTAssertEqual(timer.name, "Timer")

        try run("Move Link Up", IndexedLink.swap(links[1], links[0], of: cube.id, in: container))
        XCTAssertEqual(try XCTUnwrap(try snapshot().object(cube.id)).bindings(in: container).map(\.binding.action), ["reset", "add"])
        XCTAssertEqual(try snapshot().bindingProblems, [])
        _ = try session.undo()
        XCTAssertEqual(try XCTUnwrap(try snapshot().object(cube.id)).bindings(in: container).map(\.binding.action), ["add", "reset"])
    }

    /// A link made the way the inspector makes it goes through the engine,
    /// comes back in the scene, says what is wrong with it, and is undone.
    func testLinksGoThroughTheEngineAndReportTheirProblems() throws {
        let session = try EngineSession(projectRoot: try scratchProject())
        defer { session.close() }
        let catalog = try ComponentCatalog.decode(try EngineSession.catalogJSON())
        let container = try XCTUnwrap(catalog.bindingsComponent)
        func snapshot() throws -> SceneSnapshot { try SceneSnapshot.decode(try session.sceneSnapshotJSON()) }
        func run(_ label: String, _ commands: [SceneCommand]) throws {
            _ = try session.execute(requestJSON: try SceneTransaction(label, commands).json())
        }
        let cube = try XCTUnwrap(try snapshot().scene.objects.first { $0.name == "Cube" })
        let ground = try XCTUnwrap(try snapshot().scene.objects.first { $0.id != cube.id && $0.components["Camera"] == nil })
        try run("Add", [.addComponent(cube.id, component: "Timer", value: nil), .addComponent(ground.id, component: "Score", value: nil)])

        // What the Add menu offers for the ground: the two actions of its Score.
        let target = try XCTUnwrap(try snapshot().object(ground.id))
        let offered = catalog.actions(of: target)
        XCTAssertEqual(
            offered.map { "\($0.component.name).\($0.action.id)" },
            ["Score.add", "Score.reset", "Transform.activate", "Transform.deactivate"])
        let timer = try XCTUnwrap(catalog.component("Timer"))
        let link = EventLink.new(from: timer.name, event: "finished", to: ground.id, component: offered[0].component, action: offered[0].action)
        try run("Link On Finished", [.addBinding(cube.id, link)])

        var links = try XCTUnwrap(try snapshot().object(cube.id)).bindings(in: container)
        XCTAssertEqual(links.map(\.binding), [link])
        XCTAssertEqual(links[0].binding.parameters, ["amount": .number(1)])
        XCTAssertEqual(try snapshot().bindingProblems, [])
        XCTAssertEqual(catalog.describe(link, in: try snapshot()), "\(ground.name) ▸ Score ▸ Add")

        // The amount is edited like any property.
        try run("Change Amount", [.setProperty(cube.id, component: container, path: ["links", "0", "parameters", "amount"], value: .number(5))])
        links = try XCTUnwrap(try snapshot().object(cube.id)).bindings(in: container)
        XCTAssertEqual(links[0].binding.parameters["amount"], .number(5))

        // Another action of the same target, in place: the amount is dropped
        // with the parameter, and one Undo brings the old link back whole.
        let reset = links[0].binding.retargeted(to: ground.id, component: offered[1].component, action: offered[1].action)
        try run("Change Link", [.setProperty(cube.id, component: container, path: ["links", "0"], value: reset.json)])
        links = try XCTUnwrap(try snapshot().object(cube.id)).bindings(in: container)
        XCTAssertEqual(links.map(\.binding), [reset])
        XCTAssertEqual(links[0].binding.action, "reset")
        XCTAssertEqual(links[0].binding.parameters, [:])
        XCTAssertEqual(try snapshot().bindingProblems, [])
        // The same action again keeps the amount typed.
        XCTAssertEqual(
            EventLink(component: "Timer", event: "finished", target: ground.id, targetComponent: "Score", action: "add", parameters: ["amount": .number(5)])
                .retargeted(to: cube.id, component: offered[0].component, action: offered[0].action).parameters,
            ["amount": .number(5)])
        XCTAssertTrue(try session.undo())
        links = try XCTUnwrap(try snapshot().object(cube.id)).bindings(in: container)
        XCTAssertEqual(links[0].binding.parameters["amount"], .number(5))

        // Deleting the target is allowed; the link stays and says why it will not run.
        try run("Delete", [.deleteObjects([ground.id])])
        var now = try snapshot()
        XCTAssertEqual(now.object(cube.id)?.bindings(in: container).count, 1)
        XCTAssertEqual(now.bindingProblem(of: cube.id, at: 0), "The object that acts was deleted. Choose another one.")
        XCTAssertEqual(catalog.describe(links[0].binding, in: now), "Missing object ▸ Score ▸ Add")
        XCTAssertTrue(try session.undo())
        XCTAssertEqual(try snapshot().bindingProblems, [])

        try run("Remove Link", [.removeBinding(cube.id, index: 0)])
        now = try snapshot()
        XCTAssertNil(now.object(cube.id)?.components[container], "no links, no container")
        XCTAssertTrue(try session.undo())
        XCTAssertEqual(try snapshot().object(cube.id)?.bindings(in: container).count, 1)
    }

    /// Choosing a preset is one step of history, and changing a value by
    /// hand turns it into Custom: both through the same door Studio uses.
    func testPresetIsOneUndoStepAndAManualChangeIsCustom() throws {
        let session = try EngineSession(projectRoot: try scratchProject())
        defer { session.close() }
        let cube = try id(named: "Cube", in: session)
        func controller() throws -> [String: Any] {
            let object = try XCTUnwrap(try objects(session).first { $0["name"] as? String == "Cube" })
            return try XCTUnwrap((object["components"] as? [String: Any])?["FirstPersonController"] as? [String: Any])
        }
        func set(_ path: String, _ value: String, label: String) throws {
            _ = try session.execute(
                requestJSON:
                    #"{"label":"\#(label)","commands":[{"type":"setProperty","id":"\#(cube)","component":"FirstPersonController","path":\#(path),"value":\#(value)}]}"#
            )
        }
        // The cube has a collider or a body of its own: the controller brings its capsule.
        for other in ["RigidBody", "Collider"] {
            _ = try? session.execute(
                requestJSON: #"{"label":"Remove","commands":[{"type":"removeComponent","id":"\#(cube)","component":"\#(other)"}]}"#)
        }
        _ = try session.execute(
            requestJSON:
                #"{"label":"Add","commands":[{"type":"addComponent","id":"\#(cube)","component":"FirstPersonController"}]}"#)
        XCTAssertEqual(try controller()["preset"] as? String, "modern")

        // A preset announced as coming soon is refused, with the reason.
        XCTAssertThrowsError(try set(#"["preset"]"#, #""arena""#, label: "Change Preset")) { error in
            XCTAssertTrue("\(error)".contains("coming soon"), "\(error)")
        }
        XCTAssertEqual(try controller()["preset"] as? String, "modern")

        try set(#"["movement","walkSpeed"]"#, "9", label: "Change Walk Speed")
        XCTAssertEqual(try controller()["preset"] as? String, "custom")
        XCTAssertEqual(try controller()["basedOn"] as? String, "modern")

        // Back to Modern: every value of the preset in one step.
        try set(#"["preset"]"#, #""modern""#, label: "Change Preset")
        var movement = try XCTUnwrap(try controller()["movement"] as? [String: Any])
        XCTAssertEqual(movement["walkSpeed"] as? Double, 5)
        XCTAssertEqual(try controller()["preset"] as? String, "modern")

        // One undo brings the hand-made value back, one more the whole Modern preset.
        XCTAssertTrue(try session.undo())
        XCTAssertEqual(try controller()["preset"] as? String, "custom")
        movement = try XCTUnwrap(try controller()["movement"] as? [String: Any])
        XCTAssertEqual(movement["walkSpeed"] as? Double, 9)
        XCTAssertTrue(try session.undo())
        movement = try XCTUnwrap(try controller()["movement"] as? [String: Any])
        XCTAssertEqual(movement["walkSpeed"] as? Double, 5)
        XCTAssertEqual(try controller()["preset"] as? String, "modern")
    }

    /// The accent of macOS reaches the engine; a color out of range is refused.
    func testAccentColorIsPassedToTheEngine() throws {
        let session = try EngineSession(projectRoot: try scratchProject())
        defer { session.close() }
        XCTAssertNoThrow(try session.setAccentColor(red: 0, green: 0.478, blue: 1))
        XCTAssertThrowsError(try session.setAccentColor(red: 1.5, green: 0, blue: 0))
        XCTAssertThrowsError(try session.setAccentColor(red: .nan, green: 0, blue: 0))
    }

    func testEditUndoRedoAndModifiedFlag() throws {
        let session = try EngineSession(projectRoot: try scratchProject())
        defer { session.close() }
        let cube = try id(named: "Cube", in: session)
        XCTAssertFalse(try session.editorState().modified)
        XCTAssertFalse(try session.undo())

        let answer = try session.execute(
            requestJSON: #"{"label":"Rename","commands":[{"type":"rename","id":"\#(cube)","name":"Crate"}]}"#)
        XCTAssertTrue(answer.contains("\"revision\":1"), answer)
        var state = try session.editorState()
        XCTAssertTrue(state.modified && state.canUndo && !state.canRedo)
        XCTAssertEqual(try id(named: "Crate", in: session), cube)
        XCTAssertTrue(try session.sceneSnapshotJSON().contains("\"undoLabel\":\"Rename\""))

        XCTAssertTrue(try session.undo())
        state = try session.editorState()
        XCTAssertTrue(!state.modified && state.canRedo)
        XCTAssertEqual(state.sceneRevision, 2)
        XCTAssertEqual(try id(named: "Cube", in: session), cube)
        XCTAssertTrue(try session.redo())
        XCTAssertEqual(try id(named: "Crate", in: session), cube)
    }

    func testAFailedTransactionChangesNothing() throws {
        let session = try EngineSession(projectRoot: try scratchProject())
        defer { session.close() }
        let cube = try id(named: "Cube", in: session)
        let before = try session.sceneSnapshotJSON()
        let request = """
            {"label":"Bad","commands":[{"type":"rename","id":"\(cube)","name":"Crate"},
             {"type":"reparent","id":"\(cube)","parent":"\(cube)"}]}
            """
        XCTAssertThrowsError(try session.execute(requestJSON: request)) { error in
            XCTAssertTrue(String(describing: error).contains("inside itself"), "\(error)")
            XCTAssertFalse((error as? EngineError)?.isFatal ?? true)
        }
        XCTAssertEqual(try session.sceneSnapshotJSON(), before)
        XCTAssertThrowsError(try session.execute(requestJSON: "{ nonsense"))
    }

    func testSaveAndReopenGiveBackTheSameScene() throws {
        let project = try scratchProject()
        let scenePath = project.appendingPathComponent("scenes/Main.scene.json")
        let untouched = try String(contentsOf: scenePath, encoding: .utf8)
        let session = try EngineSession(projectRoot: project)
        let cube = try id(named: "Cube", in: session)
        let pedestal = try id(named: "Pedestal", in: session)
        let request = """
            {"label":"Edit","commands":[
             {"type":"setProperty","id":"\(cube)","component":"Transform","path":["position","0"],"value":0.1},
             {"type":"createObject","name":"Lamp","parent":"\(pedestal)","components":{"Mystery":{"level":7}}},
             {"type":"addComponent","id":"\(pedestal)","component":"RigidBody"}]}
            """
        let answer = try session.execute(requestJSON: request)
        XCTAssertTrue(answer.contains("\"created\":[\""), answer)
        XCTAssertEqual(try session.selection().count, 1, "the new object is selected")
        XCTAssertEqual(try String(contentsOf: scenePath, encoding: .utf8), untouched, "nothing is written before Save")

        try session.save()
        XCTAssertFalse(try session.editorState().modified)
        let edited = try objects(session)
        session.close()

        let saved = try String(contentsOf: scenePath, encoding: .utf8)
        XCTAssertTrue(saved.contains("0.1,"), "the number is written as typed")
        XCTAssertFalse(saved.contains("0.10000000"), "no float noise in the file")
        XCTAssertTrue(saved.contains("\"Mystery\""))

        let reopened = try EngineSession(projectRoot: project)
        defer { reopened.close() }
        XCTAssertEqual(
            try JSONSerialization.data(withJSONObject: try objects(reopened), options: [.sortedKeys]),
            try JSONSerialization.data(withJSONObject: edited, options: [.sortedKeys]))
        XCTAssertEqual(try reopened.stats().objects, edited.count)
    }

    /// ADR 0007: Save writes the model by identity, the closure follows the
    /// identity after the file moves, and names what is missing.
    func testSaveGivesTheModelAnIdentityAndTheClosureFollowsIt() throws {
        let project = try scratchProject()
        let files = FileManager.default
        let session = try EngineSession(projectRoot: project)
        try session.save()
        session.close()

        let sidecar = project.appendingPathComponent("assets/models/gem.glb.meta.json")
        let meta = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(contentsOf: sidecar)) as? [String: Any])
        let id = try XCTUnwrap(meta["id"] as? String)
        XCTAssertEqual(meta["kind"] as? String, "model")
        let saved = try String(contentsOf: project.appendingPathComponent("scenes/Main.scene.json"), encoding: .utf8)
        XCTAssertTrue(saved.contains("\"schemaVersion\": 2"), saved)
        XCTAssertTrue(saved.contains("\"asset\": \"\(id)\""), saved)

        func closure() throws -> ProjectClosure {
            try JSONDecoder().decode(ProjectClosure.self, from: Data(try EngineSession.projectClosureJSON(at: project).utf8))
        }
        XCTAssertEqual(try closure(), ProjectClosure(files: [
            "assets/models/gem.glb", "assets/models/gem.glb.meta.json", "project.json", "scenes/Main.scene.json",
        ]))

        try files.createDirectory(at: project.appendingPathComponent("assets/props"), withIntermediateDirectories: true)
        try files.moveItem(at: project.appendingPathComponent("assets/models/gem.glb"), to: project.appendingPathComponent("assets/props/ruby.glb"))
        try files.moveItem(at: sidecar, to: project.appendingPathComponent("assets/props/ruby.glb.meta.json"))
        XCTAssertEqual(try closure().files, [
            "assets/props/ruby.glb", "assets/props/ruby.glb.meta.json", "project.json", "scenes/Main.scene.json",
        ])

        try files.removeItem(at: project.appendingPathComponent("assets/props/ruby.glb"))
        let problems = try closure().problems
        XCTAssertEqual(problems.count, 1)
        XCTAssertTrue(problems[0].contains("models/gem.glb is missing"), problems[0])
    }

    /// A rename through the engine moves the identity with the file; the
    /// open scene follows it and is saved with the new path.
    func testARenamedModelKeepsItsUsersThroughSaveAndReopen() throws {
        let project = try scratchProject()
        let session = try EngineSession(projectRoot: project)
        XCTAssertFalse(try session.editorState().modified)
        try session.renameAsset(from: "models/gem.glb", to: "props/ruby.glb")
        let files = FileManager.default
        XCTAssertTrue(files.fileExists(atPath: project.appendingPathComponent("assets/props/ruby.glb").path))
        XCTAssertTrue(files.fileExists(atPath: project.appendingPathComponent("assets/props/ruby.glb.meta.json").path))
        XCTAssertFalse(files.fileExists(atPath: project.appendingPathComponent("assets/models/gem.glb").path))
        XCTAssertTrue(try session.editorState().modified, "the scene names the model anew and is to be saved")
        let gem = try XCTUnwrap(try objects(session).first { $0["name"] as? String == "Gem" })
        let model = ((gem["components"] as? [String: Any])?["MeshRenderer"] as? [String: Any])?["mesh"] as? [String: Any]
        XCTAssertEqual((model?["model"] as? [String: Any])?["path"] as? String, "props/ruby.glb")
        // A rename never replaces another file.
        XCTAssertThrowsError(try session.renameAsset(from: "props/ruby.glb", to: "props/ruby.glb"))
        try session.save()
        session.close()

        let reopened = try EngineSession(projectRoot: project)
        defer { reopened.close() }
        XCTAssertFalse(try reopened.editorState().modified)
        let closure = try JSONDecoder().decode(
            ProjectClosure.self, from: Data(try EngineSession.projectClosureJSON(at: project).utf8))
        XCTAssertEqual(closure.problems, [])
        XCTAssertTrue(closure.files.contains("assets/props/ruby.glb"))
    }

    func testARenameLeavesTheFilesRightEvenWithoutASave() throws {
        // A project saved before identities existed: version 1, a path, no sidecar.
        let project = try scratchProject()
        let sceneFile = project.appendingPathComponent("scenes/Main.scene.json")
        var scene = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(contentsOf: sceneFile)) as? [String: Any])
        scene["schemaVersion"] = 1
        var list = try XCTUnwrap(scene["objects"] as? [[String: Any]])
        for index in list.indices where list[index]["name"] as? String == "Gem" {
            var components = try XCTUnwrap(list[index]["components"] as? [String: Any])
            components["MeshRenderer"] = ["mesh": ["model": "models/gem.glb"]]
            list[index]["components"] = components
        }
        scene["objects"] = list
        try JSONSerialization.data(withJSONObject: scene, options: [.prettyPrinted]).write(to: sceneFile)
        try FileManager.default.removeItem(at: project.appendingPathComponent("assets/models/gem.glb.meta.json"))

        let session = try EngineSession(projectRoot: project)
        try session.renameAsset(from: "models/gem.glb", to: "props/ruby.glb")
        session.close()  // Don't Save

        let closure = try JSONDecoder().decode(
            ProjectClosure.self, from: Data(try EngineSession.projectClosureJSON(at: project).utf8))
        XCTAssertEqual(closure.problems, [])
        XCTAssertTrue(closure.files.contains("assets/props/ruby.glb.meta.json"))
        let reopened = try EngineSession(projectRoot: project)
        defer { reopened.close() }
        let gem = try XCTUnwrap(try objects(reopened).first { $0["name"] as? String == "Gem" })
        let model = ((gem["components"] as? [String: Any])?["MeshRenderer"] as? [String: Any])?["mesh"] as? [String: Any]
        XCTAssertEqual((model?["model"] as? [String: Any])?["path"] as? String, "props/ruby.glb")
    }

    func testAssetProblemsAreReportedAndNothingIsRepaired() throws {
        let project = try scratchProject()
        let session = try EngineSession(projectRoot: project)
        defer { session.close() }
        XCTAssertEqual(try session.assetProblems(), [])
        // A copy made in the Finder keeps its original's sidecar; a sidecar
        // stays behind when its file is moved away.
        let files = FileManager.default
        let models = project.appendingPathComponent("assets/models")
        try files.copyItem(at: models.appendingPathComponent("gem.glb"), to: models.appendingPathComponent("copy.glb"))
        try files.copyItem(
            at: models.appendingPathComponent("gem.glb.meta.json"), to: models.appendingPathComponent("copy.glb.meta.json"))
        try #"{"schemaVersion": 1, "id": "5b0c6a51-3f1e-4d2a-9c47-1e8d2f6a7b90", "kind": "model"}"#
            .write(to: models.appendingPathComponent("gone.glb.meta.json"), atomically: true, encoding: .utf8)
        let problems = try session.assetProblems()
        XCTAssertEqual(problems.count, 2, "\(problems)")
        XCTAssertTrue(problems.contains { $0.contains("models/copy.glb") && $0.contains("share one identity") }, "\(problems)")
        XCTAssertTrue(problems.contains { $0.contains("models/gone.glb.meta.json") }, "\(problems)")
        XCTAssertTrue(files.fileExists(atPath: models.appendingPathComponent("gone.glb.meta.json").path))
    }

    func testSelectionAndToolsRoundTrip() throws {
        let session = try EngineSession(projectRoot: try scratchProject())
        defer { session.close() }
        let cube = try XCTUnwrap(UUID(uuidString: try id(named: "Cube", in: session)))
        let before = try session.editorState()
        XCTAssertEqual(before.tool, .select)
        XCTAssertTrue(before.grid)

        try session.setSelection([UUID(), cube])
        XCTAssertEqual(try session.selection(), [cube], "unknown ids are ignored")
        XCTAssertEqual(try session.editorState().selectionRevision, before.selectionRevision + 1)

        try session.setTool(.rotate)
        try session.setSpace(.local)
        try session.setGrid(visible: false)
        let after = try session.editorState()
        XCTAssertEqual(after.tool, .rotate)
        XCTAssertEqual(after.space, .local)
        XCTAssertFalse(after.grid)

        // Deleting the selected object empties the selection.
        _ = try session.execute(
            requestJSON: #"{"label":"Delete","commands":[{"type":"deleteObjects","ids":["\#(cube.uuidString)"]}]}"#)
        XCTAssertEqual(try session.selection(), [])
        try session.focusSelection()
        try session.cancelInteraction()
    }

    func testObjectCountStaysExactAcrossManyEdits() throws {
        let session = try EngineSession(projectRoot: try scratchProject())
        defer { session.close() }
        let cube = try id(named: "Cube", in: session)
        let count = try session.stats().objects
        for index in 0..<50 {
            _ = try session.execute(
                requestJSON: #"{"label":"Move","commands":[{"type":"setProperty","id":"\#(cube)","component":"Transform","path":["position","1"],"value":\#(index)}]}"#)
            try session.tick()
        }
        XCTAssertEqual(try session.stats().objects, count)
        for _ in 0..<50 { XCTAssertTrue(try session.undo()) }
        XCTAssertEqual(try session.stats().objects, count)
        XCTAssertFalse(try session.editorState().modified)
    }

    func testTheEngineOpensAProjectThatRecordsItsTemplate() throws {
        // Studio writes a "template" entry in project.json; the engine must not choke on it.
        let copy = FileManager.default.temporaryDirectory.appendingPathComponent("d2o-origin-\(UUID().uuidString)")
        try FileManager.default.copyItem(at: try repoRoot.appendingPathComponent("templates/empty-3d/project"), to: copy)
        addTeardownBlock { try? FileManager.default.removeItem(at: copy) }
        try #"{"schemaVersion":1,"name":"From Template","mainScene":"scenes/Main.scene.json","template":{"id":"empty-3d","version":"1.0.0"}}"#
            .write(to: copy.appendingPathComponent("project.json"), atomically: true, encoding: .utf8)
        let session = try EngineSession(projectRoot: copy)
        defer { session.close() }
        // Empty 3D: a camera and a light, nothing else.
        XCTAssertEqual(try session.stats().objects, 2)
        XCTAssertTrue(try session.sceneSnapshotJSON().contains("\"name\":\"From Template\""))
    }

    // MARK: Play

    func testPlayRunsInItsOwnWorldAndStopLeavesTheSceneUntouched() throws {
        let session = try EngineSession(projectRoot: try scratchProject())
        defer { session.close() }
        let cube = try id(named: "Cube", in: session)
        // An unsaved edit: Play must use the scene as it is now.
        _ = try session.execute(
            requestJSON: #"{"label":"Add Score","commands":[{"type":"addComponent","id":"\#(cube)","component":"Score"},{"type":"setProperty","id":"\#(cube)","component":"Score","path":["initial"],"value":40}]}"#)
        let before = try session.sceneSnapshotJSON()
        XCTAssertEqual(try session.playValuesJSON(), "{}")

        try session.play()
        XCTAssertEqual(try session.editorState().play, .playing)
        XCTAssertThrowsError(try session.play(), "already running")
        for _ in 0..<30 { try session.tick() }
        let values = try XCTUnwrap(
            JSONSerialization.jsonObject(with: Data(try session.playValuesJSON().utf8)) as? [String: [String: [String: Any]]])
        XCTAssertEqual(values[cube.lowercased()]?["Score"]?["value"] as? Double, 40)
        XCTAssertEqual(values.filter { $0.value["Score"] != nil }.count, 1, "only the object with a Score reports it")
        XCTAssertEqual(values.count, 8, "every object reports its position")

        // The scene cannot be edited while the game runs.
        XCTAssertThrowsError(
            try session.execute(requestJSON: #"{"label":"Rename","commands":[{"type":"rename","id":"\#(cube)","name":"X"}]}"#)
        ) { XCTAssertTrue(String(describing: $0).contains("Stop the game"), "\($0)") }
        XCTAssertFalse(try session.undo())

        try session.setPaused(true)
        XCTAssertEqual(try session.editorState().play, .paused)
        try session.setPaused(false)
        try session.stop()
        XCTAssertEqual(try session.editorState().play, .stopped)
        XCTAssertEqual(try session.sceneSnapshotJSON(), before, "Stop leaves the edited scene exactly as it was")
        XCTAssertThrowsError(try session.setPaused(true))
        try session.stop()  // stopping twice is harmless
        XCTAssertTrue(try session.undo(), "editing works again")
    }

    /// ADR 0009: a scene with a logic sheet opens in the editor, plays, and
    /// keeps its sheet through a save, though Studio cannot edit it yet.
    func testASceneWithRulesOpensPlaysAndKeepsThemThroughASave() throws {
        let project = try scratchProject()
        let scenePath = project.appendingPathComponent("scenes/Main.scene.json")
        var scene = try XCTUnwrap(
            JSONSerialization.jsonObject(with: Data(contentsOf: scenePath)) as? [String: Any])
        var objects = try XCTUnwrap(scene["objects"] as? [[String: Any]])
        let index = try XCTUnwrap(objects.firstIndex { $0["name"] as? String == "Cube" })
        var components = try XCTUnwrap(objects[index]["components"] as? [String: Any])
        let sheet: [String: Any] = [
            "schemaVersion": 1,
            "variables": [["id": "0a000000-0000-4000-8000-000000000001", "name": "Count", "type": "int", "default": 0]],
            "rules": [[
                "id": "0b000000-0000-4000-8000-000000000001", "name": "Count",
                "when": ["op": "event.received", "event": "0c000000-0000-4000-8000-000000000001"],
                "do": [["op": "variable.add", "variable": "0a000000-0000-4000-8000-000000000001", "value": ["value": 1]]],
            ]],
            "events": [["id": "0c000000-0000-4000-8000-000000000001", "name": "Ping"]],
        ]
        components["Logic"] = sheet
        objects[index]["components"] = components
        scene["objects"] = objects
        try JSONSerialization.data(withJSONObject: scene).write(to: scenePath)

        let session = try EngineSession(projectRoot: project)
        let cube = try id(named: "Cube", in: session)
        try session.play()
        for _ in 0..<10 { try session.tick() }
        try session.stop()
        _ = try session.execute(
            requestJSON: #"{"label":"Rename","commands":[{"type":"rename","id":"\#(cube)","name":"Box"}]}"#)
        try session.save()
        session.close()

        let saved = try XCTUnwrap(
            JSONSerialization.jsonObject(with: Data(contentsOf: scenePath)) as? [String: Any])
        let box = try XCTUnwrap((saved["objects"] as? [[String: Any]])?.first { $0["name"] as? String == "Box" })
        let kept = try XCTUnwrap((box["components"] as? [String: Any])?["Logic"])
        XCTAssertEqual(
            try JSONSerialization.data(withJSONObject: kept, options: [.sortedKeys]),
            try JSONSerialization.data(withJSONObject: sheet, options: [.sortedKeys]))
    }

    /// What the behaviors announce reaches the console with the words of the
    /// catalog, stays readable after Stop, and is emptied by the next Play.
    func testTheConsoleTellsWhatHappensInTheGame() throws {
        let session = try EngineSession(projectRoot: try scratchProject())
        defer { session.close() }
        let cube = try id(named: "Cube", in: session)
        _ = try session.execute(
            requestJSON: #"{"label":"Add Timer","commands":[{"type":"addComponent","id":"\#(cube)","component":"Timer","value":{"duration":0.1,"autoStart":true}}]}"#)
        try session.play()
        for _ in 0..<30 { try session.tick() }
        let entries = try session.consoleEntries(after: 0)
        let finished = try XCTUnwrap(entries.first { $0.text == "Cube › Timer › On Finished" }, "\(entries)")
        XCTAssertEqual(finished.level, .event)
        XCTAssertGreaterThan(finished.time, 0)
        XCTAssertTrue(try session.consoleEntries(after: finished.number).allSatisfy { $0.number > finished.number })
        try session.stop()
        XCTAssertEqual(try session.consoleEntries(after: 0), entries, "kept after Stop")
        try session.play()
        XCTAssertTrue(try session.consoleEntries(after: 0).isEmpty, "a new game, a new console")
        try session.stop()
    }

    /// Drop to Ground puts objects on the ground of the scene, by the lowest
    /// point of their collider, in one undo step.
    func testDropToGroundPutsObjectsOnWhatIsUnderThem() throws {
        let session = try EngineSession(projectRoot: try scratchProject())
        defer { session.close() }
        // The boxes of what is drawn are computed by the engine's frames.
        for _ in 0..<3 { try session.tick() }
        func position(_ name: String) throws -> [Double] {
            let snapshot = try SceneSnapshot.decode(try session.sceneSnapshotJSON())
            return try XCTUnwrap(snapshot.scene.objects.first { $0.name == name }).transform.position
        }
        let cube = try XCTUnwrap(UUID(uuidString: try id(named: "Cube", in: session)))
        let ball = try XCTUnwrap(UUID(uuidString: try id(named: "Ball", in: session)))
        try session.setSelection([cube, ball])
        XCTAssertTrue(try session.dropToGround())
        // The ground's top is at 0: the cube (1 m) rests at 0.5, the ball
        // (radius 0.5 at scale 0.8) at 0.4.
        XCTAssertEqual(try position("Cube")[1], 0.5, accuracy: 0.001)
        XCTAssertEqual(try position("Ball")[1], 0.4, accuracy: 0.001)
        XCTAssertEqual(try position("Ball")[0], 1.6, accuracy: 0.001, "only the height changes")
        XCTAssertFalse(try session.dropToGround(), "already on the ground")
        XCTAssertTrue(try session.undo())
        XCTAssertEqual(try position("Cube")[1], 4, accuracy: 0.001, "one undo step")
    }

    func testPlayIsRefusedWithoutAnActiveCamera() throws {
        let session = try EngineSession(projectRoot: try scratchProject())
        defer { session.close() }
        let camera = try id(named: "Camera", in: session)
        _ = try session.execute(
            requestJSON: #"{"label":"Off","commands":[{"type":"setActive","id":"\#(camera)","active":false}]}"#)
        XCTAssertThrowsError(try session.play()) { error in
            XCTAssertTrue(String(describing: error).contains("no active camera"), "\(error)")
        }
        XCTAssertEqual(try session.editorState().play, .stopped)
    }

    func testADisabledBehaviorIsAbsentFromTheGame() throws {
        let session = try EngineSession(projectRoot: try scratchProject())
        defer { session.close() }
        let cube = try id(named: "Cube", in: session)
        _ = try session.execute(
            requestJSON: #"{"label":"Score off","commands":[{"type":"addComponent","id":"\#(cube)","component":"Score"},{"type":"setProperty","id":"\#(cube)","component":"Score","path":["enabled"],"value":false}]}"#)
        try session.play()
        try session.tick()
        XCTAssertFalse(try session.playValuesJSON().contains("Score"))
        try session.stop()
    }

    func testTwentyPlayStopCyclesWithoutAViewport() throws {
        let session = try EngineSession(projectRoot: try scratchProject())
        defer { session.close() }
        let before = try session.sceneSnapshotJSON()
        for _ in 0..<20 {
            try session.play()
            for _ in 0..<5 { try session.tick() }
            try session.stop()
            try session.tick()
        }
        XCTAssertEqual(try session.sceneSnapshotJSON(), before)
        XCTAssertEqual(try session.stats().objects, 8)
    }
}

extension EngineSession {
    /// How many objects the prefab file holds.
    fileprivate func prefabCount(_ path: String, _ project: URL) throws -> Int {
        let data = try Data(contentsOf: project.appendingPathComponent("assets").appendingPathComponent(path))
        let root = try XCTUnwrap(try JSONSerialization.jsonObject(with: data) as? [String: Any])
        return try XCTUnwrap(root["objects"] as? [Any]).count
    }
}
