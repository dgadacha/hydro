import CD2OEngine
import Foundation

/// A failure reported by the engine, with the message it gave.
public struct EngineError: Error, CustomStringConvertible, Equatable {
    public let status: Int32
    public let message: String

    public var description: String { message }

    /// True when the session is unusable and must be recreated.
    public var isFatal: Bool {
        status == Int32(D2O_PANICKED.rawValue) || status == Int32(D2O_SESSION_DEAD.rawValue)
    }
}

public enum PointerButton: UInt32 {
    case primary = 0
    case secondary = 1
    case middle = 2
}

public struct ViewportSize: Equatable {
    public var widthPx: UInt32
    public var heightPx: UInt32
    public var scale: Float

    public init(widthPx: UInt32, heightPx: UInt32, scale: Float) {
        self.widthPx = widthPx
        self.heightPx = heightPx
        self.scale = scale
    }
}

public struct EngineStats: Equatable {
    public var ticks: UInt64
    public var objects: Int
    public var tickMsP50: Float
    public var tickMsP95: Float
    public var tickMsMax: Float
    public var viewportAttached: Bool
    public var viewportWidthPx: UInt32
    public var viewportHeightPx: UInt32
}

public enum EditorTool: UInt32, CaseIterable, Sendable {
    case select = 0
    case move = 1
    case rotate = 2
    case scale = 3
    /// Drag on the ground to draw a wall.
    case wall = 4
}

/// Axes the move and rotate handles follow.
public enum EditorSpace: UInt32, CaseIterable, Sendable {
    case world = 0
    case local = 1
}

public enum PlayState: UInt32, Sendable {
    case stopped = 0
    case playing = 1
    case paused = 2
}

/// Read after every tick: tells what to refresh.
public struct EditorState: Equatable, Sendable {
    public var sceneRevision: UInt64
    public var selectionRevision: UInt64
    public var modified: Bool
    public var canUndo: Bool
    public var canRedo: Bool
    public var tool: EditorTool
    public var space: EditorSpace
    public var dragging: Bool
    public var grid: Bool
    /// Gizmo handle under the pointer: 0 for X, 1 for Y, 2 for Z.
    public var hoveredAxis: Int?
    public var play: PlayState
    /// The running game wants the pointer hidden and locked.
    public var wantsPointer: Bool
    /// The viewport shows the scene from above, like a map.
    public var topView: Bool
    /// Gizmo drags stop on round values.
    public var snap: Bool
    /// The game interface is drawn over the scene.
    public var showInterface: Bool
    /// The wall tool's point on the ground, X and Z in meters: the end of
    /// the wall being drawn, or where the next one would start.
    public var wallCursor: SIMD2<Float>?
    /// Length of the wall being drawn, in meters.
    public var wallLength: Float?
}

public struct CameraState: Equatable {
    public var pivot: SIMD3<Float>
    public var yaw: Float
    public var pitch: Float
    public var distance: Float
}

/// One engine session. The engine is main-thread only, and so is this class.
@MainActor
public final class EngineSession {
    /// ABI version this build of Studio was written against.
    public static let expectedABIVersion: UInt32 = UInt32(D2O_ABI_VERSION)

    public static var abiVersion: UInt32 { d2o_abi_version() }

    public let projectRoot: URL
    // Only touched on the main actor, and in deinit when nothing else can.
    nonisolated(unsafe) private var handle: OpaquePointer?

    /// Opens a project folder and loads its main scene.
    public init(projectRoot: URL) throws {
        guard Self.abiVersion == Self.expectedABIVersion else {
            throw EngineError(
                status: Int32(D2O_ENGINE_ERROR.rawValue),
                message: "Engine ABI \(Self.abiVersion) does not match Studio (\(Self.expectedABIVersion)).")
        }
        self.projectRoot = projectRoot
        var created: OpaquePointer?
        let status = projectRoot.path.withCString { d2o_session_create($0, &created) }
        try Self.check(status)
        handle = created
    }

    deinit {
        // `close()` is the supported path. If it was not called, the engine
        // refuses the call off the main thread and the session leaks instead
        // of crashing.
        if let handle { d2o_session_destroy(handle) }
    }

    /// Detaches the viewport and frees the engine session. Safe to call twice.
    public func close() {
        if let handle { d2o_session_destroy(handle) }
        handle = nil
    }

