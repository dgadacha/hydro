import AppKit
import EngineBridge
import StudioKit
import SwiftUI

/// Presentation state of the open project. The engine holds the scene and
/// its history; this holds what the windows show, and turns user actions
/// into commands for the engine.
@MainActor
final class StudioModel: ObservableObject {
    /// What the menus and the toolbar need to know about the editing state.
    struct EditFlags: Equatable {
        var modified = false
        var canUndo = false
        var canRedo = false
        var tool = EditorTool.select
        var space = EditorSpace.world
        var grid = true
        var play = PlayState.stopped
        /// The running game wants the pointer hidden and locked.
        var wantsPointer = false
        var topView = false
        var snap = true
        var showInterface = true

        var isPlaying: Bool { play != .stopped }
    }

    @Published private(set) var session: EngineSession?
    @Published private(set) var projectURL: URL?
    @Published private(set) var snapshot: SceneSnapshot?
    /// Selected objects in the order they were selected; the last is the primary.
    @Published private(set) var selection: [UUID] = []
    @Published private(set) var edit = EditFlags()
    @Published private(set) var assets: [AssetItem] = []
    /// What is wrong with the identities of the assets, in words (ADR 0007).
    @Published private(set) var assetProblems: [String] = []
    /// The object whose name is being typed in the navigator.
    @Published var renamingID: UUID?
    /// Called with the reason when the engine refuses an edit.
    var onEditError: ((String) -> Void)?
    /// Set when the engine stops with an error it cannot recover from.
    @Published private(set) var errorMessage: String?

    /// Built-in components as the engine describes them.
    let catalog: ComponentCatalog
    /// Numbers that change several times a second live in their own object,
    /// so that the navigator and the inspector are not redrawn with them.
    let diagnostics = DiagnosticsModel()
    /// Values of the running game, refreshed a few times a second during Play.
    let live = LiveValuesModel()
    let console = ConsoleModel()
    /// The frame rate is shown over the game.
    @Published var showsFPS = UserDefaults.standard.object(forKey: "showsFPS") as? Bool ?? true {
        didSet { UserDefaults.standard.set(showsFPS, forKey: "showsFPS") }
    }

    /// The live viewport. Not retained.
    private(set) weak var viewport: MetalViewportView?
    private var statsTimer: Timer?
    private var lastState: EditorState?

    init() {
        catalog = (try? ComponentCatalog.decode(EngineSession.catalogJSON())) ?? .empty
    }

    var projectName: String? { snapshot?.project.name ?? projectURL?.lastPathComponent }
    var selectedObjects: [SceneObject] { selection.compactMap { snapshot?.object($0) } }
    var primaryObject: SceneObject? { snapshot?.object(selection.last) }

    // MARK: Project

    /// Opens a project folder: creates the engine session and reads the scene.
    func open(projectRoot: URL) throws {
        close()
        let session = try EngineSession(projectRoot: projectRoot)
        do {
            snapshot = try SceneSnapshot.decode(try session.sceneSnapshotJSON())
        } catch {
            session.close()
            throw error
        }
        self.session = session
        projectURL = projectRoot
        selection = []
        renamingID = nil
        errorMessage = nil
        lastState = nil
        refreshAssets()
        poll()
        startStatsTimer()
    }

    func close() {
        statsTimer?.invalidate()
        statsTimer = nil
        viewport?.detach()
        viewport = nil
        session?.close()
        session = nil
        snapshot = nil
        selection = []
        renamingID = nil
        projectURL = nil
        assets = []
        edit = EditFlags()
        lastState = nil
        diagnostics.stats = nil
    }

    func register(viewport: MetalViewportView) {
        self.viewport = viewport
    }

    func engineFailed(_ message: String) {
        errorMessage = message
    }

    private func startStatsTimer() {
        let timer = Timer(timeInterval: 0.25, repeats: true) { [weak self] _ in
            MainActor.assumeIsolated {
                guard let self, let session = self.session else { return }
                self.diagnostics.stats = try? session.stats()
                if self.edit.isPlaying { self.live.read(from: session) }
                self.console.read(from: session)
                // Keeps the windows right while the viewport is not ticking.
                self.poll()
            }
        }
        RunLoop.main.add(timer, forMode: .common)
        statsTimer = timer
    }

