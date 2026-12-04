import AppKit
import EngineBridge
import StudioKit
import UniformTypeIdentifiers

/// Owns the windows, the open project and the command registry. Every user
/// action of Studio goes through a command registered here.
@MainActor
final class StudioController {
    let model = StudioModel()
    let commands = CommandRegistry()
    let welcomeModel: WelcomeModel
    private(set) var workspace: WorkspaceWindowController?
    private(set) lazy var dispatcher = CommandDispatcher(commands: commands)

    private let defaults: UserDefaults
    private let recentsStore: RecentProjectsStore
    private let layoutStore: WorkspaceLayoutStore
    let preferences: PreferencesStore
    let templates: TemplateLibrary

    private lazy var welcome = WelcomeWindowController(controller: self)
    private lazy var settings = SettingsWindowController(controller: self)
    private(set) lazy var palette = CommandPaletteController(controller: self)
    private var menuBuilder: MainMenuBuilder?
    private var isClosingProject = false

    /// The Meshy API key: the login Keychain, or memory during the self-test.
    let apiKeyStore: APIKeyStore
    private(set) lazy var generation = MeshyGeneration(keyStore: apiKeyStore, folder: MeshyGeneration.defaultFolder)
    private lazy var generator = GenerateAssetWindowController(controller: self)

    init(defaults: UserDefaults, templatesDirectory: URL?, apiKeyStore: APIKeyStore = KeychainKeyStore.meshy) {
        self.defaults = defaults
        self.apiKeyStore = apiKeyStore
        recentsStore = RecentProjectsStore(defaults: defaults)
        layoutStore = WorkspaceLayoutStore(defaults: defaults)
        preferences = PreferencesStore(defaults: defaults)
        templates = TemplateLibrary(directory: templatesDirectory)
        // A template that fails validation is left out; say why for whoever ships Studio.
        for issue in templates.issues { NSLog("Hydro Studio: template “%@” ignored: %@", issue.folder, issue.reason) }
        welcomeModel = WelcomeModel(recents: recentsStore.load())
        registerCommands()
        registerEditingCommands()
        registerRunCommands()
        applyAppearance()
        // An edit the engine refused: say why.
        model.savesAutomatically = { [unowned self] in preferences.savesAutomatically }
        model.onEditError = { [unowned self] message in
            report(message, title: "The change could not be made.")
        }
    }

    var recents: [RecentProject] { recentsStore.load() }
    var isWelcomeVisible: Bool { welcome.window?.isVisible ?? false }
    var welcomeHasSheet: Bool { welcome.window?.attachedSheet != nil }
    var hasProject: Bool { model.session != nil }

    func installMenu() {
        let builder = MainMenuBuilder(
            commands: commands, dispatcher: dispatcher, recents: { [unowned self] in recents },
            openRecent: { [unowned self] in openProject(at: $0.url) },
            clearRecents: { [unowned self] in welcomeModel.recents = recentsStore.clear() })
        builder.install()
        menuBuilder = builder
    }

    // MARK: Commands