    public var isOpen: Bool { handle != nil }

    /// Starts drawing into an `NSView`. The view must stay alive until `detachViewport()` returns.
    public func attachViewport(view: UnsafeMutableRawPointer, size: ViewportSize) throws {
        try Self.check(d2o_viewport_attach(handle, view, size.widthPx, size.heightPx, size.scale))
    }

    public func resizeViewport(_ size: ViewportSize) throws {
        try Self.check(d2o_viewport_resize(handle, size.widthPx, size.heightPx, size.scale))
    }

    public func detachViewport() throws {
        try Self.check(d2o_viewport_detach(handle))
    }

    /// Advances one frame.
    public func tick() throws {
        try Self.check(d2o_session_tick(handle))
    }

    public func pointerMoved(x: Float, y: Float) throws {
        try Self.check(d2o_input_pointer_moved(handle, x, y))
    }

    public func pointerButton(_ button: PointerButton, pressed: Bool) throws {
        try Self.check(d2o_input_pointer_button(handle, button.rawValue, pressed ? 1 : 0))
    }

    public func scroll(dx: Float, dy: Float) throws {
        try Self.check(d2o_input_scroll(handle, dx, dy))
    }

    public func stats() throws -> EngineStats {
        var raw = D2OStats()
        try Self.check(d2o_session_stats(handle, &raw))
        return EngineStats(
            ticks: raw.ticks,
            objects: Int(raw.objects),
            tickMsP50: raw.tick_ms_p50,
            tickMsP95: raw.tick_ms_p95,
            tickMsMax: raw.tick_ms_max,
            viewportAttached: raw.viewport_attached != 0,
            viewportWidthPx: raw.viewport_width_px,
            viewportHeightPx: raw.viewport_height_px)
    }

    public func cameraState() throws -> CameraState {
        var raw = D2OCameraState()
        try Self.check(d2o_camera_state(handle, &raw))
        return CameraState(
            pivot: SIMD3(raw.pivot_x, raw.pivot_y, raw.pivot_z),
            yaw: raw.yaw,
            pitch: raw.pitch,
            distance: raw.distance)
    }

    /// The scene document as JSON (see `d2o_scene_snapshot_json`). Read it
    /// again only when `editorState().sceneRevision` changes.
    public func sceneSnapshotJSON() throws -> String {
        try Self.takeString { d2o_scene_snapshot_json(handle, $0) }
    }

    public func editorState() throws -> EditorState {
        var raw = D2OEditorState()
        try Self.check(d2o_editor_state(handle, &raw))
        return EditorState(
            sceneRevision: raw.scene_revision,
            selectionRevision: raw.selection_revision,
            modified: raw.modified != 0,
            canUndo: raw.can_undo != 0,
            canRedo: raw.can_redo != 0,
            tool: EditorTool(rawValue: raw.tool) ?? .select,
            space: EditorSpace(rawValue: raw.space) ?? .world,
            dragging: raw.dragging != 0,
            grid: raw.grid != 0,
            hoveredAxis: raw.hovered_axis == 0 ? nil : Int(raw.hovered_axis) - 1,
            play: PlayState(rawValue: raw.play) ?? .stopped,
            wantsPointer: raw.wants_pointer != 0,
            topView: raw.top_view != 0,
            snap: raw.snap != 0,
            showInterface: raw.show_interface != 0,
            wallCursor: raw.has_wall_cursor != 0 ? SIMD2(raw.wall_x, raw.wall_z) : nil,
            wallLength: raw.wall_length >= 0 ? raw.wall_length : nil)
    }

    /// Runs commands as one undoable step (see `d2o_scene_execute`). Returns
    /// the engine's answer as JSON. On failure the scene is unchanged.
    public func execute(requestJSON: String) throws -> String {
        try requestJSON.withCString { request in
            try Self.takeString { d2o_scene_execute(handle, request, $0) }
        }
    }

    /// The prefab an object is saved as, named after it (see `d2o_prefab_target`).
    public func prefabTarget(_ id: UUID) throws -> PrefabTarget {
        let json = try id.uuidString.withCString { text in
            try Self.takeString { d2o_prefab_target(handle, text, $0) }
        }
        return try JSONDecoder().decode(PrefabTarget.self, from: Data(json.utf8))
    }

