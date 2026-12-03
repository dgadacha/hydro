//! A headless game world loaded from a fixture project on disk, driven the
//! way a game is: key messages in, positions and values out. Time is manual,
//! so a run gives the same result on a fast or a slow machine.

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use engine_core::Uuid;
use engine_runtime::behaviors::input::{release_all_keys, send_key, send_mouse_motion};
use engine_runtime::{BehaviorsPlugin, ObjectIndex, ScenePlugin, SceneState, SimulationPlugin};

use crate::model::{Ctx, Stop};

/// The UUID of fixture object `n`, as `hect/fixtures` writes them.
pub fn fixture_id(n: u128) -> Uuid {
    Uuid::from_u128(0x00000000_0000_4000_8000_000000000000 + n)
}

pub struct Lab {
    pub app: App,
    pub frame_hz: f64,
}

impl Lab {
    /// Loads the main scene of fixture project `fixture`, as the player does,
    /// without a window. One frame has run when it returns.
    pub fn open(ctx: &Ctx, fixture: &str, frame_hz: f64) -> Result<Lab, Stop> {
        let root = ctx.fixture(fixture)?;
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            TransformPlugin,
            bevy::input::InputPlugin,
            SimulationPlugin,
            BehaviorsPlugin,
            ScenePlugin::from_disk(root),
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / frame_hz,
        )));
        app.update();
        match app.world().get_resource::<SceneState>() {
            Some(SceneState::Loaded { .. }) => Ok(Lab { app, frame_hz }),
            Some(SceneState::Failed(message)) => Err(Stop::Error(format!(
                "fixture {fixture} does not load: {message}"
            ))),
            None => Err(Stop::Error(format!(
                "fixture {fixture}: no scene state after the first frame"
            ))),
        }
    }

    /// Runs `seconds` of game time, one frame at a time.
    pub fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds * self.frame_hz).round() as u32 {
            self.app.update();
        }
    }

    pub fn key(&mut self, code: KeyCode, pressed: bool) {
        send_key(self.app.world_mut(), code, pressed, Entity::PLACEHOLDER);
    }

    /// Holds `codes` for `seconds`, then releases them.
    pub fn hold(&mut self, codes: &[KeyCode], seconds: f64) {
        for &code in codes {
            self.key(code, true);
        }
        self.run(seconds);
        for &code in codes {
            self.key(code, false);
        }
    }

    pub fn mouse_motion(&mut self, delta: Vec2) {
        send_mouse_motion(self.app.world_mut(), delta);
    }

    /// What the host does when the game window loses the keyboard.
    pub fn lose_focus(&mut self) {
        release_all_keys(self.app.world_mut());
    }

    pub fn entity(&self, n: u128) -> Result<Entity, Stop> {
        let entity = self
            .app
            .world()
            .resource::<ObjectIndex>()
            .get(fixture_id(n))
            .ok_or_else(|| Stop::Error(format!("fixture object {n} is not in the world")))?;
        self.app
            .world()
            .get_entity(entity)
            .map(|_| entity)
            .map_err(|_| Stop::Error(format!("fixture object {n} was despawned")))
    }

    pub fn get<C: Component>(&self, n: u128) -> Result<&C, Stop> {
        let entity = self.entity(n)?;
        self.app.world().get::<C>(entity).ok_or_else(|| {
            Stop::Error(format!(
                "fixture object {n} has no {}",
                std::any::type_name::<C>()
            ))
        })
    }

    pub fn position(&self, n: u128) -> Result<Vec3, Stop> {
        Ok(self.get::<Transform>(n)?.translation)
    }

    pub fn world_position(&self, n: u128) -> Result<Vec3, Stop> {
        Ok(self.get::<GlobalTransform>(n)?.translation())
    }
}
