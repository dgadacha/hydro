//! First Person Camera: the camera sits at the eyes of a target and turns
//! with the mouse. The target turns with the view, so that "forward" is
//! where the player looks.

use bevy::prelude::*;
use engine_core::components::{FirstPersonCameraData, FirstPersonControllerData};

use super::input::LookInput;
use super::motor::CharacterMotor;

/// Radians turned per point of mouse movement at sensitivity 1.
const RADIANS_PER_POINT: f32 = 0.0025;

/// Runtime state of the `FirstPersonCamera` component.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct FirstPersonCamera {
    pub target: Option<Entity>,
    /// Height of the eyes above the origin of the target.
    pub eye_offset: f32,
    pub sensitivity: f32,
    pub pitch_limit: f32,
    /// What the view does on top of following the target. `None` for a
    /// plain First Person Camera.
    pub effects: Option<ViewEffects>,
    yaw: f32,
    pitch: f32,
    /// Where the effects are right now.
    state: ViewState,
}

/// What the view of a First Person Controller does with the movement of its
/// character. All of it is drawn only: the capsule never moves with it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewEffects {
    /// Vertical field of view in radians.
    pub fov: f32,
    /// Added while sprinting, in radians. 0 for none.
    pub sprint_fov_boost: f32,
    /// Meters up and down while walking, and bobs per second at walking speed. 0 for none.
    pub bob_amplitude: f32,
    pub bob_frequency: f32,
    /// Lean when strafing at walking speed, in radians. 0 for none.
    pub tilt: f32,
    /// Meters the view dips on landing. 0 for none.
    pub landing_dip: f32,
    /// Speed the effects are measured against, in m/s.
    pub walk_speed: f32,
    /// Speed of a landing that gives the whole dip, in m/s.
    pub full_dip_speed: f32,
}

