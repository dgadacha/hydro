//! Follow Target: walks a character toward a target in a straight line,
//! through its Character Motor. It only says where to go; the motor moves.

use bevy::prelude::*;
use engine_core::components::FollowTargetData;

use super::health::Health;
use super::input::{MoveIntent, PlayerInput};
use super::motor::CharacterMotor;

/// Runtime state of the `FollowTarget` component.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct FollowTarget {
    /// The object to follow; `None` follows the nearest character the
    /// player drives.
    pub target: Option<Entity>,
    /// A target was named in the scene. If it is gone, nothing else is
    /// followed in its place.
    pub named: bool,
    pub speed: f32,
    pub stop_distance: f32,
    pub detection_radius: f32,
    chasing: bool,
}

impl FollowTarget {
    pub fn new(data: &FollowTargetData, target: Option<Entity>) -> Self {
        Self {
            target,
            named: data.target.is_some(),
            speed: data.speed,
            stop_distance: data.stop_distance,
            detection_radius: data.detection_radius,
            chasing: false,
        }
    }

    /// Walking toward its target now.
    pub fn is_chasing(&self) -> bool {
        self.chasing
    }
}

pub struct FollowPlugin;

impl Plugin for FollowPlugin {
    fn build(&self, app: &mut App) {
        // Before the motors use the intents of the step.
        app.add_systems(FixedUpdate, follow.before(super::motor::drive_motors));
    }
}

#[allow(clippy::type_complexity)]
fn follow(
    mut followers: Query<(
        Entity,
        &Transform,
        &mut FollowTarget,
        &mut MoveIntent,
        &CharacterMotor,
    )>,
    places: Query<(&Transform, Option<&Health>)>,
    players: Query<Entity, With<PlayerInput>>,
) {
    // A target that is gone or dead is not followed.
    let alive = |entity: Entity| -> Option<Vec3> {
        let (place, health) = places.get(entity).ok()?;
        (!health.is_some_and(Health::is_dead)).then_some(place.translation)
    };
    let players: Vec<(Entity, Vec3)> = players
        .iter()
        .filter_map(|player| Some((player, alive(player)?)))
        .collect();

    for (me, place, mut follower, mut intent, motor) in &mut followers {
        // A dead character follows nothing: it stays where it fell.
        if places
            .get(me)
            .is_ok_and(|(_, health)| health.is_some_and(Health::is_dead))
        {
            follower.chasing = false;
            intent.direction = Vec2::ZERO;
            continue;
        }
        let here = place.translation;
        let target = if follower.named {
            follower
                .target
                .filter(|target| *target != me)
                .and_then(alive)
        } else {
            players
                .iter()
                .filter(|(player, _)| *player != me)
                .map(|(_, at)| *at)
                .min_by(|a, b| {
                    a.distance_squared(here)
                        .total_cmp(&b.distance_squared(here))
                })
        };
        let to = target.map(|at| Vec2::new(at.x - here.x, at.z - here.z));
        let chase = to.filter(|to| {
            let distance = to.length();
            distance > follower.stop_distance && distance <= follower.detection_radius
        });
        follower.chasing = chase.is_some();
        match chase {
            Some(to) => {
                let way = to.normalize();
                // A share of the motor's walking speed: never faster than it.
                let share = (follower.speed / motor.settings.walk_speed.max(1e-3)).min(1.0);
                intent.direction = way * share;
                intent.facing = way;
            }
            None => intent.direction = Vec2::ZERO,
        }
    }
}