    /// Saves an object and everything below it as the prefab named after it,
    /// replacing a prefab of that name.
    public func savePrefab(_ id: UUID) throws -> SavedPrefab {
        let json = try id.uuidString.withCString { text in
            try Self.takeString { d2o_prefab_save(handle, text, $0) }
        }
        return try JSONDecoder().decode(SavedPrefab.self, from: Data(json.utf8))
    }

    /// Adds a copy of a prefab (path under `assets`) where the camera looks.
    /// Answers like `execute`.
    public func addPrefab(path: String) throws -> String {
        try path.withCString { text in
            try Self.takeString { d2o_prefab_add(handle, text, $0) }
        }
    }

    /// Returns false when there was nothing to undo.
    public func undo() throws -> Bool {
        var done: UInt32 = 0
        try Self.check(d2o_scene_undo(handle, &done))
        return done != 0
    }

    public func redo() throws -> Bool {
        var done: UInt32 = 0
        try Self.check(d2o_scene_redo(handle, &done))
        return done != 0
    }

    /// Writes the scene to its file.
    public func save() throws {
        try Self.check(d2o_scene_save(handle))
    }

    /// Replaces the selection; the last id is the primary one.
    public func setSelection(_ ids: [UUID]) throws {
        let json = "[" + ids.map { "\"\($0.uuidString)\"" }.joined(separator: ",") + "]"
        try Self.check(json.withCString { d2o_selection_set(handle, $0) })
    }

    public func selection() throws -> [UUID] {
        let json = try Self.takeString { d2o_selection_json(handle, $0) }
        return (try? JSONDecoder().decode([UUID].self, from: Data(json.utf8))) ?? []
    }

    public func setTool(_ tool: EditorTool) throws {
        try Self.check(d2o_editor_set_tool(handle, tool.rawValue))
    }

    public func setSpace(_ space: EditorSpace) throws {
        try Self.check(d2o_editor_set_space(handle, space.rawValue))
    }

    public func setGrid(visible: Bool) throws {
        try Self.check(d2o_editor_set_grid(handle, visible ? 1 : 0))
    }

    /// Gizmo drags stop on quarter meters, quarter scale units and 15 degrees.
    public func setSnap(_ snap: Bool) throws {
        try Self.check(d2o_editor_set_snap(handle, snap ? 1 : 0))
    }

    /// Draws the game interface over the scene, as it looks when the game starts.
    public func setShowInterface(_ shown: Bool) throws {
        try Self.check(d2o_editor_set_show_interface(handle, shown ? 1 : 0))
    }

    /// Puts the selected objects on what is under them. Returns whether
    /// something moved.
    @discardableResult
    public func dropToGround() throws -> Bool {
        var moved: UInt32 = 0
        try Self.check(d2o_editor_drop_to_ground(handle, &moved))
        return moved != 0
    }

    /// Shows the scene from above without perspective, like a map; false for the 3D view.
    public func setTopView(_ top: Bool) throws {
        try Self.check(d2o_editor_set_top_view(handle, top ? 1 : 0))
    }

    /// The accent the user chose in macOS, sRGB from 0 to 1: the selection
    /// of the viewport is drawn in it.
    public func setAccentColor(red: Double, green: Double, blue: Double) throws {
        try Self.check(d2o_editor_set_accent_color(handle, Float(red), Float(green), Float(blue)))
    }

    /// Abandons the gizmo drag in progress, if any.
    public func cancelInteraction() throws {
        try Self.check(d2o_editor_cancel(handle))
    }

    public func focusSelection() throws {
        try Self.check(d2o_editor_focus_selection(handle))
    }

    /// Starts the game in a world of its own, from the scene as it is now.
    /// Throws, changing nothing, when the scene cannot be played.
    public func play() throws {
        try Self.check(d2o_play_start(handle))
    }

    /// Ends the game; the scene being edited is exactly as Play left it.
    public func stop() throws {
        try Self.check(d2o_play_stop(handle))
    }

    public func setPaused(_ paused: Bool) throws {
        try Self.check(d2o_play_set_paused(handle, paused ? 1 : 0))
    }

    /// A key went down or up while the game runs. `keyCode` is `NSEvent.keyCode`.
    public func gameKey(_ keyCode: UInt16, pressed: Bool) throws {
        try Self.check(d2o_game_key(handle, UInt32(keyCode), pressed ? 1 : 0))
    }

