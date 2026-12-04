/*
 * D2O Engine — C interface for D2O Studio.
 *
 * Rules that hold for every function:
 *  - Call everything from the main thread. Other threads get D2O_WRONG_THREAD.
 *  - Functions returning int32_t return a D2OStatus. On failure,
 *    d2o_last_error_message() describes it.
 *  - Strings are NUL-terminated UTF-8. Strings passed in are copied; the
 *    caller keeps ownership. Strings handed out through an out pointer
 *    belong to the caller, who frees them with d2o_string_free.
 *  - A Rust panic never crosses this boundary: it is reported as
 *    D2O_PANICKED and the session then only accepts d2o_session_destroy.
 *
 * Keep in sync with crates/engine-ffi/src/lib.rs; a Rust test checks it.
 */
#ifndef D2O_ENGINE_H
#define D2O_ENGINE_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Bumped on any incompatible change of this file. */
#define D2O_ABI_VERSION 14u

typedef enum D2OStatus {
    D2O_OK = 0,
    D2O_NULL_ARGUMENT = 1,
    D2O_INVALID_UTF8 = 2,
    D2O_INVALID_ARGUMENT = 3,
    D2O_ENGINE_ERROR = 4,
    D2O_PANICKED = 5,
    D2O_WRONG_THREAD = 6,
    D2O_SESSION_DEAD = 7
} D2OStatus;

typedef enum D2OPointerButton {
    D2O_POINTER_PRIMARY = 0,
    D2O_POINTER_SECONDARY = 1,
    D2O_POINTER_MIDDLE = 2
} D2OPointerButton;

/* Opaque. Created by d2o_session_create, freed by d2o_session_destroy. */
typedef struct D2OSession D2OSession;

/* Times cover d2o_session_tick as a whole, over the last 240 ticks. */
typedef struct D2OStats {
    uint64_t ticks;
    uint32_t objects;
    float tick_ms_p50;
    float tick_ms_p95;
    float tick_ms_max;
    uint32_t viewport_attached; /* 0 or 1 */
    uint32_t viewport_width_px;
    uint32_t viewport_height_px;
    uint32_t reserved; /* padding, always 0 */
} D2OStats;

typedef enum D2OTool {
    D2O_TOOL_SELECT = 0,
    D2O_TOOL_MOVE = 1,
    D2O_TOOL_ROTATE = 2,
    D2O_TOOL_SCALE = 3,
    D2O_TOOL_WALL = 4   /* drag on the ground to draw a wall */
} D2OTool;

/* Axes the move and rotate handles follow. Scale always follows the object. */
typedef enum D2OSpace {
    D2O_SPACE_WORLD = 0,
    D2O_SPACE_LOCAL = 1
} D2OSpace;

typedef enum D2OPlayState {
    D2O_PLAY_STOPPED = 0,
    D2O_PLAY_PLAYING = 1,
    D2O_PLAY_PAUSED = 2
} D2OPlayState;

/* Cheap to read after every tick: tells what to refresh. Flags are 0 or 1. */
typedef struct D2OEditorState {
    uint64_t scene_revision;     /* changes with the document, undo and redo included */
    uint64_t selection_revision; /* changes with the selection, clicks included */
    uint32_t modified;           /* the scene differs from its file */
    uint32_t can_undo;
    uint32_t can_redo;
    uint32_t tool;               /* D2OTool */
    uint32_t space;              /* D2OSpace */
    uint32_t dragging;           /* a gizmo handle is being dragged */
    uint32_t grid;
    uint32_t hovered_axis;       /* gizmo handle under the pointer: 0 none, 1 X, 2 Y, 3 Z */
    uint32_t play;               /* D2OPlayState */
    uint32_t wants_pointer;      /* the running game wants the pointer hidden and locked */
    uint32_t top_view;           /* the viewport shows the scene from above, like a map */
    uint32_t snap;               /* gizmo drags stop on round values */
    uint32_t show_interface;     /* the game interface is drawn over the scene */
    uint32_t has_wall_cursor;    /* the wall tool aims at the ground point wall_x, wall_z */
    float wall_x;                /* meters */
    float wall_z;
    float wall_length;           /* length of the wall being drawn in meters, -1 when none */
} D2OEditorState;

/* Editor camera: orbit around `pivot`, angles in radians, distance in meters. */
typedef struct D2OCameraState {
    float pivot_x;
    float pivot_y;
    float pivot_z;
    float yaw;
    float pitch;
    float distance;
} D2OCameraState;

uint32_t d2o_abi_version(void);

/* Message of the last failure on this thread. Never NULL. Valid until the
 * next d2o_* call on this thread; copy it if you keep it. */