    private func registerCommands() {
        commands.register(
            StudioCommand(
                id: "app.settings", category: .app, title: { "Settings…" }, systemImage: "gearshape",
                shortcut: KeyShortcut(","), perform: { [unowned self] in settings.show() }))
        commands.register(
            StudioCommand(
                id: "file.newProject", category: .file, title: { "New Project…" }, systemImage: "plus.square",
                shortcut: KeyShortcut("n", [.command, .shift]),
                isEnabled: { [unowned self] in !templates.available.isEmpty },
                perform: { [unowned self] in
                    showWelcome()
                    welcomeModel.isCreatingProject = true
                }))
        commands.register(
            StudioCommand(
                id: "file.openProject", category: .file, title: { "Open Project…" }, systemImage: "folder",
                shortcut: KeyShortcut("o"), perform: { [unowned self] in chooseProject() }))
        commands.register(
            StudioCommand(
                id: "file.closeProject", category: .file, title: { "Close Project" }, systemImage: "xmark.square",
                shortcut: KeyShortcut("w", [.command, .shift]), isEnabled: { [unowned self] in hasProject },
                perform: { [unowned self] in requestCloseProject() }))
        commands.register(
            StudioCommand(
                id: "file.showInFinder", category: .file, title: { "Show Project in Finder" },
                systemImage: "folder.badge.gearshape", isEnabled: { [unowned self] in hasProject },
                perform: { [unowned self] in
                    if let url = model.projectURL { NSWorkspace.shared.activateFileViewerSelecting([url]) }
                }))

        let panels: [(WorkspacePanel, String, String, KeyShortcut)] = [
            (.navigator, "view.toggleNavigator", "sidebar.leading", KeyShortcut("0")),
            (.inspector, "view.toggleInspector", "sidebar.trailing", KeyShortcut("0", [.command, .option])),
            (.drawer, "view.toggleDrawer", "rectangle.bottomthird.inset.filled", KeyShortcut("y", [.command, .shift])),
        ]
        for (panel, id, image, shortcut) in panels {
            commands.register(
                StudioCommand(
                    id: id, category: .view,
                    title: { [unowned self] in
                        "\(workspace?.split.isVisible(panel) == true ? "Hide" : "Show") \(panel.title)"
                    },
                    systemImage: image, shortcut: shortcut, isEnabled: { [unowned self] in hasProject },
                    perform: { [unowned self] in
                        guard let split = workspace?.split else { return }
                        split.setVisible(panel, !split.isVisible(panel))
                        saveLayout()
                    }))
        }
        commands.register(
            StudioCommand(
                id: "view.commandPalette", category: .view, title: { "Command Palette…" }, systemImage: "command",
                shortcut: KeyShortcut("k"), perform: { [unowned self] in palette.toggle() }))
        for mode in AppearanceMode.allCases {
            commands.register(
                StudioCommand(
                    id: "view.appearance.\(mode.rawValue)", category: .view, title: { "Appearance: \(mode.title)" },
                    systemImage: "circle.lefthalf.filled", isOn: { [unowned self] in preferences.appearance == mode },
                    perform: { [unowned self] in setAppearance(mode) }))
        }
    }

    // MARK: Appearance

    func setAppearance(_ mode: AppearanceMode) {
        preferences.appearance = mode
        applyAppearance()
    }

    private func applyAppearance() {
        switch preferences.appearance {
        case .system: NSApp.appearance = nil
        case .light: NSApp.appearance = NSAppearance(named: .aqua)
        case .dark: NSApp.appearance = NSAppearance(named: .darkAqua)
        }
    }

    // MARK: Projects

    func showWelcome() {
        welcomeModel.recents = recents
        welcome.show()
    }

    /// What Studio shows at launch when no project is given.
    func showInitialWindow() {
        if preferences.reopensLastProject, let last = recents.first, last.isAvailable,
            openProject(at: last.url, reportingErrors: false)
        {
            return
        }
        showWelcome()
    }

    func chooseProject() {
        let panel = NSOpenPanel()
        panel.canChooseDirectories = true
        panel.canChooseFiles = false
        panel.allowsMultipleSelection = false
        panel.message = "Choose a Hydro project folder"
        panel.prompt = "Open"
        if panel.runModal() == .OK, let url = panel.url { openProject(at: url) }
    }

