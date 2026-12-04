//! C ABI of the engine for D2O Studio. All `unsafe` of the bridge lives here.
//!
//! The contract is written in `include/d2o_engine.h`. In short: main thread
//! only, status codes instead of exceptions, no panic crosses the boundary.

use std::cell::RefCell;
use std::ffi::{CStr, CString, c_char, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::ptr::NonNull;

use engine_editor_api::{
    EditorSession, PlayState, PointerButton, SceneCommand, Space, Tool, Uuid, ViewportInput,
    ViewportSize, catalog, export,
};
use serde::Deserialize;
use serde_json::json;

pub const D2O_ABI_VERSION: u32 = 14;

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum D2OStatus {
    Ok = 0,
    NullArgument = 1,
    InvalidUtf8 = 2,
    InvalidArgument = 3,
    EngineError = 4,
    Panicked = 5,
    WrongThread = 6,
    SessionDead = 7,
}

/// Opaque to C. `inner` is dropped for good after a panic.
pub struct D2OSession {
    inner: Option<EditorSession>,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct D2OStats {
    pub ticks: u64,
    pub objects: u32,
    pub tick_ms_p50: f32,
    pub tick_ms_p95: f32,
    pub tick_ms_max: f32,
    pub viewport_attached: u32,
    pub viewport_width_px: u32,
    pub viewport_height_px: u32,
    /// Explicit padding, always 0.
    pub reserved: u32,
}

/// Read after every tick: counters and flags that tell the host what to refresh.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct D2OEditorState {
    pub scene_revision: u64,
    pub selection_revision: u64,
    pub modified: u32,
    pub can_undo: u32,
    pub can_redo: u32,
    pub tool: u32,
    pub space: u32,
    pub dragging: u32,
    pub grid: u32,
    /// Handle under the pointer: 0 none, 1 X, 2 Y, 3 Z.
    pub hovered_axis: u32,
    /// 0 stopped, 1 playing, 2 paused.
    pub play: u32,
    /// 1 when the running game wants the pointer hidden and locked.
    pub wants_pointer: u32,
    /// 1 when the viewport shows the scene from above, like a map.
    pub top_view: u32,
    /// 1 when gizmo drags stop on round values.
    pub snap: u32,
    /// 1 when the game interface is drawn over the scene.
    pub show_interface: u32,
    /// 1 when the wall tool aims at a point of the ground: `wall_x`, `wall_z`.
    pub has_wall_cursor: u32,
    pub wall_x: f32,
    pub wall_z: f32,
    /// Length of the wall being drawn in meters, or -1 when none is.
    pub wall_length: f32,
}

/// `{"label": "Rename", "commands": [...]}`
#[derive(Deserialize)]
struct ExecuteRequest {
    label: String,
    commands: Vec<SceneCommand>,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct D2OCameraState {
    pub pivot_x: f32,
    pub pivot_y: f32,
    pub pivot_z: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}

thread_local! {
    static LAST_ERROR: RefCell<CString> = RefCell::new(CString::default());
}

fn fail(status: D2OStatus, message: impl Into<String>) -> i32 {
    let text = message.into().replace('\0', " ");
    LAST_ERROR.with(|slot| *slot.borrow_mut() = CString::new(text).unwrap_or_default());
    status as i32
}

fn succeed() -> i32 {
    LAST_ERROR.with(|slot| *slot.borrow_mut() = CString::default());
    D2OStatus::Ok as i32
}

#[cfg(target_os = "macos")]
fn on_main_thread() -> bool {
    unsafe extern "C" {
        safe fn pthread_main_np() -> std::ffi::c_int;
    }
    pthread_main_np() != 0
}

#[cfg(not(target_os = "macos"))]
fn on_main_thread() -> bool {
    true
}

fn panic_text(payload: Box<dyn std::any::Any + Send>) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".to_owned())
}

/// Reads a C string argument.
///
/// # Safety
/// `text` is null or points to a NUL-terminated string.
unsafe fn read_str<'a>(text: *const c_char, name: &str) -> Result<&'a str, i32> {
    if text.is_null() {
        return Err(fail(D2OStatus::NullArgument, format!("{name} is NULL")));
    }
    // SAFETY: checked non-null; NUL termination is the caller's contract.
    unsafe { CStr::from_ptr(text) }
        .to_str()
        .map_err(|_| fail(D2OStatus::InvalidUtf8, format!("{name} is not valid UTF-8")))
}

/// Runs `body` on a live session, turning errors and panics into status codes.
///
/// # Safety
/// `session` is null or a pointer returned by `d2o_session_create` and not yet destroyed.
unsafe fn with_session(
    session: *mut D2OSession,
    body: impl FnOnce(&mut EditorSession) -> Result<(), String>,
) -> i32 {
    if !on_main_thread() {
        return fail(
            D2OStatus::WrongThread,
            "call the engine from the main thread",
        );
    }
    // SAFETY: see the function contract.
    let Some(session) = (unsafe { session.as_mut() }) else {
        return fail(D2OStatus::NullArgument, "session is NULL");
    };
    let Some(inner) = session.inner.as_mut() else {
        return fail(
            D2OStatus::SessionDead,
            "the session stopped after an internal error; destroy it and create a new one",
        );
    };
    match catch_unwind(AssertUnwindSafe(|| body(inner))) {
        Ok(Ok(())) => succeed(),
        Ok(Err(message)) => fail(D2OStatus::EngineError, message),
        Err(payload) => {
            // The world may be half updated: never touch it again. Leaking it is
            // safer than running destructors on inconsistent state.
            std::mem::forget(session.inner.take());
            fail(
                D2OStatus::Panicked,
                format!("internal engine error: {}", panic_text(payload)),
            )
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn d2o_abi_version() -> u32 {
    D2O_ABI_VERSION
}

#[unsafe(no_mangle)]
pub extern "C" fn d2o_last_error_message() -> *const c_char {
    LAST_ERROR.with(|slot| slot.borrow().as_ptr())
}

/// # Safety
/// `project_root` is null or a NUL-terminated string; `out_session` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_session_create(
    project_root: *const c_char,
    out_session: *mut *mut D2OSession,
) -> i32 {
    if out_session.is_null() {
        return fail(D2OStatus::NullArgument, "out_session is NULL");
    }
    // SAFETY: checked non-null and writable per contract.
    unsafe { out_session.write(std::ptr::null_mut()) };
    if !on_main_thread() {
        return fail(
            D2OStatus::WrongThread,
            "call the engine from the main thread",
        );
    }
    // SAFETY: forwarded contract.
    let root = match unsafe { read_str(project_root, "project_root") } {
        Ok(root) => root,
        Err(status) => return status,
    };
    match catch_unwind(|| EditorSession::new(Path::new(root))) {
        Ok(Ok(session)) => {
            let boxed = Box::new(D2OSession {
                inner: Some(session),
            });
            // SAFETY: checked non-null and writable per contract.
            unsafe { out_session.write(Box::into_raw(boxed)) };
            succeed()
        }
        Ok(Err(message)) => fail(D2OStatus::EngineError, message),
        Err(payload) => fail(
            D2OStatus::Panicked,
            format!("internal engine error: {}", panic_text(payload)),
        ),
    }
}

/// # Safety
/// `session` is null or a pointer from `d2o_session_create`, not used again afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_session_destroy(session: *mut D2OSession) {
    if session.is_null() || !on_main_thread() {
        return;
    }
    // SAFETY: ownership comes back from the pointer handed out by create.
    let mut session = unsafe { Box::from_raw(session) };
    if let Some(mut inner) = session.inner.take()
        && catch_unwind(AssertUnwindSafe(|| {
            inner.detach_viewport();
            drop(inner);
        }))
        .is_err()
    {
        fail(D2OStatus::Panicked, "internal engine error while closing");
    }
}

/// # Safety
/// `session` as in [`with_session`]; `ns_view` is null or a live `NSView`
/// kept alive until detach returns.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_viewport_attach(
    session: *mut D2OSession,
    ns_view: *mut c_void,
    width_px: u32,
    height_px: u32,
    scale: f32,
) -> i32 {
    let Some(ns_view) = NonNull::new(ns_view) else {
        return fail(D2OStatus::NullArgument, "ns_view is NULL");
    };
    let size = ViewportSize {
        width_px,
        height_px,
        scale,
    };
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            // SAFETY: the caller guarantees a live NSView on the main thread.
            session.attach_viewport(ns_view, size)
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_viewport_resize(
    session: *mut D2OSession,
    width_px: u32,
    height_px: u32,
    scale: f32,
) -> i32 {
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.resize_viewport(ViewportSize {
                width_px,
                height_px,
                scale,
            })
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_viewport_detach(session: *mut D2OSession) -> i32 {
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.detach_viewport();
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_session_tick(session: *mut D2OSession) -> i32 {
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.tick();
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_input_pointer_moved(session: *mut D2OSession, x: f32, y: f32) -> i32 {
    if !(x.is_finite() && y.is_finite()) {
        return fail(
            D2OStatus::InvalidArgument,
            "pointer position must be finite",
        );
    }
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.push_input(ViewportInput::PointerMoved { x, y });
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_input_pointer_button(
    session: *mut D2OSession,
    button: u32,
    pressed: u32,
) -> i32 {
    let button = match button {
        0 => PointerButton::Primary,
        1 => PointerButton::Secondary,
        2 => PointerButton::Middle,
        other => {
            return fail(
                D2OStatus::InvalidArgument,
                format!("unknown pointer button {other}"),
            );
        }
    };
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.push_input(ViewportInput::PointerButton {
                button,
                pressed: pressed != 0,
            });
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_input_scroll(session: *mut D2OSession, dx: f32, dy: f32) -> i32 {
    if !(dx.is_finite() && dy.is_finite()) {
        return fail(D2OStatus::InvalidArgument, "scroll amount must be finite");
    }
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.push_input(ViewportInput::Scroll { dx, dy });
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`]; `out_stats` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_session_stats(
    session: *mut D2OSession,
    out_stats: *mut D2OStats,
) -> i32 {
    if out_stats.is_null() {
        return fail(D2OStatus::NullArgument, "out_stats is NULL");
    }
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            let stats = session.stats();
            // SAFETY: checked non-null and writable per contract.
            out_stats.write(D2OStats {
                ticks: stats.ticks,
                objects: stats.objects,
                tick_ms_p50: stats.tick_ms_p50,
                tick_ms_p95: stats.tick_ms_p95,
                tick_ms_max: stats.tick_ms_max,
                viewport_attached: u32::from(stats.viewport_attached),
                viewport_width_px: stats.viewport_width_px,
                viewport_height_px: stats.viewport_height_px,
                reserved: 0,
            });
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`]; `out_json` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_scene_snapshot_json(
    session: *mut D2OSession,
    out_json: *mut *mut c_char,
) -> i32 {
    if out_json.is_null() {
        return fail(D2OStatus::NullArgument, "out_json is NULL");
    }
    // SAFETY: checked non-null and writable per contract.
    unsafe { out_json.write(std::ptr::null_mut()) };
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            let json = session.scene_snapshot_json()?;
            let text = CString::new(json).map_err(|_| "the scene contains a NUL character")?;
            // SAFETY: checked non-null and writable per contract.
            out_json.write(text.into_raw());
            Ok(())
        })
    }
}

/// Hands a string to the caller, who frees it with `d2o_string_free`.
///
/// # Safety
/// `out` is non-null and writable.
unsafe fn give_string(out: *mut *mut c_char, text: String) -> Result<(), String> {
    let text = CString::new(text).map_err(|_| "the text contains a NUL character")?;
    // SAFETY: per contract.
    unsafe { out.write(text.into_raw()) };
    Ok(())
}

/// # Safety
/// `session` as in [`with_session`]; `out_state` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_editor_state(
    session: *mut D2OSession,
    out_state: *mut D2OEditorState,
) -> i32 {
    if out_state.is_null() {
        return fail(D2OStatus::NullArgument, "out_state is NULL");
    }
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            let state = session.state();
            // SAFETY: checked non-null and writable per contract.
            out_state.write(D2OEditorState {
                scene_revision: state.scene_revision,
                selection_revision: state.selection_revision,
                modified: u32::from(state.modified),
                can_undo: u32::from(state.can_undo),
                can_redo: u32::from(state.can_redo),
                tool: state.tool as u32,
                space: state.space as u32,
                dragging: u32::from(state.dragging),
                grid: u32::from(state.grid),
                hovered_axis: state.hovered_axis.map_or(0, |axis| u32::from(axis) + 1),
                play: match state.play {
                    PlayState::Stopped => 0,
                    PlayState::Playing => 1,
                    PlayState::Paused => 2,
                },
                wants_pointer: u32::from(state.wants_pointer),
                top_view: u32::from(state.top_view),
                snap: u32::from(state.snap),
                show_interface: u32::from(state.show_interface),
                has_wall_cursor: u32::from(state.wall_cursor.is_some()),
                wall_x: state.wall_cursor.map_or(0.0, |point| point[0]),
                wall_z: state.wall_cursor.map_or(0.0, |point| point[1]),
                wall_length: state.wall_length.unwrap_or(-1.0),
            });
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`]; `request_json` is null or a
/// NUL-terminated string; `out_json` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_scene_execute(
    session: *mut D2OSession,
    request_json: *const c_char,
    out_json: *mut *mut c_char,
) -> i32 {
    if out_json.is_null() {
        return fail(D2OStatus::NullArgument, "out_json is NULL");
    }
    // SAFETY: checked non-null and writable per contract.
    unsafe { out_json.write(std::ptr::null_mut()) };
    // SAFETY: forwarded contract.
    let text = match unsafe { read_str(request_json, "request_json") } {
        Ok(text) => text,
        Err(status) => return status,
    };
    let request: ExecuteRequest = match serde_json::from_str(text) {
        Ok(request) => request,
        Err(error) => {
            return fail(
                D2OStatus::InvalidArgument,
                format!("the request is not understood: {error}"),
            );
        }
    };
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            let outcome = session.execute(&request.label, &request.commands)?;
            let result = json!({
                "revision": session.state().scene_revision,
                "created": outcome.created,
                "deleted": outcome.deleted,
            });
            // SAFETY: checked non-null and writable per contract.
            give_string(out_json, result.to_string())
        })
    }
}

/// Reads an object id given as text.
///
/// # Safety
/// `id` as in [`read_str`].
unsafe fn read_id(id: *const c_char) -> Result<Uuid, i32> {
    // SAFETY: forwarded contract.
    let text = unsafe { read_str(id, "id") }?;
    Uuid::parse_str(text).map_err(|_| {
        fail(
            D2OStatus::InvalidArgument,
            format!("{text} is not an object id"),
        )
    })
}

/// # Safety
/// `session` as in [`with_session`]; `id` a NUL-terminated string;
/// `out_json` writable, released with `d2o_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_prefab_target(
    session: *mut D2OSession,
    id: *const c_char,
    out_json: *mut *mut c_char,
) -> i32 {
    if out_json.is_null() {
        return fail(D2OStatus::NullArgument, "out_json is NULL");
    }
    // SAFETY: checked non-null and writable per contract.
    unsafe { out_json.write(std::ptr::null_mut()) };
    // SAFETY: forwarded contract.
    let id = match unsafe { read_id(id) } {
        Ok(id) => id,
        Err(status) => return status,
    };
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            let (path, exists) = session.prefab_target(id)?;
            // SAFETY: checked non-null and writable per contract.
            give_string(
                out_json,
                json!({"path": path, "exists": exists}).to_string(),
            )
        })
    }
}

/// # Safety
/// As [`d2o_prefab_target`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_prefab_save(
    session: *mut D2OSession,
    id: *const c_char,
    out_json: *mut *mut c_char,
) -> i32 {
    if out_json.is_null() {
        return fail(D2OStatus::NullArgument, "out_json is NULL");
    }
    // SAFETY: checked non-null and writable per contract.
    unsafe { out_json.write(std::ptr::null_mut()) };
    // SAFETY: forwarded contract.
    let id = match unsafe { read_id(id) } {
        Ok(id) => id,
        Err(status) => return status,
    };
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            let (path, cleared) = session.save_prefab(id)?;
            // SAFETY: checked non-null and writable per contract.
            give_string(
                out_json,
                json!({"path": path, "cleared": cleared}).to_string(),
            )
        })
    }
}