const char *d2o_last_error_message(void);

/* Opens the project folder and loads its main scene. On success *out_session
 * receives a session the caller must destroy. */
int32_t d2o_session_create(const char *project_root, D2OSession **out_session);

/* Detaches the viewport if needed and frees the session. NULL is ignored. */
void d2o_session_destroy(D2OSession *session);

/* Starts drawing into an NSView. The engine does not retain the view: keep it
 * alive until d2o_viewport_detach or d2o_session_destroy has returned. Sizes
 * are in physical pixels; scale is the backing scale factor. */
int32_t d2o_viewport_attach(D2OSession *session, void *ns_view,
                            uint32_t width_px, uint32_t height_px, float scale);
int32_t d2o_viewport_resize(D2OSession *session,
                            uint32_t width_px, uint32_t height_px, float scale);
/* When this returns the engine no longer references the view. */
int32_t d2o_viewport_detach(D2OSession *session);

/* Advances one frame: simulation, then rendering if a viewport is attached. */
int32_t d2o_session_tick(D2OSession *session);

/* Pointer position in view points, origin at the top left. */
int32_t d2o_input_pointer_moved(D2OSession *session, float x, float y);
int32_t d2o_input_pointer_button(D2OSession *session, uint32_t button, uint32_t pressed);
/* Positive dy zooms in. */
int32_t d2o_input_scroll(D2OSession *session, float dx, float dy);

int32_t d2o_session_stats(D2OSession *session, D2OStats *out_stats);
int32_t d2o_camera_state(D2OSession *session, D2OCameraState *out_state);

int32_t d2o_editor_state(D2OSession *session, D2OEditorState *out_state);

/* The scene document as JSON:
 *   {"revision": n, "modified": bool, "undoLabel": text|null, "redoLabel": text|null,
 *    "project": {...}, "scene": {...}}
 * with the same shapes as project.json and the scene file. Read it once, then
 * again only when D2OEditorState.scene_revision changes. Free with d2o_string_free. */
int32_t d2o_scene_snapshot_json(D2OSession *session, char **out_json);
void d2o_string_free(char *text);

/* Runs commands as ONE undoable step:
 *   {"label": "Rename", "commands": [{"type": "rename", "id": "...", "name": "..."}]}
 * Command types: createObject, deleteObjects, duplicateObjects, rename,
 * setActive, reparent, setProperty, addComponent, removeComponent (fields in
 * crates/engine-core/src/commands.rs). All of them apply or none does: on
 * failure the scene is unchanged and the message says why.
 * On success *out_json receives {"revision": n, "created": [ids], "deleted": [ids]}
 * and what was created becomes the selection. Free with d2o_string_free. */
int32_t d2o_scene_execute(D2OSession *session, const char *request_json, char **out_json);

/* *out_done receives 1 when a step was undone or redone, 0 when there was none. */
int32_t d2o_scene_undo(D2OSession *session, uint32_t *out_done);
int32_t d2o_scene_redo(D2OSession *session, uint32_t *out_done);

/* Writes the scene to its file, replacing it in one step. */
int32_t d2o_scene_save(D2OSession *session);

/* Selection as a JSON list of object ids, the last one being the primary.
 * Ids that are not in the scene are ignored. */
int32_t d2o_selection_set(D2OSession *session, const char *ids_json);
int32_t d2o_selection_json(D2OSession *session, char **out_json);

int32_t d2o_editor_set_tool(D2OSession *session, uint32_t tool);
int32_t d2o_editor_set_space(D2OSession *session, uint32_t space);
int32_t d2o_editor_set_grid(D2OSession *session, uint32_t visible);
/* Gizmo drags stop on quarter meters, quarter scale units and 15 degrees. */
int32_t d2o_editor_set_snap(D2OSession *session, uint32_t snap);
/* Prefabs: an object and everything below it, saved as assets/prefabs/<name>.prefab.json.
 * target: {"path": "prefabs/Walker.prefab.json", "exists": true} for the object `id`.
 * save: writes it, replacing a prefab of that name; {"path": ..., "cleared": ["Walker › FollowTarget"]},
 *   the references to objects outside the prefab that were emptied.
 * add: adds a copy of the prefab at `path` (under assets) where the camera looks, as one undo step;
 *   answers like d2o_scene_execute. */
int32_t d2o_prefab_target(D2OSession *session, const char *id, char **out_json);
int32_t d2o_prefab_save(D2OSession *session, const char *id, char **out_json);
int32_t d2o_prefab_add(D2OSession *session, const char *path, char **out_json);
/* Console of the game running, or of the last one until the next Play: the entries after number
 * `after` (0 for all), oldest first. [{"number": 3, "time": 12.4, "level": "event", "text": "Game › Wave
 * Director › On Wave Started"}]; level is "event", "warning" or "error"; time in seconds of game time. */
