//! Cameras that follow a target from outside: Third Person Camera orbits
//! it from behind, Top Down Camera looks down at it from a fixed angle.
//!
//! Both only place the camera. Moving the target is the job of its motor,
//! and turning it the job of an Aim Controller.

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use engine_core::components::{ThirdPersonCameraData, TopDownCameraData};

use super::input::{LookInput, PointerCapture};

/// Radians turned per point of mouse movement at sensitivity 1.
const RADIANS_PER_POINT: f32 = 0.0025;

/// Moves `current` toward `target`, covering most of the way in `1 / rate` seconds.
fn ease(current: Vec3, target: Vec3, rate: f32, delta: f32) -> Vec3 {
    current.lerp(target, 1.0 - (-rate * delta).exp())
}

/// Runtime state of the `ThirdPersonCamera` component.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct ThirdPersonCamera {
    pub target: Option<Entity>,
    pub distance: f32,
    /// Height of the point it looks at above the origin of the target.
    pub height: f32,
    pub damping: f32,
    pub collision_radius: f32,
    pub sensitivity: f32,
    pub look_up_limit: f32,
    pub look_down_limit: f32,
    yaw: f32,
    /// Negative looks down at the target from above.
    pitch: f32,
    /// The point the camera looks at, catching up with the target.
    pivot: Option<Vec3>,
    /// How far behind the pivot the camera is now: less than `distance`
    /// when something is in the way.
    reach: f32,
}

impl ThirdPersonCamera {
    /// `yaw` is the way the target faces at the start: the camera starts
    /// behind it. `feet_below_origin` is how far the feet of the target are
    /// under its origin: the height of the data is measured from the feet,
    /// like the eye height of a First Person Camera.
    pub fn new(
        data: &ThirdPersonCameraData,
        target: Option<Entity>,
        feet_below_origin: f32,
        yaw: f32,
    ) -> Self {
        Self {
            target,
            distance: data.distance,
            height: data.height - feet_below_origin,
            damping: data.damping,
            collision_radius: data.collision_radius,
            sensitivity: data.sensitivity,
            look_up_limit: data.look_up_limit,
            look_down_limit: data.look_down_limit,
            yaw,
            pitch: (-15.0_f32.to_radians()).clamp(-data.look_down_limit, data.look_up_limit),
            pivot: None,
            reach: data.distance,
        }
    }

    pub fn yaw(&self) -> f32 {
        self.yaw
    }

    pub fn pitch(&self) -> f32 {
        self.pitch
    }

    /// Distance between the camera and the point it looks at, right now.
    pub fn reach(&self) -> f32 {
        self.reach
    }

    /// Turns the view by a mouse movement in points. Moving right turns
    /// the view right; moving up looks up, which lowers the camera.
    pub fn turn(&mut self, points: Vec2) {
        self.yaw -= points.x * RADIANS_PER_POINT * self.sensitivity;
        self.yaw = (self.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        self.pitch = (self.pitch - points.y * RADIANS_PER_POINT * self.sensitivity)
            .clamp(-self.look_down_limit, self.look_up_limit);
    }
}

/// Runtime state of the `TopDownCamera` component.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct TopDownCamera {
    pub target: Option<Entity>,
    pub height: f32,
    pub tilt: f32,
    pub damping: f32,
    /// The point on the target the camera looks at, catching up with it.
    focus: Option<Vec3>,
}

impl TopDownCamera {
    pub fn new(data: &TopDownCameraData, target: Option<Entity>) -> Self {
        Self {
            target,
            height: data.height,
            tilt: data.tilt,
            damping: data.damping,
            focus: None,
        }
    }

    /// Where the camera is and how it is turned to look at `focus`. It
    /// looks toward -Z, down by its tilt, from `height` above the focus.
    pub fn placement(&self, focus: Vec3) -> (Vec3, Quat) {
        let rotation = Quat::from_rotation_x(-self.tilt);
        let back = rotation * Vec3::Z;
        (focus + back * (self.height / self.tilt.sin()), rotation)
    }
}

pub struct CamerasPlugin;

impl Plugin for CamerasPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (follow_third_person, follow_top_down));
    }
}

/// A camera that needs relative mouse movement asks for the pointer.
#[allow(clippy::type_complexity)]
pub(super) fn want_pointer(
    mut capture: ResMut<PointerCapture>,
    cameras: Query<
        &Camera,
        Or<(
            With<super::first_person::FirstPersonCamera>,
            With<ThirdPersonCamera>,
        )>,
    >,
) {
    let wanted = cameras.iter().any(|camera| camera.is_active);
    if capture.wanted != wanted {
        capture.wanted = wanted;
    }
}