    /// Opens a project and shows its window. On failure nothing changes and
    /// the reason is shown. Returns whether the project is open.
    @discardableResult
    func openProject(at url: URL, reportingErrors: Bool = true, changesAlreadySettled: Bool = false) -> Bool {
        let url = url.standardizedFileURL
        if hasProject, model.projectURL == url {
            workspace?.window?.makeKeyAndOrderFront(nil)
            return true
        }
        do {
            // Studio's own check first: its message tells the user what to do.
            let manifest = try ProjectManifest.read(from: url)
            if hasProject {
                guard changesAlreadySettled || confirmLosingChanges() else { return false }
                closeProject(showingWelcome: false)
            }
            try model.open(projectRoot: url)
            guard let session = model.session else { return false }
            welcomeModel.recents = recentsStore.noteOpened(url, name: manifest.name)

            let controller = WorkspaceWindowController(
                model: model, session: session, layout: layoutStore.layout(for: url), commands: commands,
                dispatcher: dispatcher)
            controller.onClose = { [unowned self] in closeProject(windowIsClosing: true) }
            controller.shouldClose = { [unowned self] in confirmLosingChanges() }
            workspace = controller
            // The new window comes first: the app quits when its last window closes.
            controller.showWindow(nil)
            controller.window?.makeKeyAndOrderFront(nil)
            dismissWelcome()
            return true
        } catch {
            // The previous project may already be closed: never leave Studio
            // without a window.
            if !hasProject { showWelcome() }
            if reportingErrors { report(error, title: "The project could not be opened.") }
            return false
        }
    }

    /// Welcome goes away, with the New Project sheet if it is still open.
    private func dismissWelcome() {
        welcomeModel.isCreatingProject = false
        if let window = welcome.window, let sheet = window.attachedSheet { window.endSheet(sheet) }
        welcome.close()
    }

    /// Closes the project after asking about unsaved changes. Returns false
    /// when the user cancelled.
    @discardableResult
    func requestCloseProject() -> Bool {
        guard confirmLosingChanges() else { return false }
        closeProject()
        return true
    }

    enum UnsavedAnswer {
        case save, discard, cancel
    }

    /// What the self-test answers instead of the dialog.
    var unsavedAnswerWithoutDialog = UnsavedAnswer.cancel
    private(set) var unsavedQuestions = 0

    /// With unsaved changes, asks whether to save them. Returns true when
    /// the caller may go on: nothing to lose, saved, or discarded on purpose.
    func confirmLosingChanges() -> Bool {
        guard hasProject, model.edit.modified else { return true }
        // Saved automatically: nothing to ask, write what is left now.
        if let saved = model.saveIfAutomatic() { return saved }
        unsavedQuestions += 1
        let answer: UnsavedAnswer
        if presentsAlerts {
            let alert = NSAlert()
            alert.messageText = "Do you want to save the changes made to “\(model.snapshot?.scene.name ?? "the scene")”?"
            alert.informativeText = "Your changes will be lost if you don’t save them."
            alert.addButton(withTitle: "Save")
            alert.addButton(withTitle: "Cancel")
            alert.addButton(withTitle: "Don’t Save").hasDestructiveAction = true
            switch alert.runModal() {
            case .alertFirstButtonReturn: answer = .save
            case .alertThirdButtonReturn: answer = .discard
            default: answer = .cancel
            }
        } else {
            answer = unsavedAnswerWithoutDialog
        }
        switch answer {
        case .save: return model.save()
        case .discard: return true
        case .cancel: return false
        }
    }

    /// `windowIsClosing` is true when the user closed the project window
    /// (red button, ⌘W): AppKit is already closing it.
    func closeProject(showingWelcome: Bool = true, windowIsClosing: Bool = false) {
        guard hasProject, !isClosingProject else { return }
        isClosingProject = true
        defer { isClosingProject = false }
        saveLayout()
        palette.close()
        if showingWelcome { showWelcome() }
        model.close()
        let window = workspace?.window
        workspace = nil
        window?.delegate = nil
        if !windowIsClosing { window?.close() }
    }

    func saveLayout() {
        guard let url = model.projectURL, let split = workspace?.split else { return }
        layoutStore.save(split.currentLayout(), for: url)
    }