int32_t d2o_play_console_json(D2OSession *session, uint64_t after, char **out_json);
/* The names of the animations of a glTF model, `path` under the project's assets: ["Idle", "Walk"].
 * An animation without a name is "Animation<n>", n from 0 in file order. */
int32_t d2o_model_animations_json(D2OSession *session, const char *path, char **out_json);
/* Renames or moves an asset (paths under assets/) with its identity. The open
 * scene and the prefabs that name it follow; the scene is then to be saved. */
int32_t d2o_asset_rename(D2OSession *session, const char *from, const char *to);
/* What is wrong with the identities of the project's assets, in words, after reading the folder
 * again: ["models/a.glb and models/b.glb share one identity: …"]. Nothing is repaired. */
int32_t d2o_asset_problems_json(D2OSession *session, char **out_json);
/* Puts the selected objects on what is under them (their Collider's lowest point, or else what they
 * draw), one undo step. out_moved (may be NULL): 1 when something moved. */
int32_t d2o_editor_drop_to_ground(D2OSession *session, uint32_t *out_moved);
/* Draws the game interface (UI Texts, crosshairs) over the scene, as it looks when the game starts. */
int32_t d2o_editor_set_show_interface(D2OSession *session, uint32_t shown);
/* Shows the scene from above without perspective, like a map; 0 for the 3D view. */
int32_t d2o_editor_set_top_view(D2OSession *session, uint32_t top);
/* The accent the user chose in macOS, sRGB components from 0 to 1. The
   selection of the viewport is drawn in it; games never see it. */
int32_t d2o_editor_set_accent_color(D2OSession *session, float red, float green, float blue);
/* Abandons the gizmo drag in progress, if any. */
int32_t d2o_editor_cancel(D2OSession *session);
/* Turns the editor camera to look at the selection. */
int32_t d2o_editor_focus_selection(D2OSession *session);

/* Play runs the game in a world of its own, made from a copy of the scene as
 * it is now, saved or not, and shows it in the viewport. The scene being
 * edited is never touched: Stop simply gives the viewport back. While the game
 * runs, d2o_scene_execute, undo and redo are refused.
 * d2o_play_start fails, changing nothing, when the scene has no active camera. */
int32_t d2o_play_start(D2OSession *session);
/* Does nothing when the game is not running. */
int32_t d2o_play_stop(D2OSession *session);
/* Freezes or resumes the simulation; the game keeps being drawn. */
int32_t d2o_play_set_paused(D2OSession *session, uint32_t paused);
/* Values of the running game, by object then component:
 *   {"<object id>": {"Transform": {"position": [x, y, z]}, "Score": {"value": 3}}}
 * "{}" when the game is not running. Free with d2o_string_free. */
int32_t d2o_play_values_json(D2OSession *session, char **out_json);

/* Input of the running game. These do nothing when the game is not running.
 *
 * mac_key is the macOS virtual key code (NSEvent.keyCode): a position on the
 * keyboard, not a letter. Send key down and key up once each, never the
 * repeats. Modifier keys (Shift, Control) come from flagsChanged. */
int32_t d2o_game_key(D2OSession *session, uint32_t mac_key, uint32_t pressed);
/* Relative mouse movement in points, sent while the pointer is captured. */
int32_t d2o_game_mouse_motion(D2OSession *session, float dx, float dy);
/* Tells the game the host hides the pointer and sends relative movement.
 * Until then the game ignores mouse movement. */
int32_t d2o_game_set_pointer_captured(D2OSession *session, uint32_t captured);
/* The game lost the keyboard: releases every key and the pointer. Call it
 * when the viewport loses the focus, on Escape, and before leaving. */
int32_t d2o_game_release_input(D2OSession *session);

/* Built-in components: {"version": 3, "components": [...]}, with defaults and
 * the description of every property. Needs no session. Free with d2o_string_free. */
int32_t d2o_catalog_json(char **out_json);

/* What an exported game needs from a project folder:
 * {"files": [paths relative to the project], "problems": [sentences]}.
 * The exporter copies these files only, and refuses while a problem is
 * listed. Needs no session. Free with d2o_string_free. */
int32_t d2o_project_closure_json(const char *project_path, char **out_json);

/* Writes a PNG of the viewport after one of the next ticks. */
int32_t d2o_viewport_screenshot(D2OSession *session, const char *png_path);

#ifdef __cplusplus
}
#endif

#endif /* D2O_ENGINE_H */