    /// Reads the engine's counters and refreshes only what changed. Called
    /// after every frame and after every command; it costs one small call
    /// when nothing changed.
    func poll() {
        guard let session, let state = try? session.editorState(), state != lastState else { return }
        let previous = lastState
        lastState = state
        if state.sceneRevision != previous?.sceneRevision || state.modified != previous?.modified,
            let json = try? session.sceneSnapshotJSON(), let fresh = try? SceneSnapshot.decode(json)
        {
            snapshot = fresh
            if let renaming = renamingID, fresh.object(renaming) == nil { renamingID = nil }
        }
        if state.selectionRevision != previous?.selectionRevision {
            let current = (try? session.selection()) ?? []
            if current != selection { selection = current }
        }
        let flags = EditFlags(
            modified: state.modified, canUndo: state.canUndo, canRedo: state.canRedo, tool: state.tool,
            space: state.space, grid: state.grid, play: state.play, wantsPointer: state.wantsPointer,
            topView: state.topView, snap: state.snap, showInterface: state.showInterface)
        // A new game starts with an empty console.
        if flags.isPlaying, !edit.isPlaying { console.clear() }
        if flags != edit { edit = flags }
        if !flags.isPlaying, !live.values.isEmpty { live.values = [:] }
        // Any change, undo and redo included: saved by itself shortly after.
        if state.modified, !flags.isPlaying, savesAutomatically(),
            state.sceneRevision != previous?.sceneRevision || state.modified != previous?.modified
        {
            scheduleAutosave()
        }
    }

    // MARK: Selection

    /// Selection as the lists want it. Order is kept: what was already
    /// selected stays first, the newly selected object becomes the primary.
    var selectionSet: Set<UUID> {
        get { Set(selection) }
        set { select(newValue) }
    }

    func select(_ ids: Set<UUID>) {
        let kept = selection.filter(ids.contains)
        let added = (snapshot?.scene.objects.map(\.id) ?? []).filter { ids.contains($0) && !kept.contains($0) }
        select(ordered: kept + added)
    }

    func select(ordered ids: [UUID]) {
        guard ids != selection, let session else { return }
        try? session.setSelection(ids)
        poll()
    }

    // MARK: Editing

    /// Sends a transaction to the engine. On refusal the scene is unchanged
    /// and the reason is shown.
    @discardableResult
    func perform(_ label: String, _ commands: [SceneCommand]) -> TransactionResult? {
        guard let session, !commands.isEmpty else { return nil }
        do {
            let answer = try session.execute(requestJSON: try SceneTransaction(label, commands).json())
            poll()
            return try? TransactionResult.decode(answer)
        } catch {
            onEditError?(String(describing: error))
            poll()
            return nil
        }
    }

    func undo() {
        guard let session else { return }
        _ = try? session.undo()
        poll()
    }

    func redo() {
        guard let session else { return }
        _ = try? session.redo()
        poll()
    }

    /// Whether changes are saved by themselves; the controller reads the preference.
    var savesAutomatically: () -> Bool = { false }
    private var pendingAutosave: Task<Void, Never>?

    /// Saves a moment after the last change, so that a burst of edits is
    /// one write. Never while the game runs: Play does not change the scene.
    private func scheduleAutosave() {
        pendingAutosave?.cancel()
        pendingAutosave = Task { @MainActor [weak self] in
            try? await Task.sleep(nanoseconds: 1_000_000_000)
            guard let self, !Task.isCancelled, self.edit.modified, !self.edit.isPlaying,
                self.savesAutomatically()
            else { return }
            _ = self.save()
        }
    }

    /// Saves now what the automatic save has not written yet. Returns false
    /// only when there was something to save and it failed.
    func saveIfAutomatic() -> Bool? {
        guard savesAutomatically() else { return nil }
        pendingAutosave?.cancel()
        return edit.modified ? save() : true
    }

    /// Writes the scene to its file. Returns whether it was saved.
    @discardableResult
    func save() -> Bool {
        guard let session else { return false }
        do {
            try session.save()
            poll()
            return true
        } catch {
            onEditError?("The scene could not be saved. \(error)")
            return false
        }
    }

    func create(_ preset: ObjectPreset, asChildOf parent: UUID? = nil) {
        perform(
            "New \(preset.title)",
            [.createObject(name: preset.title, parent: parent, components: preset.components)])
    }

    func deleteSelection() {
        guard let snapshot, !selection.isEmpty else { return }
        perform("Delete", [.deleteObjects(snapshot.roots(of: selection))])
    }

    /// Puts the selection under a new empty object, which is then selected.
    func groupSelection() {
        let group = UUID()
        guard let snapshot, let commands = snapshot.groupCommands(selection, group: group, name: "Group"),
            perform("Group", commands) != nil
        else { return }
        select(ordered: [group])
        // Named right away, in the list.
        renamingID = group
    }

    func dropSelectionToGround() {
        guard let session else { return }
        do {
            try session.dropToGround()
        } catch {
            onEditError?(String(describing: error))
        }
        poll()
    }