    /// Creates a project from a template and opens it.
    func createProject(name: String, in parent: URL, template: ProjectTemplate) throws {
        // Ask about unsaved changes before anything is written to disk.
        guard confirmLosingChanges() else { return }
        let url = try ProjectCreator.create(name: name, in: parent, from: template)
        defaults.set(parent.path, forKey: "lastProjectLocation")
        guard openProject(at: url, changesAlreadySettled: true) else { return }
        // Start on the player when the template has one: it is what the user
        // will want to look at and tune first.
        // The object the player drives, whichever component makes it so.
        let drivers = ["FirstPersonController", "PlayerInput"]
        if let player = model.snapshot?.scene.objects.first(where: { object in
            drivers.contains { object.components[$0] != nil }
        }) {
            model.select(ordered: [player.id])
            model.focusSelection()
        }
    }

    var defaultProjectLocation: URL {
        if let path = defaults.string(forKey: "lastProjectLocation"),
            FileManager.default.fileExists(atPath: path)
        {
            return URL(fileURLWithPath: path, isDirectory: true)
        }
        return FileManager.default.urls(for: .documentDirectory, in: .userDomainMask).first
            ?? FileManager.default.homeDirectoryForCurrentUser
    }

    func removeRecent(_ project: RecentProject) {
        welcomeModel.recents = recentsStore.remove(path: project.path)
    }

    /// Shows an error with its cause, on the window the user is looking at.
    func report(_ error: Error, title: String) {
        report((error as? LocalizedError)?.errorDescription ?? String(describing: error), title: title)
    }

    func report(_ message: String, title: String) {
        let alert = NSAlert()
        alert.alertStyle = .warning
        alert.messageText = title
        alert.informativeText = message
        lastReportedError = alert.informativeText
        guard presentsAlerts else { return }
        if let window = NSApp.keyWindow ?? welcome.window {
            alert.beginSheetModal(for: window)
        } else {
            alert.runModal()
        }
    }

    /// Saves the selection as a prefab, after asking before replacing one
    /// of the same name.
    private func createPrefab() {
        guard let target = model.prefabTarget() else { return }
        if target.exists, presentsAlerts {
            let name = ((target.path as NSString).lastPathComponent as NSString).deletingPathExtension
            let alert = NSAlert()
            alert.messageText = "A prefab named “\((name as NSString).deletingPathExtension)” already exists."
            alert.informativeText = "Replacing it changes what is created from it from now on. Copies already in the scene stay as they are."
            alert.addButton(withTitle: "Replace")
            alert.addButton(withTitle: "Cancel")
            guard alert.runModal() == .alertFirstButtonReturn else { return }
        }
        savePrefab()
    }

    /// Writes the prefab; says which references to other objects it left out.
    private func savePrefab() {
        guard let saved = model.saveSelectionAsPrefab(), !saved.cleared.isEmpty else { return }
        report(
            "A prefab only points at its own objects. These references pointed outside it and were left empty in the prefab: \(saved.cleared.joined(separator: ", ")). The object in the scene is unchanged.",
            title: "Prefab saved as \(saved.path).")
    }

    /// The self-test turns alerts off and reads the message instead.
    var presentsAlerts = true
    private(set) var lastReportedError: String?

    // MARK: Editing commands

    /// True while the user types in a text field: scene shortcuts stand back.
    private var isEditingText: Bool {
        focusedText != nil
    }

    /// The text being edited in the window the user is in. Studio may not
    /// be the active application when a command runs, so the project window
    /// is the fallback.
    private var focusedText: NSText? {
        (NSApp.keyWindow ?? workspace?.window)?.firstResponder as? NSText
    }

    private var textUndoManager: UndoManager? {
        focusedText?.undoManager
    }

    /// Editing is for the stopped scene: the game runs on a copy of it.
    private var canEditScene: Bool { hasProject && !isEditingText && !model.edit.isPlaying }
    private var hasSelection: Bool { canEditScene && !model.selection.isEmpty }

