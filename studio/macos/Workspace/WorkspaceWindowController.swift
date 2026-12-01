import AppKit
import Combine
import EngineBridge
import StudioKit

/// The window of an open project: native toolbar and the split panels.
@MainActor
final class WorkspaceWindowController: NSWindowController, NSWindowDelegate, NSToolbarDelegate {
    let split: WorkspaceSplitViewController
    private let commands: CommandRegistry
    private let dispatcher: CommandDispatcher
    private let model: StudioModel
    private var subscriptions: Set<AnyCancellable> = []
    private weak var toolGroup: NSToolbarItemGroup?
    /// Called when the user closes the window.
    var onClose: (() -> Void)?
    /// Asked before the window closes; returning false keeps it open.
    var shouldClose: (() -> Bool)?

    private static let toolbarCommands = [
        "view.toggleNavigator", "run.play", "run.pause", "run.stop", "view.toggleSpace", "view.toggleSnap",
        "view.topView", "view.toggleDrawer",
        "view.toggleInspector",
    ]
    private static let toolsIdentifier = NSToolbarItem.Identifier("tools")
    private static let tools: [(EditorTool, String, String)] = [
        (.select, "cursorarrow", "Select (Q)"), (.move, "arrow.up.and.down.and.arrow.left.and.right", "Move (W)"),
        (.rotate, "arrow.triangle.2.circlepath", "Rotate (E)"),
        (.scale, "arrow.up.left.and.arrow.down.right", "Scale (R)"),
        (.wall, "pencil.line", "Wall (B)"),
    ]

