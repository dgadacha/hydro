//! Standalone runtime: runs a project without any editor code.

use bevy::prelude::*;
use engine_runtime::{LaunchOptions, RuntimePlugin};

fn main() -> AppExit {
    let options = LaunchOptions::from_env_or_exit();
    App::new()
        .add_plugins(
            options.default_plugins(options.project_name().as_deref().unwrap_or("Hydro Runtime")),
        )
        .add_plugins(RuntimePlugin { options })
        .run()
}