    private func registerEditingCommands() {
        commands.register(
            StudioCommand(
                id: "file.save", category: .file, title: { "Save" }, systemImage: "square.and.arrow.down.on.square",
                shortcut: KeyShortcut("s"), isEnabled: { [unowned self] in hasProject && model.edit.modified },
                perform: { [unowned self] in
                    NotificationCenter.default.post(name: .commitPendingEdits, object: nil)
                    model.save()
                }))
        commands.register(
            StudioCommand(
                id: "file.importModel", category: .file, title: { "Import Model…" },
                systemImage: "square.and.arrow.down", shortcut: KeyShortcut("i", [.command, .shift]),
                isEnabled: { [unowned self] in hasProject }, perform: { [unowned self] in chooseModelToImport() }))
        commands.register(
            StudioCommand(
                id: "file.generateAsset", category: .file, title: { "Generate 3D Asset…" }, systemImage: "sparkles",
                isEnabled: { [unowned self] in hasProject }, perform: { [unowned self] in generator.show() }))

        commands.register(
            StudioCommand(
                id: "file.export", category: .file, title: { "Export Game…" }, systemImage: "shippingbox",
                shortcut: KeyShortcut("e", [.command, .shift]),
                isEnabled: { [unowned self] in hasProject && !model.edit.isPlaying },
                perform: { [unowned self] in chooseExportDestination() }))

        // In a text field, Undo and Redo belong to the text.
        commands.register(
            StudioCommand(
                id: "edit.undo", category: .edit,
                title: { [unowned self] in
                    isEditingText ? "Undo" : "Undo \(model.snapshot?.undoLabel ?? "")".trimmingCharacters(in: .whitespaces)
                },
                systemImage: "arrow.uturn.backward", shortcut: KeyShortcut("z"),
                isEnabled: { [unowned self] in
                    isEditingText
                        ? textUndoManager?.canUndo ?? false : hasProject && model.edit.canUndo && !model.edit.isPlaying
                },
                perform: { [unowned self] in
                    if isEditingText { textUndoManager?.undo() } else { model.undo() }
                }))
        commands.register(
            StudioCommand(
                id: "edit.redo", category: .edit,
                title: { [unowned self] in
                    isEditingText ? "Redo" : "Redo \(model.snapshot?.redoLabel ?? "")".trimmingCharacters(in: .whitespaces)
                },
                systemImage: "arrow.uturn.forward", shortcut: KeyShortcut("z", [.command, .shift]),
                isEnabled: { [unowned self] in
                    isEditingText
                        ? textUndoManager?.canRedo ?? false : hasProject && model.edit.canRedo && !model.edit.isPlaying
                },
                perform: { [unowned self] in
                    if isEditingText { textUndoManager?.redo() } else { model.redo() }
                }))
        commands.register(
            StudioCommand(
                id: "edit.duplicate", category: .edit, title: { "Duplicate" }, systemImage: "plus.square.on.square",
                shortcut: KeyShortcut("d"), isEnabled: { [unowned self] in hasSelection },
                perform: { [unowned self] in model.duplicateSelection() }))
        commands.register(
            StudioCommand(
                id: "object.group", category: .object, title: { "Group" }, systemImage: "folder",
                shortcut: KeyShortcut("g"), isEnabled: { [unowned self] in hasSelection && canEditScene },
                perform: { [unowned self] in
                    workspace?.split.setVisible(.navigator, true)
                    model.groupSelection()
                }))
        commands.register(
            StudioCommand(
                id: "edit.delete", category: .edit, title: { "Delete" }, systemImage: "trash",
                shortcut: KeyShortcut("\u{8}"), isEnabled: { [unowned self] in hasSelection },
                perform: { [unowned self] in model.deleteSelection() }))

        for preset in ObjectPreset.all {
            commands.register(
                StudioCommand(
                    id: "object.new.\(preset.id)", category: .object, title: { "New \(preset.title)" },
                    systemImage: preset.systemImage, isEnabled: { [unowned self] in canEditScene },
                    perform: { [unowned self] in model.create(preset) }))
        }
        commands.register(
            StudioCommand(
                id: "object.createPrefab", category: .object, title: { "Create Prefab" },
                systemImage: "square.stack.3d.up",
                isEnabled: { [unowned self] in hasSelection && model.selection.count == 1 },
                perform: { [unowned self] in createPrefab() }))
        commands.register(
            StudioCommand(
                id: "object.updatePrefab", category: .object, title: { "Update Prefab" },
                systemImage: "arrow.triangle.2.circlepath",
                isEnabled: { [unowned self] in hasSelection && model.prefabTarget()?.exists == true },
                perform: { [unowned self] in savePrefab() }))
        commands.register(
            StudioCommand(
                id: "object.newChild", category: .object, title: { "New Child" }, systemImage: "plus.circle",
                isEnabled: { [unowned self] in hasSelection },
                perform: { [unowned self] in
                    if let preset = ObjectPreset.all.first { model.create(preset, asChildOf: model.selection.last) }
                }))
        commands.register(
            StudioCommand(
                id: "object.rename", category: .object, title: { "Rename" }, systemImage: "pencil",
                isEnabled: { [unowned self] in hasSelection },
                perform: { [unowned self] in
                    workspace?.split.setVisible(.navigator, true)
                    model.renamingID = model.selection.last
                }))
        commands.register(
            StudioCommand(
                id: "object.moveToRoot", category: .object, title: { "Move to Root" },
                systemImage: "arrow.up.to.line",
                isEnabled: { [unowned self] in hasSelection && model.selectedObjects.contains { $0.parent != nil } },
                perform: { [unowned self] in model.reparent(model.selection, to: nil) }))
        commands.register(
            StudioCommand(
                id: "object.moveUp", category: .object, title: { "Move Up" }, systemImage: "arrow.up",
                isEnabled: { [unowned self] in
                    hasSelection && model.selection.last.flatMap { model.snapshot?.moveCommand($0, up: true) } != nil
                },
                perform: { [unowned self] in model.moveSelection(up: true) }))
        commands.register(
            StudioCommand(
                id: "object.moveDown", category: .object, title: { "Move Down" }, systemImage: "arrow.down",
                isEnabled: { [unowned self] in
                    hasSelection && model.selection.last.flatMap { model.snapshot?.moveCommand($0, up: false) } != nil
                },
                perform: { [unowned self] in model.moveSelection(up: false) }))
        commands.register(
            StudioCommand(
                id: "object.toggleActive", category: .object,
                title: { [unowned self] in
                    model.selectedObjects.contains { $0.active } ? "Deactivate" : "Activate"
                },
                systemImage: "eye", isEnabled: { [unowned self] in hasSelection },
                perform: { [unowned self] in model.setActive(!model.selectedObjects.contains { $0.active }) }))
        commands.register(
            StudioCommand(
                id: "object.dropToGround", category: .object, title: { "Drop to Ground" },
                systemImage: "arrow.down.to.line", isEnabled: { [unowned self] in hasSelection },
                perform: { [unowned self] in model.dropSelectionToGround() }))
        commands.register(
            StudioCommand(
                id: "object.focus", category: .object, title: { "Focus Selection" }, systemImage: "scope",
                isEnabled: { [unowned self] in hasProject && !model.selection.isEmpty },
                perform: { [unowned self] in model.focusSelection() }))

        let tools: [(EditorTool, String, String, String)] = [
            (.select, "select", "Select Tool", "cursorarrow"),
            (.move, "move", "Move Tool", "arrow.up.and.down.and.arrow.left.and.right"),
            (.rotate, "rotate", "Rotate Tool", "arrow.triangle.2.circlepath"),
            (.scale, "scale", "Scale Tool", "arrow.up.left.and.arrow.down.right"),
            (.wall, "wall", "Wall Tool", "pencil.line"),
        ]
        for (tool, id, title, image) in tools {
            commands.register(
                StudioCommand(
                    id: "tool.\(id)", category: .view, title: { title }, systemImage: image,
                    isEnabled: { [unowned self] in hasProject && !model.edit.isPlaying }, isOn: { [unowned self] in model.edit.tool == tool },
                    perform: { [unowned self] in model.setTool(tool) }))
        }
        commands.register(
            StudioCommand(
                id: "view.toggleSpace", category: .view,
                title: { [unowned self] in model.edit.space == .local ? "Use World Axes" : "Use Local Axes" },
                systemImage: "globe", isEnabled: { [unowned self] in hasProject },
                perform: { [unowned self] in model.setSpace(model.edit.space == .local ? .world : .local) }))
        commands.register(
            StudioCommand(
                id: "view.toggleGrid", category: .view,
                title: { [unowned self] in model.edit.grid ? "Hide Grid" : "Show Grid" }, systemImage: "grid",
                isEnabled: { [unowned self] in hasProject },
                perform: { [unowned self] in model.setGrid(!model.edit.grid) }))
        commands.register(
            StudioCommand(
                id: "view.topView", category: .view,
                title: { [unowned self] in model.edit.topView ? "3D View" : "Top View" }, systemImage: "map",
                isEnabled: { [unowned self] in hasProject && !model.edit.isPlaying },
                isOn: { [unowned self] in model.edit.topView },
                perform: { [unowned self] in model.setTopView(!model.edit.topView) }))
        commands.register(
            StudioCommand(
                id: "view.toggleSnap", category: .view, title: { "Snap to Grid" },
                systemImage: "squareshape.split.3x3", isEnabled: { [unowned self] in hasProject },
                isOn: { [unowned self] in model.edit.snap },
                perform: { [unowned self] in model.setSnap(!model.edit.snap) }))
        commands.register(
            StudioCommand(
                id: "view.toggleInterface", category: .view, title: { "Show Game Interface" },
                systemImage: "rectangle.on.rectangle", isEnabled: { [unowned self] in hasProject && !model.edit.isPlaying },
                isOn: { [unowned self] in model.edit.showInterface },
                perform: { [unowned self] in model.setShowInterface(!model.edit.showInterface) }))
        commands.register(
            StudioCommand(
                id: "view.toggleFPS", category: .view, title: { "Show FPS" }, systemImage: "speedometer",
                isEnabled: { [unowned self] in hasProject },
                isOn: { [unowned self] in model.showsFPS },
                perform: { [unowned self] in model.showsFPS.toggle() }))
    }

