//! Aim Controller: turns an object around the vertical toward where it
//! aims. Where it moves, where the camera looks, or the point of the ground
//! under the pointer.

use bevy::prelude::*;
use engine_core::components::{AimControllerData, AimMode};

use super::input::MoveIntent;

/// Where the pointer is in the game view, in points from its top left
/// corner. `None` when the host does not say: the pointer is captured, or
/// outside the view.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct PointerPosition(pub Option<Vec2>);

/// Runtime state of the `AimController` component.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct AimController {
    pub mode: AimMode,
    /// Fastest turn, in radians per second.
    pub turn_speed: f32,
    /// Where it faces now, as a turn around Y. 0 faces -Z.
    yaw: f32,
    /// Where it last had a reason to face: kept when there is none.
    wanted: f32,
}

impl AimController {
    pub fn new(data: &AimControllerData, yaw: f32) -> Self {
        Self {
            mode: data.mode,
            turn_speed: data.turn_speed,
            yaw,
            wanted: yaw,
        }
    }

    pub fn yaw(&self) -> f32 {
        self.yaw
    }

    /// Faces a direction on the ground (x, z). Too short a direction says
    /// nothing: the last one is kept.
    pub fn aim_at(&mut self, direction: Vec2) {
        if direction.length_squared() > 1e-4 {
            self.wanted = yaw_of(direction);
        }
    }

    /// Turns toward where it aims, by the shortest way, no faster than its turn speed.
    pub fn advance(&mut self, delta: f32) {
        let gap = (self.wanted - self.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        let step = self.turn_speed * delta;
        self.yaw += gap.clamp(-step, step);
        self.yaw = (self.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
    }
}

/// The turn around Y that makes -Z point along a ground direction (x, z).
pub fn yaw_of(direction: Vec2) -> f32 {
    (-direction.x).atan2(-direction.y)
}

/// The point where the ray of the pointer meets the horizontal plane at `height`.
pub fn ground_point(ray: Ray3d, height: f32) -> Option<Vec3> {
    let down = ray.direction.y;
    if down.abs() < 1e-5 {
        return None;
    }
    let along = (height - ray.origin.y) / down;
    (along > 0.0).then(|| ray.origin + *ray.direction * along)
}

pub struct AimPlugin;

impl Plugin for AimPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PointerPosition>()
            .add_systems(Update, aim.run_if(super::flow::game_runs));
    }
}

fn aim(
    time: Res<Time>,
    pointer: Res<PointerPosition>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut aimers: Query<(&mut AimController, &mut Transform, Option<&MoveIntent>)>,
) {
    let camera = cameras.iter().find(|(camera, _)| camera.is_active);
    for (mut aim, mut transform, intent) in &mut aimers {
        match aim.mode {
            AimMode::MoveDirection => {
                if let Some(intent) = intent {
                    aim.aim_at(intent.direction);
                }
            }
            AimMode::CameraForward => {
                if let Some((_, view)) = camera {
                    let forward = view.forward();
                    aim.aim_at(Vec2::new(forward.x, forward.z));
                }
            }
            AimMode::CursorGround => {
                let point = pointer
                    .0
                    .zip(camera)
                    .and_then(|(position, (camera, view))| {
                        let ray = camera.viewport_to_world(view, position).ok()?;
                        ground_point(ray, transform.translation.y)
                    });
                if let Some(point) = point {
                    let to = point - transform.translation;
                    aim.aim_at(Vec2::new(to.x, to.z));
                }
            }
        }
        aim.advance(time.delta_secs());
        transform.rotation = Quat::from_rotation_y(aim.yaw());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn controller(mode: AimMode) -> AimController {
        AimController::new(&AimControllerData { mode, ..default() }, 0.0)
    }

    #[test]
    fn a_yaw_points_minus_z_along_the_direction() {
        for direction in [
            Vec2::new(0.0, -1.0),
            Vec2::new(1.0, 0.0),
            Vec2::new(0.0, 1.0),
            Vec2::new(-0.6, 0.8),
        ] {
            let forward = Quat::from_rotation_y(yaw_of(direction)) * Vec3::NEG_Z;
            assert!(
                Vec2::new(forward.x, forward.z).distance(direction.normalize()) < 1e-5,
                "{direction}"
            );
        }
    }

    #[test]
    fn it_turns_by_the_shortest_way_at_its_speed_and_keeps_its_last_aim() {
        let mut aim = controller(AimMode::MoveDirection);
        // To the right (+X): a quarter turn, 720°/s, so an eighth of a second.
        aim.aim_at(Vec2::new(1.0, 0.0));
        aim.advance(1.0 / 16.0);
        assert!(
            (aim.yaw() + 45.0_f32.to_radians()).abs() < 1e-4,
            "{}",
            aim.yaw()
        );
        aim.advance(1.0);
        assert!(
            (aim.yaw() + 90.0_f32.to_radians()).abs() < 1e-4,
            "no overshoot"
        );
        // No direction: it keeps facing right.
        aim.aim_at(Vec2::ZERO);
        aim.advance(1.0);
        assert!((aim.yaw() + 90.0_f32.to_radians()).abs() < 1e-4);
        // From -170° to +170° is 20° through the back, not 340° through the front.
        let mut aim = controller(AimMode::MoveDirection);
        aim.yaw = -170.0_f32.to_radians();
        aim.wanted = 170.0_f32.to_radians();
        aim.advance(0.01);
        assert!(aim.yaw() < -170.0_f32.to_radians());
        aim.advance(1.0);
        assert!((aim.yaw() - 170.0_f32.to_radians()).abs() < 1e-4);
    }

    #[test]
    fn the_pointer_meets_the_ground_or_nothing() {
        let down = Ray3d::new(
            Vec3::new(2.0, 10.0, 3.0),
            Dir3::new(Vec3::new(0.0, -1.0, -1.0)).unwrap(),
        );
        let point = ground_point(down, 0.0).unwrap();
        assert!(point.distance(Vec3::new(2.0, 0.0, -7.0)) < 1e-4);
        // Looking at the sky, or along the ground: no point, the last aim is kept.
        let up = Ray3d::new(Vec3::Y, Dir3::Y);
        assert!(ground_point(up, 0.0).is_none());
        let level = Ray3d::new(Vec3::Y, Dir3::X);
        assert!(ground_point(level, 0.0).is_none());
    }
}