    func duplicateSelection() {
        guard let snapshot, !selection.isEmpty else { return }
        perform("Duplicate", [.duplicateObjects(snapshot.roots(of: selection))])
    }

    func rename(_ id: UUID, to name: String) {
        guard snapshot?.object(id)?.name != name.trimmingCharacters(in: .whitespaces) else { return }
        perform("Rename", [.rename(id, name)])
    }

    func setActive(_ active: Bool, on ids: [UUID]? = nil) {
        let targets = targets(ids).filter { $0.active != active }
        perform(active ? "Activate" : "Deactivate", targets.map { .setActive($0.id, active) })
    }

    /// Moves objects under a parent, or to the root with nil.
    func reparent(_ ids: [UUID], to parent: UUID?) {
        guard let snapshot else { return }
        let moved = snapshot.roots(of: ids).filter { $0 != parent && snapshot.object($0)?.parent != parent }
        perform("Move in Hierarchy", moved.map { .reparent($0, parent: parent, before: nil) })
    }

    func moveSelection(up: Bool) {
        guard let snapshot, let id = selection.last, let command = snapshot.moveCommand(id, up: up) else { return }
        perform(up ? "Move Up" : "Move Down", [command])
    }

    /// The objects an edit applies to. An inspector field sends its value
    /// when it loses the focus, which is exactly what selecting another
    /// object causes: the edit must go to the objects the field was showing,
    /// not to the new selection.
    private func targets(_ ids: [UUID]?) -> [SceneObject] {
        (ids ?? selection).compactMap { snapshot?.object($0) }
    }

    /// Sets one property on every given object that has the component
    /// (the selection when `ids` is nil).
    func setProperty(component: String, path: [String], value: JSONValue, label: String, on ids: [UUID]? = nil) {
        let targets = targets(ids).filter { $0.components[component] != nil }
        perform(label, targets.map { .setProperty($0.id, component: component, path: path, value: value) })
    }

    func addComponent(_ name: String, on ids: [UUID]? = nil) {
        let targets = targets(ids).filter { $0.components[name] == nil }
        let title = catalog.component(name)?.title ?? name
        perform("Add \(title)", targets.map { .addComponent($0.id, component: name, value: nil) })
    }

    func removeComponent(_ name: String, on ids: [UUID]? = nil) {
        let targets = targets(ids).filter { $0.components[name] != nil }
        let title = catalog.component(name)?.title ?? name
        perform("Remove \(title)", targets.map { .removeComponent($0.id, component: name) })
    }

    func resetComponent(_ name: String, on ids: [UUID]? = nil) {
        guard let info = catalog.component(name) else { return }
        let targets = targets(ids).filter { $0.components[name] != nil }
        perform(
            "Reset \(info.title)",
            targets.map { .setProperty($0.id, component: name, path: [], value: info.default) })
    }

    // MARK: Play

    /// Starts the game from the scene as it is now, saved or not. Returns
    /// whether it started; the reason of a refusal is shown.
    @discardableResult
    func play() -> Bool {
        guard let session else { return false }
        do {
            switch edit.play {
            case .stopped: try session.play()
            case .paused: try session.setPaused(false)
            case .playing: break
            }
            poll()
            live.read(from: session)
            // The keyboard goes to the game.
            viewport?.window?.makeFirstResponder(viewport)
            return true
        } catch {
            onEditError?(String(describing: error))
            poll()
            return false
        }
    }

    func pause() {
        guard let session, edit.play == .playing else { return }
        viewport?.releasePointer()
        try? session.setPaused(true)
        poll()
    }

    /// Ends the game. The scene is exactly as it was when Play was pressed.
    func stop() {
        guard let session, edit.isPlaying else { return }
        viewport?.releasePointer()
        do {
            try session.stop()
        } catch {
            onEditError?(String(describing: error))
        }
        poll()
    }

    // MARK: Tools

    func setTool(_ tool: EditorTool) {
        try? session?.setTool(tool)
        poll()
    }

    func setSpace(_ space: EditorSpace) {
        try? session?.setSpace(space)
        poll()
    }

    func setGrid(_ visible: Bool) {
        try? session?.setGrid(visible: visible)
        poll()
    }

    func setSnap(_ snap: Bool) {
        try? session?.setSnap(snap)
        poll()
    }

    func setShowInterface(_ shown: Bool) {
        try? session?.setShowInterface(shown)
        poll()
    }

    func setTopView(_ top: Bool) {
        try? session?.setTopView(top)
        poll()
    }

    func focusSelection() {
        try? session?.focusSelection()
    }

    func cancelInteraction() {
        try? session?.cancelInteraction()
    }