/// # Safety
/// `session` as in [`with_session`]; `path` a NUL-terminated string;
/// `out_json` writable, released with `d2o_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_prefab_add(
    session: *mut D2OSession,
    path: *const c_char,
    out_json: *mut *mut c_char,
) -> i32 {
    if out_json.is_null() {
        return fail(D2OStatus::NullArgument, "out_json is NULL");
    }
    // SAFETY: checked non-null and writable per contract.
    unsafe { out_json.write(std::ptr::null_mut()) };
    // SAFETY: forwarded contract.
    let path = match unsafe { read_str(path, "path") } {
        Ok(path) => path,
        Err(status) => return status,
    };
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            let outcome = session.add_prefab(path)?;
            let result = json!({
                "revision": session.state().scene_revision,
                "created": outcome.created,
                "deleted": outcome.deleted,
            });
            // SAFETY: checked non-null and writable per contract.
            give_string(out_json, result.to_string())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`]; `out_json` writable, released with
/// `d2o_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_play_console_json(
    session: *mut D2OSession,
    after: u64,
    out_json: *mut *mut c_char,
) -> i32 {
    if out_json.is_null() {
        return fail(D2OStatus::NullArgument, "out_json is NULL");
    }
    // SAFETY: checked non-null and writable per contract.
    unsafe { out_json.write(std::ptr::null_mut()) };
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            let entries: Vec<serde_json::Value> = session
                .console_after(after)
                .iter()
                .map(|entry| {
                    json!({
                        "number": entry.number,
                        "time": entry.time,
                        "level": entry.level.key(),
                        "text": entry.text,
                    })
                })
                .collect();
            // SAFETY: checked non-null and writable per contract.
            give_string(out_json, serde_json::Value::Array(entries).to_string())
        })
    }
}