    /// Relative mouse movement in points, while the pointer is captured.
    public func gameMouseMotion(dx: Float, dy: Float) throws {
        try Self.check(d2o_game_mouse_motion(handle, dx, dy))
    }

    public func setPointerCaptured(_ captured: Bool) throws {
        try Self.check(d2o_game_set_pointer_captured(handle, captured ? 1 : 0))
    }

    /// The game lost the keyboard: releases every key and the pointer.
    public func releaseGameInput() throws {
        try Self.check(d2o_game_release_input(handle))
    }

    /// Values of the running game, by object id then component name, as JSON.
    /// The console of the game running, or of the last one until the next
    /// Play: the entries after number `after`, oldest first.
    public func consoleEntries(after: UInt64) throws -> [ConsoleEntry] {
        let json = try Self.takeString { d2o_play_console_json(handle, after, $0) }
        return try JSONDecoder().decode([ConsoleEntry].self, from: Data(json.utf8))
    }

    /// The names of the animations of a model, `path` under the project's
    /// `assets` folder.
    public func modelAnimations(path: String) throws -> [String] {
        let json = try path.withCString { text in
            try Self.takeString { d2o_model_animations_json(handle, text, $0) }
        }
        return try JSONDecoder().decode([String].self, from: Data(json.utf8))
    }

    /// What is wrong with the identities of the project's assets, in words.
    /// The folder is read again; nothing is repaired.
    public func assetProblems() throws -> [String] {
        let json = try Self.takeString { d2o_asset_problems_json(handle, $0) }
        return try JSONDecoder().decode([String].self, from: Data(json.utf8))
    }

    /// Renames or moves an asset (paths under `assets`) with its identity.
    /// The open scene and the prefabs that name it follow it.
    public func renameAsset(from: String, to: String) throws {
        try from.withCString { source in
            try to.withCString { target in try Self.check(d2o_asset_rename(handle, source, target)) }
        }
    }

    public func playValuesJSON() throws -> String {
        try Self.takeString { d2o_play_values_json(handle, $0) }
    }

    /// The engine's catalog of built-in components, as JSON. Needs no session.
    public static func catalogJSON() throws -> String {
        try takeString { d2o_catalog_json($0) }
    }

    /// What an exported game needs from a project folder, as JSON:
    /// `{"files": [...], "problems": [...]}` (ADR 0007). Needs no session.
    public static func projectClosureJSON(at project: URL) throws -> String {
        try project.path.withCString { path in try takeString { d2o_project_closure_json(path, $0) } }
    }

    /// Calls a function that hands out a string and frees it once copied.
    private static func takeString(_ call: (UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>) -> Int32) throws -> String {
        var text: UnsafeMutablePointer<CChar>?
        let status = call(&text)
        defer { d2o_string_free(text) }
        try check(status)
        return text.map { String(cString: $0) } ?? ""
    }

    /// Asks for a PNG of the viewport; the file is written after a later tick.
    public func requestScreenshot(to url: URL) throws {
        try Self.check(url.path.withCString { d2o_viewport_screenshot(handle, $0) })
    }

    private static func check(_ status: Int32) throws {
        guard status != Int32(D2O_OK.rawValue) else { return }
        throw EngineError(status: status, message: String(cString: d2o_last_error_message()))
    }
}

/// Where an object would be saved as a prefab.
public struct PrefabTarget: Decodable, Equatable, Sendable {
    /// Path under `assets`, such as `prefabs/Walker.prefab.json`.
    public let path: String
    public let exists: Bool
}

/// A prefab just written.
public struct SavedPrefab: Decodable, Equatable, Sendable {
    public let path: String
    /// References to objects outside the prefab that were emptied, as
    /// `Object › Component`.
    public let cleared: [String]
}

/// A line of the game's console: an event of a behavior, or a warning or
/// an error of the engine.
public struct ConsoleEntry: Decodable, Equatable, Identifiable, Sendable {
    public enum Level: String, Decodable, Sendable {
        case event, warning, error
    }

    /// Grows by one for each entry of a game, from 1.
    public let number: UInt64
    /// Seconds of game time.
    public let time: Float
    public let level: Level
    public let text: String

    public var id: UInt64 { number }

    public init(number: UInt64, time: Float, level: Level, text: String) {
        self.number = number
        self.time = time
        self.level = level
        self.text = text
    }
}