    private func registerRunCommands() {
        commands.register(
            StudioCommand(
                id: "run.play", category: .run,
                title: { [unowned self] in model.edit.play == .paused ? "Resume" : "Play" },
                systemImage: "play.fill", shortcut: KeyShortcut("r"),
                isEnabled: { [unowned self] in hasProject && model.edit.play != .playing },
                perform: { [unowned self] in
                    // A value typed but not yet entered counts.
                    NotificationCenter.default.post(name: .commitPendingEdits, object: nil)
                    model.play()
                }))
        commands.register(
            StudioCommand(
                id: "run.pause", category: .run, title: { "Pause" }, systemImage: "pause.fill",
                shortcut: KeyShortcut("y", [.command, .control]),
                isEnabled: { [unowned self] in hasProject && model.edit.play == .playing },
                perform: { [unowned self] in model.pause() }))
        commands.register(
            StudioCommand(
                id: "run.stop", category: .run, title: { "Stop" }, systemImage: "stop.fill",
                shortcut: KeyShortcut("."), isEnabled: { [unowned self] in hasProject && model.edit.isPlaying },
                perform: { [unowned self] in model.stop() }))
    }

    // MARK: Export

    /// The game runtime shipped inside Studio, copied into every exported game.
    var runtimeURL: URL? {
        guard let url = Bundle.main.resourceURL?.appendingPathComponent("Runtime/player"),
            FileManager.default.isExecutableFile(atPath: url.path)
        else { return nil }
        return url
    }

