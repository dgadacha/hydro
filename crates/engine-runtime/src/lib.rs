//! Engine runtime: simulation loop, physics, scene loading and script host.
//!
//! This crate never depends on the editor. The `player` binary and the editor
//! both build on it.

pub mod behaviors;
pub mod console;
pub mod launch;
pub mod scene;
pub mod scripting;
pub mod simulation;
pub mod smoke;
pub mod splash;

use bevy::prelude::*;

pub use behaviors::BehaviorsPlugin;
pub use console::{ConsoleEntry, ConsoleLevel, ConsolePlugin, GameConsole, console_layer};
pub use launch::{LaunchOptions, SmokeOptions};
pub use scene::{
    ObjectId, ObjectIndex, ProjectAssets, ProjectRoot, SceneDocument, ScenePlugin, SceneState,
    asset_path, respawn_scene, spawn_scene, to_transform,
};
pub use scripting::{ScriptHost, ScriptingPlugin};
pub use simulation::{FIXED_HZ, MAX_CATCH_UP_TICKS, SimulationPlugin, SimulationStats};
pub use smoke::SmokePlugin;

/// Everything a playable world needs, shared by the player and the editor.
///
/// The script VM is not part of it yet: scripts are attached to objects at M2.
pub struct RuntimePlugin {
    pub options: LaunchOptions,
}

impl Plugin for RuntimePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            SimulationPlugin,
            BehaviorsPlugin,
            ScenePlugin::from_disk(self.options.project_root.clone()),
        ));
        if self.options.smoke.is_none() {
            // This world owns its window: it captures the pointer itself.
            // Not during a self-check: nobody plays it, and the mouse of
            // whoever is at the machine must neither be taken nor turn the view.
            app.add_plugins(behaviors::input::WindowPointerPlugin);
            // The exported game opens on "Powered by Hydro", unless the
            // project turned it off. Never during a self-check.
            let shown = engine_core::ProjectFile::load(&self.options.project_root)
                .map_or(true, |project| project.made_with_hydro);
            if shown {
                app.add_plugins(splash::SplashPlugin);
            }
        }
        if let Some(smoke) = &self.options.smoke {
            app.add_plugins(SmokePlugin {
                options: smoke.clone(),
            });
        }
    }
}
