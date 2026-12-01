//! Game Flow: End Game and Restart.
//!
//! End Game freezes the game: the fixed steps stop (physics, behaviors,
//! the player's keys) and the view no longer turns, but the frame and the
//! interface keep drawing. It is not Studio's Pause, which stops time
//! itself: a restart delay keeps running while the game is ended, and
//! stops while Studio pauses.
//!
//! Restart rebuilds the scene from the scene document, with the same ids,
//! once its delay is over. The request belongs to the world, not to the
//! object that asked: it happens even if that object was destroyed.

use bevy::app::{RunFixedMainLoop, RunFixedMainLoopSystems};
use bevy::ecs::message::Messages;
use bevy::prelude::*;
use engine_core::components::{ComponentData as _, GameFlowData};

use super::bindings::{ActionRequest, BehaviorEvent};
use super::health::{DamageApplied, DamageRequest, Died, HealRequest, Healed, ReviveRequest};
use super::world::{EnteredKillZone, ReachedCheckpoint, Respawned};
use crate::scene::{SceneDocument, respawn_scene};

/// Marks an object that links can ask to end or restart the game.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct GameFlow;

/// Where the game stands, for the whole world.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct GameFlowState {
    ended: bool,
    /// Seconds of game time before the scene starts again.
    restart_in: Option<f32>,
}

impl GameFlowState {
    pub fn is_ended(&self) -> bool {
        self.ended
    }

    pub fn restart_in(&self) -> Option<f32> {
        self.restart_in
    }
}

/// True while the game has not been ended.
pub fn game_runs(state: Option<Res<GameFlowState>>) -> bool {
    state.is_none_or(|state| !state.ended)
}

pub struct GameFlowPlugin;

impl Plugin for GameFlowPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameFlowState>()
            // Ended: no fixed step at all, and no input read for one.
            .configure_sets(
                RunFixedMainLoop,
                (
                    RunFixedMainLoopSystems::BeforeFixedMainLoop,
                    RunFixedMainLoopSystems::FixedMainLoop,
                )
                    .run_if(game_runs),
            )
            // End Game at a fixed step, with the other actions of the
            // step: what is asked along with it still happens.
            .add_systems(FixedUpdate, run_end_requests)
            // Restart every frame: the fixed steps stop once the game is
            // ended. Before PostUpdate, where Rapier forgets the bodies of
            // a scene that was just replaced.
            .add_systems(Update, (run_restart_requests, restart_when_due).chain());
    }
}

fn run_end_requests(
    mut requests: MessageReader<ActionRequest>,
    flows: Query<(), With<GameFlow>>,
    mut state: ResMut<GameFlowState>,
) {
    for request in requests.read() {
        if request.is(GameFlowData::NAME, "end") && flows.contains(request.target) {
            state.ended = true;
        }
    }
}

fn run_restart_requests(
    mut requests: MessageReader<ActionRequest>,
    flows: Query<(), With<GameFlow>>,
    mut state: ResMut<GameFlowState>,
) {
    for request in requests.read() {
        // A second request while one waits is ignored.
        if request.is(GameFlowData::NAME, "restart")
            && flows.contains(request.target)
            && state.restart_in.is_none()
        {
            let delay = request.number("delay").unwrap_or(0.0);
            state.restart_in = Some(if delay.is_finite() {
                delay.max(0.0)
            } else {
                0.0
            });
        }
    }
}

/// Counts the delay down in game time, then starts the scene again.
fn restart_when_due(world: &mut World) {
    let elapsed = world.resource::<Time>().delta_secs();
    let mut state = world.resource_mut::<GameFlowState>();
    let Some(left) = state.restart_in else {
        return;
    };
    let left = left - elapsed;
    if left > 0.0 {
        state.restart_in = Some(left);
        return;
    }
    restart(world);
}

/// Replaces every object by the scene as it was loaded, and lifts the end.
pub fn restart(world: &mut World) {
    *world.resource_mut::<GameFlowState>() = GameFlowState::default();
    let Some(document) = world.get_resource::<SceneDocument>().cloned() else {
        warn!("Restart: no scene to start again");
        return;
    };
    // What was said or asked about the old objects must not reach the new
    // ones. Every message type of the behaviors is here.
    clear::<ActionRequest>(world);
    clear::<BehaviorEvent>(world);
    clear::<DamageRequest>(world);
    clear::<HealRequest>(world);
    clear::<ReviveRequest>(world);
    clear::<DamageApplied>(world);
    clear::<Healed>(world);
    clear::<Died>(world);
    clear::<EnteredKillZone>(world);
    clear::<ReachedCheckpoint>(world);
    clear::<Respawned>(world);
    respawn_scene(world, &document.scene);
}

fn clear<M: Message>(world: &mut World) {
    if let Some(mut messages) = world.get_resource_mut::<Messages<M>>() {
        messages.clear();
    }
}