    private(set) var lastExportedGame: URL?

    /// Asks where to put the game, then exports it.
    func chooseExportDestination() {
        guard hasProject, saveBeforeExport() else { return }
        let panel = NSSavePanel()
        panel.nameFieldStringValue = "\(model.projectName ?? "Game").app"
        panel.allowedContentTypes = [.applicationBundle]
        panel.message = "Export a standalone game for this Mac"
        panel.prompt = "Export"
        // Remembered in project.json, for the next export too.
        let project = model.projectURL
        let splash = NSButton(
            checkboxWithTitle: "Open the game on a “Powered by Hydro” screen", target: nil, action: nil)
        splash.state = project.map { ProjectManifest.showsMadeWithHydro(in: $0) } ?? true ? .on : .off
        splash.toolTip = "Two seconds, with the Hydro Engine logo. Hydro is free: keeping it helps others find it."
        let accessory = NSView(frame: NSRect(x: 0, y: 0, width: 420, height: 36))
        splash.frame.origin = NSPoint(x: 16, y: 8)
        splash.sizeToFit()
        accessory.addSubview(splash)
        panel.accessoryView = accessory
        guard panel.runModal() == .OK, let url = panel.url else { return }
        if let project {
            do {
                try ProjectManifest.setShowsMadeWithHydro(splash.state == .on, in: project)
            } catch {
                report(error, title: "The export setting could not be saved.")
                return
            }
        }
        exportGame(to: url)
    }