impl ViewEffects {
    pub fn new(data: &FirstPersonControllerData) -> Self {
        let view = &data.view;
        Self {
            fov: view.fov_y,
            sprint_fov_boost: if view.fov_effects {
                view.sprint_fov_boost
            } else {
                0.0
            },
            bob_amplitude: if view.head_bob {
                view.head_bob_amplitude
            } else {
                0.0
            },
            bob_frequency: view.head_bob_frequency,
            tilt: if view.tilt { view.tilt_angle } else { 0.0 },
            landing_dip: view.landing_dip,
            walk_speed: data.movement.walk_speed.max(0.1),
            // A fall from the height of a jump gives the whole dip.
            full_dip_speed: data.jump.velocity.max(1.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct ViewState {
    /// Extra field of view shown now, in radians.
    fov_boost: f32,
    bob_phase: f32,
    /// How much of the bob shows, from 0 standing still to 1 walking.
    bob_weight: f32,
    roll: f32,
    /// How far the eyes are lowered by crouching, in meters.
    crouch_drop: f32,
    /// Landings already shown, the depth of the dip in progress and its age.
    landings: u32,
    dip_depth: f32,
    dip_age: f32,
}

/// Seconds a landing dip lasts, down and back up.
const DIP_SECONDS: f32 = 0.25;

/// Moves `current` toward `target`, covering most of the way in `1 / rate` seconds.
fn ease(current: f32, target: f32, rate: f32, delta: f32) -> f32 {
    current + (target - current) * (1.0 - (-rate * delta).exp())
}

impl FirstPersonCamera {
    /// `feet_below_origin` is how far the feet of the target are under its
    /// origin: half the height of its collider. The eye height of the data
    /// is measured from the feet.
    pub fn new(
        data: &FirstPersonCameraData,
        target: Option<Entity>,
        feet_below_origin: f32,
        yaw: f32,
    ) -> Self {
        Self {
            target,
            eye_offset: data.eye_height - feet_below_origin,
            sensitivity: data.sensitivity,
            pitch_limit: data.pitch_limit,
            effects: None,
            yaw,
            pitch: 0.0,
            state: ViewState::default(),
        }
    }

    /// The view of a First Person Controller on `target`, whose capsule is
    /// as tall as the controller says.
    pub fn of_controller(data: &FirstPersonControllerData, target: Entity, yaw: f32) -> Self {
        Self {
            target: Some(target),
            eye_offset: data.view.eye_height - data.collision.height / 2.0,
            sensitivity: data.sensitivity,
            pitch_limit: data.pitch_limit,
            effects: Some(ViewEffects::new(data)),
            yaw,
            pitch: 0.0,
            state: ViewState::default(),
        }
    }

    /// Roll of the view in radians. Positive leans to the left.
    pub fn roll(&self) -> f32 {
        self.state.roll
    }

    /// Advances the effects by `delta` seconds and gives where the eyes are
    /// above their resting place, in meters, and the field of view to show.
    fn animate(&mut self, effects: &ViewEffects, motor: &CharacterMotor, delta: f32) -> (f32, f32) {
        let state = &mut self.state;
        let speed = motor.ground_speed();
        let walking = motor.is_grounded() && speed > 0.2;

        let boost = if motor.is_sprinting() {
            effects.sprint_fov_boost
        } else {
            0.0
        };
        state.fov_boost = ease(state.fov_boost, boost, 8.0, delta);

        // The bob follows the steps: faster when the character is faster.
        state.bob_weight = ease(state.bob_weight, f32::from(u8::from(walking)), 10.0, delta);
        if walking {
            let pace = (speed / effects.walk_speed).clamp(0.5, 2.0);
            state.bob_phase = (state.bob_phase
                + delta * effects.bob_frequency * pace * std::f32::consts::TAU)
                .rem_euclid(std::f32::consts::TAU);
        }
        let bob = state.bob_phase.sin() * effects.bob_amplitude * state.bob_weight;

        // Lean into a strafe: moving right leans right, a negative roll.
        let right = Vec2::new(self.yaw.cos(), -self.yaw.sin());
        let sideways = (motor.ground_velocity().dot(right) / effects.walk_speed).clamp(-1.0, 1.0);
        state.roll = ease(state.roll, -effects.tilt * sideways, 10.0, delta);

        let (landings, landing_speed) = motor.landing();
        if landings != state.landings {
            state.landings = landings;
            state.dip_depth =
                effects.landing_dip * (landing_speed / effects.full_dip_speed).clamp(0.0, 1.0);
            state.dip_age = 0.0;
        }
        let dip = if state.dip_age < DIP_SECONDS {
            let progress = state.dip_age / DIP_SECONDS;
            state.dip_age += delta;
            (progress * std::f32::consts::PI).sin() * state.dip_depth
        } else {
            0.0
        };

        state.crouch_drop = ease(state.crouch_drop, motor.crouch_drop(), 12.0, delta);
        (bob - dip - state.crouch_drop, effects.fov + state.fov_boost)
    }

    pub fn yaw(&self) -> f32 {
        self.yaw
    }

    pub fn pitch(&self) -> f32 {
        self.pitch
    }

    /// Turns the view by a mouse movement in points. Moving right turns
    /// right; moving up looks up. No roll, and the pitch stays in its limit.
    pub fn turn(&mut self, points: Vec2) {
        self.yaw -= points.x * RADIANS_PER_POINT * self.sensitivity;
        self.pitch = (self.pitch - points.y * RADIANS_PER_POINT * self.sensitivity)
            .clamp(-self.pitch_limit, self.pitch_limit);
        // Keep the angle small whatever the number of turns.
        self.yaw = (self.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
    }
}

pub struct FirstPersonPlugin;

impl Plugin for FirstPersonPlugin {
    fn build(&self, app: &mut App) {
        // Update: after the character was placed for this frame, before the
        // transforms are sent to the renderer.
        app.add_systems(Update, follow_first_person);
    }
}

#[allow(clippy::type_complexity)]
fn follow_first_person(
    time: Res<Time>,
    look: Res<LookInput>,
    mut cameras: Query<
        (
            &mut FirstPersonCamera,
            &mut Transform,
            &Camera,
            Option<&mut Projection>,
        ),
        Without<CharacterMotor>,
    >,
    mut targets: Query<(&mut Transform, &CharacterMotor)>,
    plain_targets: Query<&GlobalTransform, Without<CharacterMotor>>,
) {
    for (mut view, mut transform, camera, projection) in &mut cameras {
        if !camera.is_active {
            continue;
        }
        view.turn(look.0);
        let Some(target) = view.target else {
            transform.rotation = Quat::from_euler(EulerRot::YXZ, view.yaw, view.pitch, 0.0);
            continue;
        };
        if let Ok((mut body, motor)) = targets.get_mut(target) {
            // The character faces where the player looks, upright.
            body.rotation = Quat::from_rotation_y(view.yaw);
            let mut eyes = view.eye_offset;
            if let Some(effects) = view.effects {
                let (offset, fov) = view.animate(&effects, motor, time.delta_secs());
                eyes += offset;
                if let Some(mut projection) = projection
                    && let Projection::Perspective(perspective) = &mut *projection
                    && (perspective.fov - fov).abs() > 1e-5
                {
                    perspective.fov = fov;
                }
            }
            transform.translation = body.translation + Vec3::Y * eyes;
        } else if let Ok(place) = plain_targets.get(target) {
            transform.translation = place.translation() + Vec3::Y * view.eye_offset;
        }
        transform.rotation = Quat::from_euler(EulerRot::YXZ, view.yaw, view.pitch, view.roll());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera() -> FirstPersonCamera {
        FirstPersonCamera::new(&FirstPersonCameraData::default(), None, 0.9, 0.0)
    }

    #[test]
    fn eye_height_is_measured_from_the_feet() {
        // Eyes at 1.65 m, feet 0.9 m under the origin: 0.75 m above the origin.
        assert!((camera().eye_offset - 0.75).abs() < 1e-6);
    }

    #[test]
    fn mouse_right_turns_right_and_mouse_up_looks_up() {
        let mut view = camera();
        view.turn(Vec2::new(100.0, -40.0));
        assert!(view.yaw() < 0.0, "turning right is a negative yaw around Y");
        assert!(
            view.pitch() > 0.0,
            "the mouse moving up (negative y) looks up"
        );
        let forward = Quat::from_euler(EulerRot::YXZ, view.yaw(), view.pitch(), 0.0) * Vec3::NEG_Z;
        assert!(forward.x > 0.0 && forward.y > 0.0);
    }

    #[test]
    fn pitch_stops_at_its_limit_and_yaw_wraps() {
        let mut view = camera();
        view.turn(Vec2::new(0.0, -100_000.0));
        assert!((view.pitch() - view.pitch_limit).abs() < 1e-6);
        view.turn(Vec2::new(0.0, 200_000.0));
        assert!((view.pitch() + view.pitch_limit).abs() < 1e-6);
        view.turn(Vec2::new(1_000_000.0, 0.0));
        assert!(view.yaw().abs() <= std::f32::consts::PI + 1e-4);
    }

    #[test]
    fn sensitivity_scales_the_turn() {
        let mut slow = camera();
        let mut fast = camera();
        fast.sensitivity = 2.0;
        slow.turn(Vec2::new(10.0, 0.0));
        fast.turn(Vec2::new(10.0, 0.0));
        assert!((fast.yaw() - 2.0 * slow.yaw()).abs() < 1e-6);
    }
}
