//! Death Action: what happens to an object when its Health reaches zero.
//! It is disabled, destroyed, or given a new life.

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use engine_core::components::{DeathActionData, DeathMode};

use super::bindings::{ActionRequest, BehaviorEvent};
use super::health::{Died, ReviveRequest};
use super::input::{MoveIntent, PlayerInput};
use super::motor::{CharacterMotor, PhysicsPose};
use super::world::{RespawnPoint, respawn};

/// Runtime state of the `DeathAction` component.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct DeathAction {
    pub mode: DeathMode,
    pub delay: f32,
    /// Where the object was when the game started: where it respawns
    /// when it has no respawn point of its own.
    start: Transform,
    /// Seconds left before it acts, once something set it off.
    pending: Option<f32>,
    /// Destroyed: it leaves the game at the next step, after the links of
    /// its last event have run.
    gone: bool,
}

impl DeathAction {
    pub fn new(data: &DeathActionData, start: Transform) -> Self {
        Self {
            mode: data.mode,
            delay: data.delay,
            start,
            pending: None,
            gone: false,
        }
    }

    /// True between what set it off and the end of its delay.
    pub fn is_pending(&self) -> bool {
        self.pending.is_some()
    }
}

pub struct DeathPlugin;

impl Plugin for DeathPlugin {
    fn build(&self, app: &mut App) {
        // After Health announced the deaths of the step, and after the
        // physics step: placing a character before it would be undone.
        app.add_systems(
            FixedUpdate,
            run_death_actions
                .after(super::health::apply_health_requests)
                .after(PhysicsSet::Writeback),
        );
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn run_death_actions(
    time: Res<Time>,
    mut commands: Commands,
    mut died: MessageReader<Died>,
    mut requests: MessageReader<ActionRequest>,
    mut actions: Query<(
        Entity,
        &mut DeathAction,
        &mut Transform,
        Option<&mut CharacterMotor>,
        Option<&mut PhysicsPose>,
        Option<&RespawnPoint>,
        Option<&mut MoveIntent>,
    )>,
    mut revive: MessageWriter<ReviveRequest>,
    mut events: MessageWriter<BehaviorEvent>,
) {
    // Something sets it off once: a second death during the delay changes nothing.
    let set_off: Vec<Entity> = died
        .read()
        .map(|message| message.entity)
        .chain(
            requests
                .read()
                .filter(|request| request.is("DeathAction", "execute"))
                .map(|request| request.target),
        )
        .collect();
    for entity in set_off {
        if let Ok((_, mut action, ..)) = actions.get_mut(entity)
            && action.pending.is_none()
            && !action.gone
        {
            action.pending = Some(action.delay);
        }
    }

    let delta = time.delta_secs();
    for (entity, mut action, mut transform, motor, pose, point, intent) in &mut actions {
        if action.gone {
            commands.entity(entity).despawn();
            continue;
        }
        let Some(left) = action.pending else {
            continue;
        };
        if left > delta * 0.5 {
            action.pending = Some(left - delta);
            continue;
        }
        action.pending = None;
        match action.mode {
            DeathMode::Disable => {
                // Still an object: what points at it keeps pointing at something.
                commands
                    .entity(entity)
                    .insert((Visibility::Hidden, ColliderDisabled, RigidBodyDisabled))
                    .remove::<PlayerInput>();
                if let Some(mut motor) = motor {
                    motor.halt();
                }
                if let Some(mut intent) = intent {
                    *intent = MoveIntent::default();
                }
            }
            DeathMode::Destroy => action.gone = true,
            DeathMode::Respawn => {
                revive.write(ReviveRequest { target: entity });
                match (motor, pose, point) {
                    (Some(mut motor), Some(mut pose), Some(point)) => {
                        respawn(&mut transform, &mut motor, &mut pose, point);
                    }
                    _ => {
                        transform.translation = action.start.translation;
                        transform.rotation = action.start.rotation;
                    }
                }
            }
        }
        events.write(BehaviorEvent {
            source: entity,
            component: "DeathAction",
            event: "executed",
        });
    }
}
