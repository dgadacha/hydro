//! Project data shared by the runtime and the editor: scene files, typed
//! component data, validation and safe file writes.
//!
//! Nothing here depends on Bevy. Files on disk only hold stable UUIDs, never
//! ECS entities.

pub mod assets;
pub mod bindings;
pub mod catalog;
pub mod commands;
pub mod components;
pub mod editor;
pub mod export;
pub mod first_person;
pub mod io;
pub mod logic;
pub mod model;
pub mod paths;
pub mod prefab;
pub mod project;
pub mod scene;
pub mod tags;
pub mod values;

pub use commands::{Outcome, SceneCommand};
pub use editor::SceneEditor;
pub use prefab::PrefabFile;
pub use project::ProjectFile;
pub use scene::{SceneError, SceneFile, SceneObject};
pub use uuid::Uuid;
pub use values::{TypedValue, ValueType};