    // MARK: Assets

    func refreshAssets() {
        animationNames = [:]
        assets = projectURL.map { AssetLibrary.list(projectRoot: $0) } ?? []
        assetProblems = (try? session?.assetProblems()) ?? []
    }

    /// Copies a model into the project. Returns its path relative to `assets`.
    @discardableResult
    func importModel(from url: URL) -> String? {
        guard let projectURL else { return nil }
        do {
            let path = try AssetLibrary.importModel(from: url, projectRoot: projectURL)
            refreshAssets()
            return path
        } catch {
            onEditError?((error as? LocalizedError)?.errorDescription ?? String(describing: error))
            return nil
        }
    }

    /// Renames or moves an asset; `newPath` is relative to `assets`. Its
    /// identity goes with it, so nothing that uses it breaks (ADR 0007).
    /// Returns whether it worked.
    @discardableResult
    func renameAsset(_ item: AssetItem, to newPath: String) -> Bool {
        guard let session else { return false }
        var target = newPath.trimmingCharacters(in: .whitespaces)
        // The extension stays: a model stays a model.
        let suffix = item.kind == .prefab ? AssetLibrary.prefabSuffix : "." + (item.path as NSString).pathExtension
        if !target.lowercased().hasSuffix(suffix.lowercased()) { target += suffix }
        guard target != item.path else { return true }
        do {
            try session.renameAsset(from: item.path, to: target)
            refreshAssets()
            poll()
            return true
        } catch {
            onEditError?(String(describing: error))
            return false
        }
    }

    func addModelToScene(path: String) {
        create(ObjectPreset.model(path: path))
    }

    /// The prefab the selected object is saved as; nil unless exactly one
    /// object is selected.
    func prefabTarget() -> PrefabTarget? {
        guard selection.count == 1, let id = selection.last, let session else { return nil }
        return try? session.prefabTarget(id)
    }

    /// Saves the selected object as the prefab named after it. The field
    /// being typed in is committed first.
    func saveSelectionAsPrefab() -> SavedPrefab? {
        guard selection.count == 1, let id = selection.last, let session else { return nil }
        NotificationCenter.default.post(name: .commitPendingEdits, object: nil)
        do {
            let saved = try session.savePrefab(id)
            refreshAssets()
            return saved
        } catch {
            onEditError?(String(describing: error))
            return nil
        }
    }

    func addPrefabToScene(path: String) {
        guard let session else { return }
        do {
            _ = try session.addPrefab(path: path)
        } catch {
            onEditError?(String(describing: error))
        }
        poll()
    }

    private var animationNames: [String: [String]] = [:]

    /// The animations of a model of the project, read once per model until
    /// the assets change.
    func animations(ofModel path: String) -> [String] {
        if let known = animationNames[path] { return known }
        let names = (try? session?.modelAnimations(path: path)) ?? []
        animationNames[path] = names
        return names
    }

    /// Places a model or a prefab of the Assets panel in the scene.
    func addToScene(_ item: AssetItem) {
        switch item.kind {
        case .model: addModelToScene(path: item.path)
        case .prefab: addPrefabToScene(path: item.path)
        case .image, .audio, .other: break
        }
    }
}

/// Runtime values by object, then by component name, then by key.
@MainActor
final class LiveValuesModel: ObservableObject {
    @Published var values: [UUID: [String: JSONValue]] = [:]

    func read(from session: EngineSession) {
        guard let json = try? session.playValuesJSON(),
            let decoded = try? JSONDecoder().decode([String: [String: JSONValue]].self, from: Data(json.utf8))
        else { return }
        var next: [UUID: [String: JSONValue]] = [:]
        for (id, components) in decoded {
            if let uuid = UUID(uuidString: id) { next[uuid] = components }
        }
        if next != values { values = next }
    }
}

/// The console of the game: kept while it runs and after Stop, emptied when
/// the next game starts.
@MainActor
final class ConsoleModel: ObservableObject {
    @Published private(set) var entries: [ConsoleEntry] = []
    private var last: UInt64 = 0
    static let capacity = 1000

    func clear() {
        entries = []
        last = 0
    }

    /// Takes the new entries of the engine.
    func read(from session: EngineSession) {
        guard let fresh = try? session.consoleEntries(after: last), let newest = fresh.last else { return }
        entries.append(contentsOf: fresh)
        if entries.count > Self.capacity { entries.removeFirst(entries.count - Self.capacity) }
        last = newest.number
    }

    /// Empties the list but keeps reading after what it had.
    func hideAll() {
        entries = []
    }
}

@MainActor
final class DiagnosticsModel: ObservableObject {
    @Published var stats: EngineStats?
}