    init(
        model: StudioModel, session: EngineSession, layout: WorkspaceLayout, commands: CommandRegistry,
        dispatcher: CommandDispatcher
    ) {
        split = WorkspaceSplitViewController(model: model, session: session, layout: layout, commands: commands)
        self.model = model
        self.commands = commands
        self.dispatcher = dispatcher
        let window = NSWindow(
            contentRect: NSRect(
                x: 0, y: 0, width: WorkspaceLayout.windowDefault.width, height: WorkspaceLayout.windowDefault.height),
            styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
        super.init(window: window)

        window.isReleasedWhenClosed = false
        window.tabbingMode = .disallowed
        window.title = model.projectName ?? "Hydro Studio"
        window.subtitle = model.snapshot?.scene.name ?? ""
        window.representedURL = model.projectURL
        window.contentViewController = split
        window.contentMinSize = NSSize(
            width: WorkspaceLayout.windowMinimum.width, height: WorkspaceLayout.windowMinimum.height)
        window.setContentSize(
            NSSize(width: WorkspaceLayout.windowDefault.width, height: WorkspaceLayout.windowDefault.height))
        window.center()
        window.delegate = self

        let toolbar = NSToolbar(identifier: "workspace")
        toolbar.delegate = self
        toolbar.displayMode = .iconOnly
        window.toolbar = toolbar
        window.toolbarStyle = .unified
        // Tab moves from the navigator to the viewport and back.
        window.autorecalculatesKeyViewLoop = true
        window.initialFirstResponder = split.viewport

        // The close button shows a dot while the scene has unsaved changes.
        model.$edit
            .sink { [weak self] flags in self?.show(flags) }
            .store(in: &subscriptions)
        model.$snapshot
            .sink { [weak self] snapshot in
                guard let self, let snapshot else { return }
                self.window?.title = snapshot.project.name
                self.showSubtitle(snapshot, self.model.edit)
            }
            .store(in: &subscriptions)
    }

    /// The published values arrive before the model holds them: use the
    /// ones given, not the model's.
    private func showSubtitle(_ snapshot: SceneSnapshot?, _ flags: StudioModel.EditFlags) {
        guard let snapshot else { return }
        let state: String? =
            switch flags.play {
            case .playing: "Playing"
            case .paused: "Paused"
            case .stopped: snapshot.modified ? "Edited" : nil
            }
        window?.subtitle = state.map { "\(snapshot.scene.name) — \($0)" } ?? snapshot.scene.name
    }

    private func show(_ flags: StudioModel.EditFlags) {
        showSubtitle(model.snapshot, flags)
        // A frame around the viewport says the game is running, in words too (the subtitle).
        split.viewport.showsPlayFrame = flags.isPlaying
        toolGroup?.isEnabled = !flags.isPlaying
        window?.isDocumentEdited = flags.modified
        if let index = Self.tools.firstIndex(where: { $0.0 == flags.tool }) {
            toolGroup?.setSelected(true, at: index)
        }
        window?.toolbar?.validateVisibleItems()
    }

    func windowShouldClose(_ sender: NSWindow) -> Bool {
        shouldClose?() ?? true
    }

    @objc private func toolChosen(_ sender: NSToolbarItemGroup) {
        guard Self.tools.indices.contains(sender.selectedIndex) else { return }
        model.setTool(Self.tools[sender.selectedIndex].0)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("WorkspaceWindowController is created in code")
    }

    func windowWillClose(_ notification: Notification) {
        onClose?()
    }

    // MARK: Toolbar

    func toolbarDefaultItemIdentifiers(_ toolbar: NSToolbar) -> [NSToolbarItem.Identifier] {
        [
            NSToolbarItem.Identifier("view.toggleNavigator"), .flexibleSpace, NSToolbarItem.Identifier("run.play"),
            NSToolbarItem.Identifier("run.pause"), NSToolbarItem.Identifier("run.stop"), .space, Self.toolsIdentifier,
            NSToolbarItem.Identifier("view.toggleSpace"), NSToolbarItem.Identifier("view.toggleSnap"),
            NSToolbarItem.Identifier("view.topView"), .flexibleSpace,
            NSToolbarItem.Identifier("view.toggleDrawer"), NSToolbarItem.Identifier("view.toggleInspector"),
        ]
    }

    func toolbarAllowedItemIdentifiers(_ toolbar: NSToolbar) -> [NSToolbarItem.Identifier] {
        toolbarDefaultItemIdentifiers(toolbar)
    }

    func toolbar(
        _ toolbar: NSToolbar, itemForItemIdentifier identifier: NSToolbarItem.Identifier,
        willBeInsertedIntoToolbar flag: Bool
    ) -> NSToolbarItem? {
        if identifier == Self.toolsIdentifier {
            let images = Self.tools.compactMap { NSImage(systemSymbolName: $0.1, accessibilityDescription: $0.2) }
            let group = NSToolbarItemGroup(
                itemIdentifier: identifier, images: images, selectionMode: .selectOne,
                labels: Self.tools.map(\.2), target: self, action: #selector(toolChosen(_:)))
            group.label = "Tool"
            group.toolTip = "Viewport tool: Select (Q), Move (W), Rotate (E), Scale (R), Wall (B)"
            group.setSelected(true, at: Self.tools.firstIndex { $0.0 == model.edit.tool } ?? 0)
            toolGroup = group
            return group
        }
        guard Self.toolbarCommands.contains(identifier.rawValue),
            let command = commands.command(identifier.rawValue)
        else { return nil }
        let item = CommandToolbarItem(itemIdentifier: identifier)
        item.commandID = command.id
        item.commands = commands
        item.isBordered = true
        item.target = dispatcher
        item.action = #selector(CommandDispatcher.runToolbarItem(_:))
        item.validate()
        return item
    }
}

/// A toolbar button bound to a command: same title, same enabling.
@MainActor
final class CommandToolbarItem: NSToolbarItem {
    var commandID = ""
    weak var commands: CommandRegistry?

    override func validate() {
        guard let command = commands?.command(commandID) else { return }
        let title = command.title()
        image = command.systemImage.flatMap { NSImage(systemSymbolName: $0, accessibilityDescription: title) }
        // A switch that is on is drawn in the accent color.
        if command.isOn?() == true {
            image = image?.withSymbolConfiguration(.init(paletteColors: [.controlAccentColor]))
        }
        label = title
        toolTip = command.shortcut.map { "\(title) (\($0.display))" } ?? title
        isEnabled = command.isEnabled()
    }
}
