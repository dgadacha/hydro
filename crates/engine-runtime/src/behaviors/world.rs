//! Kill Zone and Checkpoint: where a character must not be, and where it
//! comes back to.

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use engine_core::components::{Affects, CollisionLayer, KillZoneData, KillZoneMode};

use super::health::{DamageKind, DamageRequest, Health};
use super::motor::{CharacterMotor, PhysicsPose};

/// Where a character is put back. It starts as the place the character has
/// in the scene; a checkpoint replaces it.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct RespawnPoint {
    pub position: Vec3,
    pub rotation: Quat,
}

/// Runtime state of the `KillZone` component.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct KillZone {
    pub mode: KillZoneMode,
    pub affects: Affects,
}

impl KillZone {
    pub fn new(data: &KillZoneData) -> Self {
        Self {
            mode: data.mode,
            affects: data.affects,
        }
    }
}

/// A checkpoint volume.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Checkpoint {
    pub affects: Affects,
}

/// What kind of thing an object is, for the triggers that only react to some.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Layer(pub CollisionLayer);

/// Whether a trigger that affects `affects` reacts to something on this layer.
pub fn concerns(affects: Affects, layer: Option<&Layer>) -> bool {
    affects.includes(layer.map_or(CollisionLayer::Default, |layer| layer.0))
}

/// What a zone or a checkpoint needs from the physics engine: to be crossed,
/// and to report who enters, whatever moves it. A trigger carried by a
/// character (a zombie's bite) is kinematic like the player, and the physics
/// engine leaves kinematic pairs out unless one of the two asks for them.
pub fn trigger_bundle() -> impl Bundle {
    (
        Sensor,
        ActiveEvents::COLLISION_EVENTS,
        ActiveCollisionTypes::all(),
    )
}

/// A character entered a Kill Zone.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnteredKillZone {
    pub zone: Entity,
    pub character: Entity,
}

/// A character made a checkpoint its respawn point.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReachedCheckpoint {
    pub checkpoint: Entity,
    pub character: Entity,
}

/// A character was put back at its respawn point.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Respawned {
    pub character: Entity,
}

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<EnteredKillZone>()
            .add_message::<ReachedCheckpoint>()
            .add_message::<Respawned>()
            // After the physics step that detected the contact.
            .add_systems(FixedUpdate, handle_triggers.after(PhysicsSet::Writeback));
    }
}

/// Puts a character at its respawn point, standing still.
pub fn respawn(
    transform: &mut Transform,
    motor: &mut CharacterMotor,
    pose: &mut PhysicsPose,
    point: &RespawnPoint,
) {
    transform.translation = point.position;
    transform.rotation = point.rotation;
    motor.halt();
    // No gliding from the old place to the new one on screen.
    pose.reset(point.position);
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn handle_triggers(
    mut collisions: MessageReader<CollisionEvent>,
    zones: Query<&KillZone>,
    checkpoints: Query<(&GlobalTransform, &Checkpoint)>,
    mut characters: Query<(
        &mut Transform,
        &mut CharacterMotor,
        &mut PhysicsPose,
        &mut RespawnPoint,
        Option<&Health>,
        Option<&Layer>,
    )>,
    mut damage: MessageWriter<DamageRequest>,
    mut entered: MessageWriter<EnteredKillZone>,
    mut reached: MessageWriter<ReachedCheckpoint>,
    mut respawned: MessageWriter<Respawned>,
) {
    for event in collisions.read() {
        let CollisionEvent::Started(a, b, _) = *event else {
            continue;
        };
        // The pair comes in either order.
        for (trigger, other) in [(a, b), (b, a)] {
            let Ok((mut transform, mut motor, mut pose, mut point, health, layer)) =
                characters.get_mut(other)
            else {
                continue;
            };
            if let Ok((place, checkpoint)) = checkpoints.get(trigger) {
                if !concerns(checkpoint.affects, layer) {
                    continue;
                }
                let (_, rotation, position) = place.to_scale_rotation_translation();
                let next = RespawnPoint { position, rotation };
                if *point != next {
                    *point = next;
                    reached.write(ReachedCheckpoint {
                        checkpoint: trigger,
                        character: other,
                    });
                }
            } else if let Ok(zone) = zones.get(trigger) {
                if !concerns(zone.affects, layer) {
                    continue;
                }
                entered.write(EnteredKillZone {
                    zone: trigger,
                    character: other,
                });
                match (zone.mode, health) {
                    // With health to lose, the character dies; what follows
                    // is decided by whatever reacts to its death.
                    (KillZoneMode::Kill, Some(health)) => {
                        damage.write(DamageRequest {
                            target: other,
                            source: Some(trigger),
                            amount: health.max(),
                            kind: DamageKind::Zone,
                        });
                    }
                    // Without health there is nothing to kill: it is put back,
                    // so that it never falls forever.
                    _ => {
                        respawn(&mut transform, &mut motor, &mut pose, &point);
                        respawned.write(Respawned { character: other });
                    }
                }
            }
        }
    }
}