fn follow_third_person(
    time: Res<Time>,
    look: Res<LookInput>,
    physics: ReadRapierContext,
    mut cameras: Query<(&mut ThirdPersonCamera, &mut Transform, &Camera)>,
    targets: Query<&Transform, Without<ThirdPersonCamera>>,
) {
    let delta = time.delta_secs();
    for (mut view, mut transform, camera) in &mut cameras {
        if !camera.is_active {
            continue;
        }
        view.turn(look.0);
        let rotation = Quat::from_euler(EulerRot::YXZ, view.yaw, view.pitch, 0.0);
        transform.rotation = rotation;
        let Some((target, place)) = view
            .target
            .and_then(|target| Some((target, targets.get(target).ok()?)))
        else {
            continue;
        };
        let wanted = place.translation + Vec3::Y * view.height;
        let pivot = match view.pivot {
            Some(pivot) => ease(pivot, wanted, view.damping, delta),
            None => wanted,
        };
        view.pivot = Some(pivot);

        // Something between the target and the camera: come closer at
        // once, so that the wall never hides the target, and go back out
        // smoothly when the way is clear.
        let back = rotation * Vec3::Z;
        let mut clear = view.distance;
        if let Ok(context) = physics.single() {
            let filter = QueryFilter::new()
                .exclude_sensors()
                .exclude_collider(target)
                .exclude_rigid_body(target);
            let options = ShapeCastOptions {
                max_time_of_impact: view.distance,
                ..default()
            };
            if let Some((_, hit)) = context.cast_shape(
                pivot,
                Quat::IDENTITY,
                back,
                &Collider::ball(view.collision_radius),
                options,
                filter,
            ) {
                clear = hit.time_of_impact.clamp(0.0, view.distance);
            }
        }
        view.reach = if clear < view.reach {
            clear
        } else {
            view.reach + (clear - view.reach) * (1.0 - (-view.damping * delta).exp())
        };
        transform.translation = pivot + back * view.reach;
    }
}

fn follow_top_down(
    time: Res<Time>,
    mut cameras: Query<(&mut TopDownCamera, &mut Transform, &Camera)>,
    targets: Query<&Transform, Without<TopDownCamera>>,
) {
    let delta = time.delta_secs();
    for (mut view, mut transform, camera) in &mut cameras {
        if !camera.is_active {
            continue;
        }
        let focus = view
            .target
            .and_then(|target| targets.get(target).ok())
            .map(|place| place.translation);
        let focus = match (view.focus, focus) {
            (Some(now), Some(wanted)) => ease(now, wanted, view.damping, delta),
            (None, Some(wanted)) => wanted,
            // Without a target it looks at where it last looked, or at the origin.
            (now, None) => now.unwrap_or(Vec3::ZERO),
        };
        view.focus = Some(focus);
        let (translation, rotation) = view.placement(focus);
        transform.translation = translation;
        transform.rotation = rotation;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_orbit_turns_with_the_mouse_and_stops_at_its_limits() {
        let mut view = ThirdPersonCamera::new(&ThirdPersonCameraData::default(), None, 0.9, 0.0);
        assert!(view.pitch() < 0.0, "it starts a little above the target");
        view.turn(Vec2::new(100.0, 0.0));
        assert!(view.yaw() < 0.0, "mouse right turns the view right");
        view.turn(Vec2::new(0.0, 100_000.0));
        assert!((view.pitch() + view.look_down_limit).abs() < 1e-6);
        view.turn(Vec2::new(0.0, -200_000.0));
        assert!((view.pitch() - view.look_up_limit).abs() < 1e-6);
        view.turn(Vec2::new(1_000_000.0, 0.0));
        assert!(view.yaw().abs() <= std::f32::consts::PI + 1e-4);
    }

    #[test]
    fn the_top_down_camera_sits_at_its_height_and_looks_at_the_focus() {
        let view = TopDownCamera::new(&TopDownCameraData::default(), None);
        let focus = Vec3::new(3.0, 1.0, -2.0);
        let (place, rotation) = view.placement(focus);
        assert!((place.y - focus.y - 12.0).abs() < 1e-4);
        assert!((place.x - focus.x).abs() < 1e-5 && place.z > focus.z);
        // Its forward goes through the focus.
        let forward = rotation * Vec3::NEG_Z;
        assert!(forward.cross(focus - place).length() < 1e-3);
        // Straight down at 90°: right above.
        let above = TopDownCamera::new(
            &TopDownCameraData {
                tilt: 90.0_f32.to_radians(),
                ..default()
            },
            None,
        );
        let (place, _) = above.placement(focus);
        assert!(place.distance(focus + Vec3::Y * 12.0) < 1e-4);
    }
}
