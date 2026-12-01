//! Mover: moves its object by an offset and back, smoothly, when asked by a
//! link. A door that slides open, a bridge that comes down.
//!
//! It moves the object's own position, in the space of its parent, at the
//! fixed steps and before the physics step: its colliders stay solid and
//! where it is drawn, and what stands on it is pushed like by any wall.

use bevy::prelude::*;
use bevy_rapier3d::prelude::PhysicsSet;
use engine_core::components::{ComponentData as _, MoverData};

use super::bindings::{ActionRequest, BehaviorEvent};

/// Runtime state of the `Mover` component.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Mover {
    start: Vec3,
    offset: Vec3,
    duration: f32,
    /// 0 where it started, 1 at the offset.
    progress: f32,
    /// Where it is going: 0 or 1.
    target: f32,
}

impl Mover {
    /// `start` is the object's position when the game starts.
    pub fn new(data: &MoverData, start: Vec3) -> Self {
        Self {
            start,
            offset: Vec3::from_array(data.offset),
            duration: data.duration.max(0.001),
            progress: 0.0,
            target: 0.0,
        }
    }

    /// Opened, or on its way to be.
    pub fn is_open(&self) -> bool {
        self.target == 1.0
    }

    pub fn is_moving(&self) -> bool {
        self.progress != self.target
    }

    /// Where the object is drawn for this progress: it starts and ends slowly.
    fn position(&self) -> Vec3 {
        let t = self.progress;
        let eased = t * t * (3.0 - 2.0 * t);
        self.start + self.offset * eased
    }
}

pub struct MoverPlugin;

impl Plugin for MoverPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (run_mover_actions, move_movers)
                .chain()
                .before(PhysicsSet::SyncBackend),
        );
    }
}

fn run_mover_actions(mut requests: MessageReader<ActionRequest>, mut movers: Query<&mut Mover>) {
    for request in requests.read() {
        if request.component != MoverData::NAME {
            continue;
        }
        let Ok(mut mover) = movers.get_mut(request.target) else {
            continue;
        };
        match request.action.as_str() {
            "open" => mover.target = 1.0,
            "close" => mover.target = 0.0,
            "toggle" => mover.target = if mover.is_open() { 0.0 } else { 1.0 },
            _ => {}
        }
    }
}

fn move_movers(
    time: Res<Time>,
    mut movers: Query<(Entity, &mut Mover, &mut Transform)>,
    mut events: MessageWriter<BehaviorEvent>,
) {
    let step = time.delta_secs();
    for (entity, mut mover, mut transform) in &mut movers {
        if !mover.is_moving() {
            continue;
        }
        let change = step / mover.duration;
        mover.progress = if mover.target > mover.progress {
            (mover.progress + change).min(1.0)
        } else {
            (mover.progress - change).max(0.0)
        };
        transform.translation = mover.position();
        if !mover.is_moving() {
            events.write(BehaviorEvent {
                source: entity,
                component: MoverData::NAME,
                event: if mover.is_open() { "opened" } else { "closed" },
            });
        }
    }
}
