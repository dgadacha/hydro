//! Follow Target: walks a character toward a target, through its Character
//! Motor. It only says where to go; the motor moves. With Navigate Around
//! Walls, it follows a path around the walls of the level (`nav`), found
//! again twice a second, or as soon as the walls change; without a path, it
//! walks straight.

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
    /// Goes around walls instead of straight.
    pub navigate: bool,
    chasing: bool,
    /// The points still to walk through, the target's place last.
    path: Vec<Vec2>,
    /// Seconds before the path is found again.
    repath_in: f32,
    /// The grid version the path was found on.
    grid_version: u64,
}

impl FollowTarget {
    pub fn new(data: &FollowTargetData, target: Option<Entity>) -> Self {
        Self {
            target,
            named: data.target.is_some(),
            speed: data.speed,
            stop_distance: data.stop_distance,
            detection_radius: data.detection_radius,
            navigate: data.navigate,
            chasing: false,
            path: Vec::new(),
            repath_in: 0.0,
            grid_version: 0,
        }
    }

    /// The points it walks through to reach its target, when navigating.
    pub fn path(&self) -> &[Vec2] {
        &self.path
    }

    /// Walking toward its target now.
    pub fn is_chasing(&self) -> bool {
        self.chasing
    }
}

pub struct FollowPlugin;

/// The system that turns targets into the intents of the motors.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct FollowSet;

/// Seconds between two searches for a path, at most.
const REPATH_EVERY: f32 = 0.5;

impl Plugin for FollowPlugin {
    fn build(&self, app: &mut App) {
        // Before the motors use the intents of the step.
        app.add_systems(
            FixedUpdate,
            follow.in_set(FollowSet).before(super::motor::drive_motors),
        );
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
    time: Res<Time>,
    nav: Option<Res<super::nav::NavGrid>>,
) {
    let step = time.delta_secs();
    let grid = nav
        .as_ref()
        .and_then(|nav| nav.grid.as_ref().map(|grid| (grid, nav.version)));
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
        // Around the walls: toward the next point of the path.
        let chase = match (chase, target, grid) {
            (Some(direct), Some(at), Some((grid, version))) if follower.navigate => {
                follower.repath_in -= step;
                let goal = at.xz();
                let moved_away = follower
                    .path
                    .last()
                    .is_none_or(|last| last.distance(goal) > 1.0);
                if follower.repath_in <= 0.0 || follower.grid_version != version || moved_away {
                    follower.path = grid.path(here.xz(), goal).unwrap_or_default();
                    follower.repath_in = REPATH_EVERY;
                    follower.grid_version = version;
                }
                // Reached points are dropped; the last one is the target.
                while follower.path.len() > 1 && follower.path[0].distance(here.xz()) < 0.3 {
                    follower.path.remove(0);
                }
                match follower.path.first() {
                    Some(next) if follower.path.len() > 1 => {
                        let to = *next - here.xz();
                        Some(if to.length() > 1e-3 { to } else { direct })
                    }
                    _ => Some(direct),
                }
            }
            (chase, ..) => {
                follower.path.clear();
                chase
            }
        };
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
