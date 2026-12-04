//! Safe Rust API used by D2O Studio to drive the engine.
//!
//! The session owns a Bevy app with no window system of its own. The host
//! application gives it a native view to draw into and calls [`EditorSession::tick`]
//! once per display refresh, on the main thread. Nothing here knows about
//! Swift or AppKit beyond the opaque view pointer.

mod camera;
mod session;
mod tools;
mod viewport;

pub use camera::OrbitCamera;
pub use engine_core::commands::{Outcome, SceneCommand};
pub use engine_core::{Uuid, catalog, export};
pub use session::{EditorSession, EditorState, PlayState, SessionStats, key_code};
pub use tools::{Space, Tool};
pub use viewport::{PointerButton, ViewportInput, ViewportSize};
