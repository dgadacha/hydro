//! Owns the JavaScript VM of the playable world.

use std::time::Duration;

use bevy::prelude::*;
use engine_scripting::{ScriptVm, VmLimits};

/// The single VM of the world. Main thread only (`NonSend`).
pub struct ScriptHost {
    pub vm: ScriptVm,
}

/// Creates the VM. If creation fails the error is logged and no host exists;
/// systems must take `Option<NonSend<ScriptHost>>`.
pub struct ScriptingPlugin {
    pub limits: VmLimits,
}

impl Default for ScriptingPlugin {
    fn default() -> Self {
        Self {
            limits: VmLimits {
                call_timeout: Duration::from_millis(10),
                ..VmLimits::default()
            },
        }
    }
}

impl Plugin for ScriptingPlugin {
    fn build(&self, app: &mut App) {
        match ScriptVm::new(self.limits) {
            Ok(vm) => {
                app.insert_non_send(ScriptHost { vm });
            }
            Err(error) => error!("scripting disabled: {error}"),
        }
    }
}