    /// The export reads the files of the project: unsaved changes would be
    /// left out, so they are saved first, with the user's agreement.
    private func saveBeforeExport() -> Bool {
        guard model.edit.modified else { return true }
        if presentsAlerts {
            let alert = NSAlert()
            alert.messageText = "Save the scene before exporting?"
            alert.informativeText = "The game is exported from the saved files. Your latest changes are not saved yet."
            alert.addButton(withTitle: "Save and Export")
            alert.addButton(withTitle: "Cancel")
            guard alert.runModal() == .alertFirstButtonReturn else { return false }
        } else if unsavedAnswerWithoutDialog != .save {
            return false
        }
        return model.save()
    }

    /// Exports the open project as a standalone application. Returns whether it worked.
    @discardableResult
    func exportGame(to destination: URL) -> Bool {
        guard let project = model.projectURL, saveBeforeExport() else { return false }
        do {
            let closure = try JSONDecoder().decode(
                ProjectClosure.self, from: Data(try EngineSession.projectClosureJSON(at: project).utf8))
            try GameExporter.export(project: project, closure: closure, to: destination, runtime: runtimeURL)
            lastExportedGame = destination
            if presentsAlerts {
                let alert = NSAlert()
                alert.messageText = "“\(destination.lastPathComponent)” was exported."
                alert.informativeText =
                    "It runs on this Mac without Hydro Studio. It is signed for this Mac only: giving it to someone else needs a Developer ID signature, which Studio does not do yet."
                alert.addButton(withTitle: "Show in Finder")
                alert.addButton(withTitle: "OK")
                if alert.runModal() == .alertFirstButtonReturn {
                    NSWorkspace.shared.activateFileViewerSelecting([destination])
                }
            }
            return true
        } catch {
            report(error, title: "The game could not be exported.")
            return false
        }
    }

    func showSettings() {
        settings.show()
    }

    func chooseModelToImport() {
        let panel = NSOpenPanel()
        panel.canChooseDirectories = false
        panel.allowsMultipleSelection = true
        panel.message = "Choose .glb or .gltf models to copy into the project"
        panel.prompt = "Import"
        if panel.runModal() == .OK {
            for url in panel.urls { model.importModel(from: url) }
        }
    }

    func prepareToTerminate() {
        saveLayout()
        model.close()
    }
}