/// Renames or moves an asset of the open project with its identity.
///
/// # Safety
/// `session` as in [`with_session`]; `from` and `to` NUL-terminated strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_asset_rename(
    session: *mut D2OSession,
    from: *const c_char,
    to: *const c_char,
) -> i32 {
    // SAFETY: forwarded contract.
    let (from, to) = match unsafe { (read_str(from, "from"), read_str(to, "to")) } {
        (Ok(from), Ok(to)) => (from, to),
        (Err(status), _) | (_, Err(status)) => return status,
    };
    // SAFETY: forwarded contract.
    unsafe { with_session(session, |session| session.rename_asset(from, to)) }
}

/// # Safety
/// `session` as in [`with_session`]; `out_json` writable, released with
/// `d2o_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_asset_problems_json(
    session: *mut D2OSession,
    out_json: *mut *mut c_char,
) -> i32 {
    if out_json.is_null() {
        return fail(D2OStatus::NullArgument, "out_json is NULL");
    }
    // SAFETY: checked non-null and writable per contract.
    unsafe { out_json.write(std::ptr::null_mut()) };
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            let problems = session.asset_problems();
            // SAFETY: checked non-null and writable per contract.
            give_string(out_json, json!(problems).to_string())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`]; `path` a NUL-terminated string;
/// `out_json` writable, released with `d2o_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_model_animations_json(
    session: *mut D2OSession,
    path: *const c_char,
    out_json: *mut *mut c_char,
) -> i32 {
    if out_json.is_null() {
        return fail(D2OStatus::NullArgument, "out_json is NULL");
    }
    // SAFETY: checked non-null and writable per contract.
    unsafe { out_json.write(std::ptr::null_mut()) };
    // SAFETY: forwarded contract.
    let path = match unsafe { read_str(path, "path") } {
        Ok(path) => path,
        Err(status) => return status,
    };
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            let names = session.model_animations(path)?;
            // SAFETY: checked non-null and writable per contract.
            give_string(out_json, json!(names).to_string())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`]; `out_moved` null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_editor_drop_to_ground(
    session: *mut D2OSession,
    out_moved: *mut u32,
) -> i32 {
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            let moved = session.drop_to_ground()?;
            if !out_moved.is_null() {
                // SAFETY: checked non-null and writable per contract.
                out_moved.write(u32::from(moved));
            }
            Ok(())
        })
    }
}

/// Shared body of undo and redo.
///
/// # Safety
/// As [`d2o_scene_undo`].
unsafe fn step_history(
    session: *mut D2OSession,
    out_done: *mut u32,
    step: impl FnOnce(&mut EditorSession) -> Option<String>,
) -> i32 {
    if out_done.is_null() {
        return fail(D2OStatus::NullArgument, "out_done is NULL");
    }
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            let done = step(session).is_some();
            // SAFETY: checked non-null and writable per contract.
            out_done.write(u32::from(done));
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`]; `out_done` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_scene_undo(session: *mut D2OSession, out_done: *mut u32) -> i32 {
    // SAFETY: forwarded contract.
    unsafe { step_history(session, out_done, EditorSession::undo) }
}

/// # Safety
/// `session` as in [`with_session`]; `out_done` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_scene_redo(session: *mut D2OSession, out_done: *mut u32) -> i32 {
    // SAFETY: forwarded contract.
    unsafe { step_history(session, out_done, EditorSession::redo) }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_scene_save(session: *mut D2OSession) -> i32 {
    // SAFETY: forwarded contract.
    unsafe { with_session(session, EditorSession::save) }
}

/// # Safety
/// `session` as in [`with_session`]; `ids_json` is null or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_selection_set(
    session: *mut D2OSession,
    ids_json: *const c_char,
) -> i32 {
    // SAFETY: forwarded contract.
    let text = match unsafe { read_str(ids_json, "ids_json") } {
        Ok(text) => text,
        Err(status) => return status,
    };
    let ids: Vec<Uuid> = match serde_json::from_str(text) {
        Ok(ids) => ids,
        Err(error) => {
            return fail(
                D2OStatus::InvalidArgument,
                format!("the selection is not a list of ids: {error}"),
            );
        }
    };
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.set_selection(&ids);
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`]; `out_json` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_selection_json(
    session: *mut D2OSession,
    out_json: *mut *mut c_char,
) -> i32 {
    if out_json.is_null() {
        return fail(D2OStatus::NullArgument, "out_json is NULL");
    }
    // SAFETY: checked non-null and writable per contract.
    unsafe { out_json.write(std::ptr::null_mut()) };
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            // SAFETY: checked non-null and writable per contract.
            give_string(out_json, json!(session.selection()).to_string())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_editor_set_tool(session: *mut D2OSession, tool: u32) -> i32 {
    let tool = match tool {
        0 => Tool::Select,
        1 => Tool::Move,
        2 => Tool::Rotate,
        3 => Tool::Scale,
        4 => Tool::Wall,
        other => return fail(D2OStatus::InvalidArgument, format!("unknown tool {other}")),
    };
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.set_tool(tool);
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_editor_set_space(session: *mut D2OSession, space: u32) -> i32 {
    let space = match space {
        0 => Space::World,
        1 => Space::Local,
        other => return fail(D2OStatus::InvalidArgument, format!("unknown space {other}")),
    };
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.set_space(space);
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_editor_set_grid(session: *mut D2OSession, visible: u32) -> i32 {
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.set_grid(visible != 0);
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_editor_set_snap(session: *mut D2OSession, snap: u32) -> i32 {
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.set_snap(snap != 0);
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_editor_set_show_interface(
    session: *mut D2OSession,
    shown: u32,
) -> i32 {
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.set_show_interface(shown != 0);
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_editor_set_top_view(session: *mut D2OSession, top: u32) -> i32 {
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.set_top_view(top != 0);
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_editor_set_accent_color(
    session: *mut D2OSession,
    red: f32,
    green: f32,
    blue: f32,
) -> i32 {
    if ![red, green, blue]
        .iter()
        .all(|c| c.is_finite() && (0.0..=1.0).contains(c))
    {
        return fail(
            D2OStatus::InvalidArgument,
            "accent color components must be between 0 and 1",
        );
    }
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.set_accent_color(red, green, blue);
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_editor_cancel(session: *mut D2OSession) -> i32 {
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.cancel_interaction();
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_editor_focus_selection(session: *mut D2OSession) -> i32 {
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.focus_selection();
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_play_start(session: *mut D2OSession) -> i32 {
    // SAFETY: forwarded contract.
    unsafe { with_session(session, EditorSession::play) }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_play_stop(session: *mut D2OSession) -> i32 {
    // SAFETY: forwarded contract.
    unsafe { with_session(session, EditorSession::stop) }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_play_set_paused(session: *mut D2OSession, paused: u32) -> i32 {
    // SAFETY: forwarded contract.
    unsafe { with_session(session, |session| session.set_paused(paused != 0)) }
}

/// # Safety
/// `session` as in [`with_session`]; `out_json` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_play_values_json(
    session: *mut D2OSession,
    out_json: *mut *mut c_char,
) -> i32 {
    if out_json.is_null() {
        return fail(D2OStatus::NullArgument, "out_json is NULL");
    }
    // SAFETY: checked non-null and writable per contract.
    unsafe { out_json.write(std::ptr::null_mut()) };
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            // SAFETY: checked non-null and writable per contract.
            give_string(out_json, session.live_values_json())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_game_key(session: *mut D2OSession, mac_key: u32, pressed: u32) -> i32 {
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            // Codes above 16 bits do not exist: they are ignored like any unknown key.
            if let Ok(key) = u16::try_from(mac_key) {
                session.game_key(key, pressed != 0);
            }
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_game_mouse_motion(session: *mut D2OSession, dx: f32, dy: f32) -> i32 {
    if !(dx.is_finite() && dy.is_finite()) {
        return fail(D2OStatus::InvalidArgument, "mouse movement must be finite");
    }
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.game_mouse_motion(dx, dy);
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_game_set_pointer_captured(
    session: *mut D2OSession,
    captured: u32,
) -> i32 {
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.set_pointer_captured(captured != 0);
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_game_release_input(session: *mut D2OSession) -> i32 {
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.release_game_input();
            Ok(())
        })
    }
}

/// The catalog of built-in components. Needs no session and no thread.
///
/// # Safety
/// `out_json` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_catalog_json(out_json: *mut *mut c_char) -> i32 {
    if out_json.is_null() {
        return fail(D2OStatus::NullArgument, "out_json is NULL");
    }
    // SAFETY: checked non-null and writable per contract.
    match unsafe { give_string(out_json, catalog::to_json()) } {
        Ok(()) => succeed(),
        Err(message) => fail(D2OStatus::EngineError, message),
    }
}

/// What an exported game needs from a project folder (ADR 0007):
/// `{"files": [...], "problems": [...]}`. Needs no session and no thread.
///
/// # Safety
/// `project_path` a NUL-terminated string; `out_json` null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_project_closure_json(
    project_path: *const c_char,
    out_json: *mut *mut c_char,
) -> i32 {
    if out_json.is_null() {
        return fail(D2OStatus::NullArgument, "out_json is NULL");
    }
    // SAFETY: checked non-null and writable per contract.
    unsafe { out_json.write(std::ptr::null_mut()) };
    // SAFETY: forwarded contract.
    let path = match unsafe { read_str(project_path, "project_path") } {
        Ok(path) => path,
        Err(status) => return status,
    };
    let closure = match catch_unwind(|| export::closure(Path::new(path))) {
        Ok(closure) => closure,
        Err(_) => return fail(D2OStatus::Panicked, "the closure panicked"),
    };
    // SAFETY: checked non-null and writable per contract.
    match unsafe { give_string(out_json, json!(closure).to_string()) } {
        Ok(()) => succeed(),
        Err(message) => fail(D2OStatus::EngineError, message),
    }
}

/// Frees a string returned by the engine. NULL is ignored.
///
/// # Safety
/// `text` is null or a pointer returned through an `out_json` argument, freed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_string_free(text: *mut c_char) {
    if !text.is_null() {
        // SAFETY: the pointer comes from `CString::into_raw` per contract.
        drop(unsafe { CString::from_raw(text) });
    }
}

/// # Safety
/// `session` as in [`with_session`]; `out_state` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_camera_state(
    session: *mut D2OSession,
    out_state: *mut D2OCameraState,
) -> i32 {
    if out_state.is_null() {
        return fail(D2OStatus::NullArgument, "out_state is NULL");
    }
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            let camera = session
                .orbit_camera()
                .ok_or("the editor camera is missing")?;
            // SAFETY: checked non-null and writable per contract.
            out_state.write(D2OCameraState {
                pivot_x: camera.pivot.x,
                pivot_y: camera.pivot.y,
                pivot_z: camera.pivot.z,
                yaw: camera.yaw,
                pitch: camera.pitch,
                distance: camera.distance,
            });
            Ok(())
        })
    }
}

/// # Safety
/// `session` as in [`with_session`]; `png_path` is null or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d2o_viewport_screenshot(
    session: *mut D2OSession,
    png_path: *const c_char,
) -> i32 {
    // SAFETY: forwarded contract.
    let path = match unsafe { read_str(png_path, "png_path") } {
        Ok(path) => path,
        Err(status) => return status,
    };
    // SAFETY: forwarded contract.
    unsafe {
        with_session(session, |session| {
            session.request_screenshot(Path::new(path))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = include_str!("../include/d2o_engine.h");

    fn last_error() -> String {
        // SAFETY: the pointer is valid until the next call on this thread.
        unsafe { CStr::from_ptr(d2o_last_error_message()) }
            .to_string_lossy()
            .into_owned()
    }

    #[test]
    fn header_declares_every_exported_function() {
        for name in [
            "d2o_abi_version",
            "d2o_last_error_message",
            "d2o_session_create",
            "d2o_session_destroy",
            "d2o_viewport_attach",
            "d2o_viewport_resize",
            "d2o_viewport_detach",
            "d2o_session_tick",
            "d2o_input_pointer_moved",
            "d2o_input_pointer_button",
            "d2o_input_scroll",
            "d2o_session_stats",
            "d2o_camera_state",
            "d2o_viewport_screenshot",
            "d2o_scene_snapshot_json",
            "d2o_string_free",
            "d2o_editor_state",
            "d2o_scene_execute",
            "d2o_scene_undo",
            "d2o_scene_redo",
            "d2o_scene_save",
            "d2o_selection_set",
            "d2o_selection_json",
            "d2o_editor_set_tool",
            "d2o_editor_set_space",
            "d2o_editor_set_grid",
            "d2o_editor_set_snap",
            "d2o_editor_set_show_interface",
            "d2o_prefab_target",
            "d2o_prefab_save",
            "d2o_prefab_add",
            "d2o_play_console_json",
            "d2o_model_animations_json",
            "d2o_asset_rename",
            "d2o_asset_problems_json",
            "d2o_editor_drop_to_ground",
            "d2o_editor_set_top_view",
            "d2o_editor_set_accent_color",
            "d2o_editor_cancel",
            "d2o_editor_focus_selection",
            "d2o_catalog_json",
            "d2o_project_closure_json",
            "d2o_play_start",
            "d2o_play_stop",
            "d2o_play_set_paused",
            "d2o_play_values_json",
            "d2o_game_key",
            "d2o_game_mouse_motion",
            "d2o_game_set_pointer_captured",
            "d2o_game_release_input",
        ] {
            assert!(
                HEADER.contains(&format!("{name}(")),
                "{name} is missing from the header"
            );
        }
        // Every function exported by this file must be in the list above.
        let exported = include_str!("lib.rs")
            .matches("extern \"C\" fn d2o_")
            .count();
        assert_eq!(exported, 50, "update the header and this test together");
    }

    #[test]
    fn header_matches_version_and_status_codes() {
        assert!(HEADER.contains(&format!("#define D2O_ABI_VERSION {D2O_ABI_VERSION}u")));
        for (name, value) in [
            ("D2O_OK", D2OStatus::Ok),
            ("D2O_NULL_ARGUMENT", D2OStatus::NullArgument),
            ("D2O_INVALID_UTF8", D2OStatus::InvalidUtf8),
            ("D2O_INVALID_ARGUMENT", D2OStatus::InvalidArgument),
            ("D2O_ENGINE_ERROR", D2OStatus::EngineError),
            ("D2O_PANICKED", D2OStatus::Panicked),
            ("D2O_WRONG_THREAD", D2OStatus::WrongThread),
            ("D2O_SESSION_DEAD", D2OStatus::SessionDead),
        ] {
            assert!(
                HEADER.contains(&format!("{name} = {}", value as i32)),
                "{name} differs from the header"
            );
        }
        assert_eq!(std::mem::size_of::<D2OStats>(), 40);
        assert_eq!(std::mem::size_of::<D2OEditorState>(), 88);
        assert_eq!(std::mem::size_of::<D2OCameraState>(), 24);
    }

    #[test]
    fn null_arguments_are_reported_not_dereferenced() {
        // SAFETY: null pointers are part of the tested contract.
        unsafe {
            assert_eq!(
                d2o_session_create(c"/tmp".as_ptr(), std::ptr::null_mut()),
                D2OStatus::NullArgument as i32
            );
            assert_eq!(last_error(), "out_session is NULL");
            d2o_session_destroy(std::ptr::null_mut());
            assert_eq!(
                d2o_viewport_attach(std::ptr::null_mut(), std::ptr::null_mut(), 1, 1, 1.0),
                D2OStatus::NullArgument as i32
            );
            assert_eq!(
                d2o_session_stats(std::ptr::null_mut(), std::ptr::null_mut()),
                D2OStatus::NullArgument as i32
            );
            assert_eq!(
                d2o_input_pointer_button(std::ptr::null_mut(), 9, 1),
                D2OStatus::InvalidArgument as i32
            );
            assert_eq!(
                d2o_scene_snapshot_json(std::ptr::null_mut(), std::ptr::null_mut()),
                D2OStatus::NullArgument as i32
            );
            d2o_string_free(std::ptr::null_mut());
            assert_eq!(
                d2o_input_scroll(std::ptr::null_mut(), f32::NAN, 0.0),
                D2OStatus::InvalidArgument as i32
            );
        }
    }

    #[test]
    fn engine_calls_off_the_main_thread_are_refused() {
        // The test harness runs tests on worker threads.
        let mut session = std::ptr::null_mut();
        // SAFETY: valid arguments; the call must refuse before using them.
        let status = unsafe { d2o_session_create(c"/tmp".as_ptr(), &mut session) };
        if cfg!(target_os = "macos") {
            assert_eq!(status, D2OStatus::WrongThread as i32);
            assert!(session.is_null());
            assert_eq!(last_error(), "call the engine from the main thread");
        }
    }

    #[test]
    fn catalog_is_available_without_a_session() {
        let mut text = std::ptr::null_mut();
        // SAFETY: valid out pointer; the string is freed below.
        unsafe {
            assert_eq!(d2o_catalog_json(&mut text), D2OStatus::Ok as i32);
            let json = CStr::from_ptr(text).to_str().unwrap().to_owned();
            d2o_string_free(text);
            assert!(json.contains("\"Transform\""), "{json}");
            assert_eq!(
                d2o_catalog_json(std::ptr::null_mut()),
                D2OStatus::NullArgument as i32
            );
        }
    }

    #[test]
    fn malformed_requests_are_refused_before_the_session_is_used() {
        let mut out = std::ptr::null_mut();
        // SAFETY: null session is part of the tested contract; arguments are valid.
        unsafe {
            assert_eq!(
                d2o_scene_execute(std::ptr::null_mut(), c"{ nope".as_ptr(), &mut out),
                D2OStatus::InvalidArgument as i32
            );
            assert!(last_error().contains("not understood"), "{}", last_error());
            assert!(out.is_null());
            assert_eq!(
                d2o_scene_execute(std::ptr::null_mut(), c"{}".as_ptr(), std::ptr::null_mut()),
                D2OStatus::NullArgument as i32
            );
            assert_eq!(
                d2o_selection_set(std::ptr::null_mut(), c"[\"not-an-id\"]".as_ptr()),
                D2OStatus::InvalidArgument as i32
            );
            assert_eq!(
                d2o_editor_set_tool(std::ptr::null_mut(), 9),
                D2OStatus::InvalidArgument as i32
            );
            assert_eq!(
                d2o_editor_set_space(std::ptr::null_mut(), 2),
                D2OStatus::InvalidArgument as i32
            );
            assert_eq!(
                d2o_scene_undo(std::ptr::null_mut(), std::ptr::null_mut()),
                D2OStatus::NullArgument as i32
            );
        }
    }
}
