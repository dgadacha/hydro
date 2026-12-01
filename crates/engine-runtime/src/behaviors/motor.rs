//! Character Motor: moves an object like a character, through the physics
//! engine's character controller. It receives a [`MoveIntent`] and is the
//! only thing that moves the object: nothing pushes a character through a wall.
//!
//! The simulation runs 60 times a second and the picture can be drawn more
//! often. Between two steps the object is drawn where it would be in between
//! ([`sync_render_pose`]), so a camera that follows it does not stutter.

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use engine_core::components::{CharacterMotorData, FirstPersonControllerData};
use engine_core::first_person::MovementModel;

use super::input::MoveIntent;

/// How a character moves, whatever component described it. The Character
/// Motor and the First Person Controller both come down to this.
#[derive(Debug, Clone, PartialEq)]
pub struct MotorSettings {
    pub walk_speed: f32,
    /// Speed while sprinting; `None` when the character cannot sprint.
    pub sprint_speed: Option<f32>,
    /// `None` when the character cannot crouch.
    pub crouch: Option<Crouch>,
    pub strafe_multiplier: f32,
    pub backward_multiplier: f32,
    pub ground_acceleration: f32,
    pub ground_deceleration: f32,
    pub air_acceleration: f32,
    pub model: MovementModel,
    pub air_speed_limit: f32,
    pub gravity: f32,
    /// Upward speed of a jump; `None` when the character cannot jump.
    pub jump_speed: Option<f32>,
    pub max_fall_speed: f32,
    pub coyote_time: f32,
    pub jump_buffer: f32,
    pub auto_bunny_hop: bool,
}

/// What crouching changes. The capsule gets lower and its feet stay put.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crouch {
    pub speed: f32,
    /// Total height of the capsule standing and crouched, and its radius.
    pub standing_height: f32,
    pub crouched_height: f32,
    pub radius: f32,
}

impl Crouch {
    fn standing(&self) -> Collider {
        Collider::capsule_y(
            (self.standing_height / 2.0 - self.radius).max(0.0),
            self.radius,
        )
    }

    /// A lower capsule whose bottom is where the standing one has it: the
    /// origin of the object does not move when the character crouches.
    fn crouched(&self) -> Collider {
        let bottom = -self.standing_height / 2.0 + self.radius;
        let top = -self.standing_height / 2.0 + self.crouched_height - self.radius;
        Collider::capsule(Vec3::Y * bottom, Vec3::Y * top.max(bottom), self.radius)
    }

    /// The room the head needs to stand up again, slightly thinner than the
    /// character so that a wall it leans on does not keep it down.
    fn headroom(&self) -> Collider {
        let from = -self.standing_height / 2.0 + self.crouched_height - self.radius;
        let to = self.standing_height / 2.0 - self.radius;
        Collider::capsule(Vec3::Y * from, Vec3::Y * to.max(from), self.radius * 0.9)
    }

    /// How far the top of the character comes down.
    pub fn drop(&self) -> f32 {
        self.standing_height - self.crouched_height
    }
}

impl From<&CharacterMotorData> for MotorSettings {
    /// The Character Motor has one acceleration for everything, and its
    /// jump is off when its speed is 0.
    fn from(data: &CharacterMotorData) -> Self {
        Self {
            walk_speed: data.speed,
            sprint_speed: Some(data.sprint_speed),
            crouch: None,
            strafe_multiplier: 1.0,
            backward_multiplier: 1.0,
            ground_acceleration: data.acceleration,
            ground_deceleration: data.acceleration,
            air_acceleration: data.acceleration,
            model: MovementModel::Standard,
            air_speed_limit: f32::INFINITY,
            gravity: data.gravity,
            jump_speed: (data.jump_speed > 0.0).then_some(data.jump_speed),
            max_fall_speed: f32::INFINITY,
            coyote_time: 0.0,
            jump_buffer: 0.15,
            auto_bunny_hop: false,
        }
    }
}

impl From<&FirstPersonControllerData> for MotorSettings {
    fn from(data: &FirstPersonControllerData) -> Self {
        let (m, j, c) = (&data.movement, &data.jump, &data.collision);
        Self {
            walk_speed: m.walk_speed,
            sprint_speed: m.sprint.then_some(m.sprint_speed),
            crouch: m.crouch.then_some(Crouch {
                speed: m.crouch_speed,
                standing_height: c.height,
                crouched_height: c.crouch_height,
                radius: c.radius,
            }),
            strafe_multiplier: m.strafe_multiplier,
            backward_multiplier: m.backward_multiplier,
            ground_acceleration: m.ground_acceleration,
            ground_deceleration: m.ground_deceleration,
            air_acceleration: m.air_acceleration,
            model: m.model,
            air_speed_limit: m.air_speed_limit,
            gravity: j.gravity,
            jump_speed: j.enabled.then_some(j.velocity),
            max_fall_speed: j.max_fall_speed,
            coyote_time: j.coyote_time,
            jump_buffer: j.buffer,
            auto_bunny_hop: j.auto_bunny_hop,
        }
    }
}

/// Runtime state of a character: the `CharacterMotor` component, or the
/// motor of a `FirstPersonController`.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct CharacterMotor {
    pub settings: MotorSettings,
    /// Name of the scene component this motor comes from.
    pub source: &'static str,
    /// Speed on the ground plane (x, z) in m/s.
    horizontal: Vec2,
    /// Upward speed in m/s.
    vertical: f32,
    grounded: bool,
    crouched: bool,
    sprinting: bool,
    /// Seconds since the character last stood on the ground.
    since_grounded: f32,
    /// It jumped and has not landed since: no second jump on coyote time.
    jumped: bool,
    /// A jump was asked and waits for the ground, for this many seconds more.
    pending_jump: Option<f32>,
    /// Number of landings, and how fast the last one came down, in m/s.
    landings: u32,
    landing_speed: f32,
    /// What the last step asked of the controller, to compare with what it got.
    asked: Vec3,
    /// Movement on the ground plane really made at the last step, in m/s.
    measured: Vec2,
}

impl CharacterMotor {
    pub fn new(settings: MotorSettings, source: &'static str) -> Self {
        Self {
            settings,
            source,
            horizontal: Vec2::ZERO,
            vertical: 0.0,
            grounded: false,
            crouched: false,
            sprinting: false,
            since_grounded: f32::INFINITY,
            jumped: false,
            pending_jump: None,
            landings: 0,
            landing_speed: 0.0,
            asked: Vec3::ZERO,
            measured: Vec2::ZERO,
        }
    }

    pub fn is_grounded(&self) -> bool {
        self.grounded
    }

    pub fn is_crouched(&self) -> bool {
        self.crouched
    }

    /// Sprinting and moving.
    pub fn is_sprinting(&self) -> bool {
        self.sprinting
    }

    /// Speed on the ground plane really reached, in m/s. Zero against a wall.
    pub fn ground_speed(&self) -> f32 {
        self.measured.length()
    }

    /// Movement on the ground plane really made, in world space (x, z), in m/s.
    pub fn ground_velocity(&self) -> Vec2 {
        self.measured
    }

    pub fn vertical_speed(&self) -> f32 {
        self.vertical
    }

    /// How far the top of the character is under its standing height.
    pub fn crouch_drop(&self) -> f32 {
        match (self.crouched, self.settings.crouch) {
            (true, Some(crouch)) => crouch.drop(),
            _ => 0.0,
        }
    }

    /// How many times it landed, and how fast the last time, in m/s.
    pub fn landing(&self) -> (u32, f32) {
        (self.landings, self.landing_speed)
    }

    /// Stops the character where it is. Used when it is moved somewhere else.
    pub fn halt(&mut self) {
        self.horizontal = Vec2::ZERO;
        self.vertical = 0.0;
        self.asked = Vec3::ZERO;
        self.measured = Vec2::ZERO;
        self.pending_jump = None;
    }
}

/// The components the physics engine needs to move a character.
pub fn controller_bundle(step_height: f32, slope_limit: f32) -> impl Bundle {
    (
        // The motor owns the body: a character is moved, never pushed around.
        RigidBody::KinematicPositionBased,
        KinematicCharacterController {
            up: Vec3::Y,
            offset: CharacterLength::Absolute(0.02),
            slide: true,
            autostep: (step_height > 0.0).then_some(CharacterAutostep {
                max_height: CharacterLength::Absolute(step_height),
                min_width: CharacterLength::Absolute(0.2),
                include_dynamic_bodies: false,
            }),
            max_slope_climb_angle: slope_limit,
            min_slope_slide_angle: slope_limit,
            snap_to_ground: Some(CharacterLength::Absolute(0.2)),
            // Triggers are crossed, not bumped into.
            filter_flags: QueryFilterFlags::EXCLUDE_SENSORS,
            apply_impulse_to_dynamic_bodies: true,
            ..default()
        },
        // A kinematic body meeting a fixed trigger is reported too.
        ActiveCollisionTypes::default() | ActiveCollisionTypes::KINEMATIC_STATIC,
        ActiveEvents::COLLISION_EVENTS,
        MoveIntent::default(),
        PhysicsPose::default(),
    )
}

/// Where the simulation put the object at the last two steps.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct PhysicsPose {
    previous: Vec3,
    current: Vec3,
    known: bool,
}

impl PhysicsPose {
    /// Forgets the past after a teleport: no gliding from the old place.
    pub fn reset(&mut self, position: Vec3) {
        self.previous = position;
        self.current = position;
        self.known = true;
    }
}

pub struct MotorPlugin;

impl Plugin for MotorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedFirst, restore_physics_pose)
            .add_systems(
                FixedUpdate,
                (read_controller_output, drive_motors)
                    .chain()
                    .before(PhysicsSet::SyncBackend),
            )
            .add_systems(FixedLast, record_physics_pose)
            // After the fixed steps of this frame, before anything draws or follows.
            .add_systems(
                RunFixedMainLoop,
                sync_render_pose.in_set(RunFixedMainLoopSystems::AfterFixedMainLoop),
            );
    }
}

/// Before a step: put the object back exactly where the simulation left it.
fn restore_physics_pose(mut poses: Query<(&PhysicsPose, &mut Transform)>) {
    for (pose, mut transform) in &mut poses {
        if pose.known {
            transform.translation = pose.current;
        }
    }
}

fn record_physics_pose(mut poses: Query<(&mut PhysicsPose, &Transform)>) {
    for (mut pose, transform) in &mut poses {
        pose.previous = if pose.known {
            pose.current
        } else {
            transform.translation
        };
        pose.current = transform.translation;
        pose.known = true;
    }
}

/// Between two steps: draw the object part of the way.
fn sync_render_pose(time: Res<Time<Fixed>>, mut poses: Query<(&PhysicsPose, &mut Transform)>) {
    let fraction = time.overstep_fraction();
    for (pose, mut transform) in &mut poses {
        if pose.known {
            transform.translation = pose.previous.lerp(pose.current, fraction);
        }
    }
}

/// What the controller did with the last request: is the character on the
/// ground, did a wall or a ceiling stop it.
fn read_controller_output(
    time: Res<Time>,
    mut motors: Query<(&mut CharacterMotor, &KinematicCharacterControllerOutput)>,
) {
    let delta = time.delta_secs();
    if delta <= 0.0 {
        return;
    }
    for (mut motor, output) in &mut motors {
        // Rising from a jump is not standing: at the very start of a slow
        // jump the feet are still within reach of the ground and the
        // controller would say "grounded", which ended the jump there.
        let grounded = output.grounded && motor.vertical <= 0.0;
        if grounded && !motor.grounded && motor.vertical < 0.0 {
            motor.landings = motor.landings.wrapping_add(1);
            motor.landing_speed = -motor.vertical;
        }
        motor.grounded = grounded;
        let moved = output.effective_translation;
        // The speed really reached: a wall brings it to zero. The speed asked
        // for is kept, because a character must keep pushing to get over the
        // edge of a step.
        motor.measured = Vec2::new(moved.x, moved.z) / delta;
        // Head against a ceiling: stop rising.
        if motor.vertical > 0.0 && moved.y < motor.asked.y * 0.5 {
            motor.vertical = 0.0;
        }
        if grounded && motor.vertical < 0.0 {
            motor.vertical = 0.0;
        }
    }
}

/// The direction asked, with what goes sideways and backward slowed down.
/// The direction is at most 1 long before the multipliers and is not
/// stretched back afterward: a diagonal is never faster than forward.
fn scaled_direction(intent: &MoveIntent, settings: &MotorSettings) -> Vec2 {
    let direction = intent.direction.clamp_length_max(1.0);
    let Some(facing) = intent.facing.try_normalize() else {
        return direction;
    };
    let right = Vec2::new(-facing.y, facing.x);
    let mut forward = direction.dot(facing);
    if forward < 0.0 {
        forward *= settings.backward_multiplier;
    }
    facing * forward + right * direction.dot(right) * settings.strafe_multiplier
}

/// Standard model: the speed goes toward the speed asked.
fn approach(current: Vec2, wanted: Vec2, on_ground: bool, s: &MotorSettings, delta: f32) -> Vec2 {
    let rate = if !on_ground {
        s.air_acceleration
    } else if wanted.length() + 1e-3 < current.length() || wanted.dot(current) < 0.0 {
        s.ground_deceleration
    } else {
        s.ground_acceleration
    };
    let step = rate * delta;
    let gap = wanted - current;
    if gap.length() <= step {
        wanted
    } else {
        current + gap.normalize() * step
    }
}

/// Arena model. On the ground, friction takes away what does not go the
/// way asked, then speed is added along the direction asked. In the air
/// nothing slows the character down, and speed is only added for the part
/// of the direction asked it does not already have: turning while strafing
/// gains speed, up to the air speed limit.
fn arena(current: Vec2, wanted: Vec2, on_ground: bool, s: &MotorSettings, delta: f32) -> Vec2 {
    let wish_speed = wanted.length();
    let wish = wanted.normalize_or_zero();
    let mut velocity = current;
    if on_ground {
        let drop = s.ground_deceleration * delta;
        let along = velocity.dot(wish);
        let aside = velocity - wish * along;
        let aside = aside.normalize_or_zero() * (aside.length() - drop).max(0.0);
        // Faster than asked along the way asked: that is slowed down too.
        let along = if along > wish_speed {
            (along - drop).max(wish_speed)
        } else {
            along
        };
        velocity = wish * along + aside;
    }
    let missing = wish_speed - velocity.dot(wish);
    if missing <= 0.0 {
        return velocity;
    }
    let rate = if on_ground {
        s.ground_acceleration
    } else {
        s.air_acceleration
    };
    let faster = velocity + wish * (rate * delta).min(missing);
    if on_ground {
        faster
    } else {
        // Steering never goes beyond the limit, and never takes speed away.
        faster.clamp_length_max(s.air_speed_limit.max(velocity.length()))
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn drive_motors(
    time: Res<Time>,
    physics: ReadRapierContext,
    mut motors: Query<(
        Entity,
        &Transform,
        &mut CharacterMotor,
        &mut MoveIntent,
        &mut KinematicCharacterController,
        Option<&mut Collider>,
    )>,
) {
    let delta = time.delta_secs();
    for (entity, transform, mut motor, mut intent, mut controller, collider) in &mut motors {
        let motor = &mut *motor;
        let settings = motor.settings.clone();

        // Posture. Standing up needs room above the head.
        if let (Some(crouch), Some(mut collider)) = (settings.crouch, collider) {
            if intent.crouch && !motor.crouched {
                *collider = crouch.crouched();
                motor.crouched = true;
            } else if !intent.crouch && motor.crouched {
                let mut blocked = false;
                if let Ok(context) = physics.single() {
                    let filter = QueryFilter::new()
                        .exclude_sensors()
                        .exclude_collider(entity)
                        .exclude_rigid_body(entity);
                    context.intersect_shape(
                        transform.translation,
                        Quat::IDENTITY,
                        &crouch.headroom(),
                        filter,
                        |_, _| {
                            blocked = true;
                            false
                        },
                    );
                }
                if !blocked {
                    *collider = crouch.standing();
                    motor.crouched = false;
                }
            }
        }

        // Jump. A press is kept until a step has looked at it once, then
        // for the time of the buffer; it is used once.
        if motor.grounded {
            motor.since_grounded = 0.0;
            if motor.vertical <= 0.0 {
                motor.jumped = false;
            }
        } else {
            motor.since_grounded += delta;
        }
        if std::mem::take(&mut intent.jump_pressed) {
            motor.pending_jump = Some(settings.jump_buffer);
        }
        let asks = motor.pending_jump.is_some() || (settings.auto_bunny_hop && intent.jump_held);
        let may = !motor.jumped
            && (motor.grounded || motor.since_grounded <= settings.coyote_time + 1e-4);
        let was_grounded = motor.grounded;
        let mut jumping = false;
        if let (true, true, Some(speed)) = (asks, may, settings.jump_speed) {
            motor.vertical = speed;
            motor.grounded = false;
            motor.jumped = true;
            motor.pending_jump = None;
            jumping = true;
        } else if let Some(left) = motor.pending_jump {
            motor.pending_jump = (left > 0.0).then_some(left - delta);
        }

        // Speed on the ground plane.
        let direction = scaled_direction(&intent, &settings);
        let moving = direction.length_squared() > 1e-6;
        let sprint = settings
            .sprint_speed
            .filter(|_| intent.sprint && !motor.crouched);
        motor.sprinting = sprint.is_some() && moving;
        let top = match (motor.crouched, settings.crouch, sprint) {
            (true, Some(crouch), _) => crouch.speed,
            (_, _, Some(speed)) => speed,
            _ => settings.walk_speed,
        };
        let wanted = direction * top;
        // The step of a jump is already in the air: no friction on a bunny hop.
        let on_ground = was_grounded && !jumping;
        motor.horizontal = match settings.model {
            MovementModel::Standard => {
                approach(motor.horizontal, wanted, on_ground, &settings, delta)
            }
            MovementModel::Arena => arena(motor.horizontal, wanted, on_ground, &settings, delta),
        };

        // Gravity, once per step. The height moved is the average of the
        // speed before and after: with a constant gravity that is exact, so
        // a jump reaches v² / 2g whatever the step.
        let before = motor.vertical;
        motor.vertical = (motor.vertical - settings.gravity * delta).max(-settings.max_fall_speed);
        // On the ground the controller's own snapping keeps contact on slopes
        // and steps. Pushing down as well made it lose a whole step of
        // movement now and then, a stutter the player could feel.
        let vertical = if motor.grounded && before <= 0.0 {
            0.0
        } else {
            (before + motor.vertical) / 2.0
        };
        motor.asked = Vec3::new(motor.horizontal.x, vertical, motor.horizontal.y) * delta;
        controller.translation = Some(motor.asked);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine_core::first_person::FirstPersonPreset;

    const STEP: f32 = 1.0 / 60.0;

    fn settings(preset: FirstPersonPreset) -> MotorSettings {
        MotorSettings::from(&FirstPersonControllerData::preset(preset))
    }

    #[test]
    fn arena_air_strafing_gains_speed_up_to_the_limit_and_no_further() {
        let s = settings(FirstPersonPreset::Arena);
        assert_eq!(s.air_speed_limit, 16.0);
        // In the air at walking speed, asking for a direction 45° off the
        // way it goes: forward and strafe held, the view following the
        // movement. Speed is added along the direction asked until the part
        // of the speed along it reaches walking speed: 8 / cos 45° = 11.3 m/s.
        let turned = |velocity: Vec2, degrees: f32| {
            Vec2::from_angle(degrees.to_radians()).rotate(velocity.normalize()) * s.walk_speed
        };
        let mut velocity = Vec2::new(0.0, -8.0);
        for _ in 0..120 {
            velocity = arena(velocity, turned(velocity, 45.0), false, &s, STEP);
        }
        assert!(
            (velocity.length() - 8.0 / 45.0_f32.to_radians().cos()).abs() < 0.05,
            "it gains speed: {}",
            velocity.length()
        );
        // Asking further to the side gains more, up to the limit and no further.
        let mut fastest = 0.0_f32;
        for _ in 0..600 {
            velocity = arena(velocity, turned(velocity, 80.0), false, &s, STEP);
            fastest = fastest.max(velocity.length());
        }
        assert!(
            (fastest - 16.0).abs() < 1e-3,
            "and stops at the limit: {fastest}"
        );

        // A speed above the limit is kept, steering or not.
        let fast = Vec2::new(0.0, -25.0);
        assert_eq!(arena(fast, Vec2::ZERO, false, &s, STEP), fast);
        let steered = arena(fast, Vec2::new(8.0, 0.0), false, &s, STEP);
        assert!(
            (steered.length() - 25.0).abs() < 1e-3,
            "{}",
            steered.length()
        );

        // Asking for the way it already goes adds nothing in the air.
        let forward = Vec2::new(0.0, -8.0);
        assert_eq!(arena(forward, forward, false, &s, STEP), forward);
    }

    #[test]
    fn arena_on_the_ground_speeds_up_at_its_acceleration_and_friction_stops_it() {
        let s = settings(FirstPersonPreset::Arena);
        let wanted = Vec2::new(0.0, -8.0);
        // 80 m/s²: 8 m/s in six steps, and no more.
        let mut velocity = Vec2::ZERO;
        for _ in 0..3 {
            velocity = arena(velocity, wanted, true, &s, STEP);
        }
        assert!(
            (velocity.length() - 4.0).abs() < 1e-3,
            "{}",
            velocity.length()
        );
        for _ in 0..60 {
            velocity = arena(velocity, wanted, true, &s, STEP);
        }
        assert!((velocity.length() - 8.0).abs() < 1e-3);
        // No key: 60 m/s² of friction.
        velocity = arena(velocity, Vec2::ZERO, true, &s, STEP);
        assert!((velocity.length() - 7.0).abs() < 1e-3);
        // Turning on the spot: the old direction is rubbed off, not kept.
        let mut velocity = Vec2::new(0.0, -8.0);
        for _ in 0..30 {
            velocity = arena(velocity, Vec2::new(8.0, 0.0), true, &s, STEP);
        }
        assert!(velocity.distance(Vec2::new(8.0, 0.0)) < 1e-3, "{velocity}");
        // Landing faster than walking speed: slowed down to it, not below.
        let mut velocity = Vec2::new(0.0, -14.0);
        for _ in 0..60 {
            velocity = arena(velocity, wanted, true, &s, STEP);
        }
        assert!((velocity.length() - 8.0).abs() < 1e-3);
    }

    #[test]
    fn standard_never_changes_speed_in_the_air_without_air_acceleration() {
        let s = settings(FirstPersonPreset::Retro);
        let velocity = Vec2::new(3.0, -8.0);
        assert_eq!(approach(velocity, Vec2::ZERO, false, &s, STEP), velocity);
        assert_eq!(
            approach(velocity, Vec2::new(-12.0, 0.0), false, &s, STEP),
            velocity
        );
        // On the ground it stops at once: 100 m/s².
        assert!(approach(velocity, Vec2::ZERO, true, &s, 0.1).length() < 1e-3);
    }

    #[test]
    fn multipliers_apply_to_the_parts_of_the_direction_and_do_not_stretch_it() {
        let s = settings(FirstPersonPreset::Modern);
        let facing = Vec2::new(0.0, -1.0);
        let intent = |x: f32, forward: f32| MoveIntent {
            direction: Vec2::new(x, -forward).clamp_length_max(1.0),
            facing,
            ..default()
        };
        assert!((scaled_direction(&intent(0.0, 1.0), &s).length() - 1.0).abs() < 1e-6);
        assert!((scaled_direction(&intent(1.0, 0.0), &s).length() - 0.9).abs() < 1e-6);
        assert!((scaled_direction(&intent(0.0, -1.0), &s).length() - 0.8).abs() < 1e-6);
        assert!(scaled_direction(&intent(1.0, 1.0), &s).length() < 1.0);
        // Without a facing there is no forward: the direction is used as it is.
        let plain = MoveIntent {
            direction: Vec2::new(1.0, 0.0),
            ..default()
        };
        assert_eq!(scaled_direction(&plain, &s), Vec2::new(1.0, 0.0));
    }

    #[test]
    fn the_character_motor_keeps_its_old_behavior() {
        let s = MotorSettings::from(&CharacterMotorData::default());
        assert_eq!(s.sprint_speed, Some(8.0));
        assert_eq!(s.ground_deceleration, s.ground_acceleration);
        assert_eq!(s.air_acceleration, s.ground_acceleration);
        assert!(s.crouch.is_none() && s.coyote_time == 0.0);
        let no_jump = CharacterMotorData {
            jump_speed: 0.0,
            ..default()
        };
        assert!(MotorSettings::from(&no_jump).jump_speed.is_none());
    }

    #[test]
    fn the_crouched_capsule_keeps_its_feet_and_loses_its_head() {
        let crouch = settings(FirstPersonPreset::Modern).crouch.unwrap();
        assert!((crouch.drop() - 0.7).abs() < 1e-6);
        let standing = crouch.standing().raw.compute_local_aabb();
        let crouched = crouch.crouched().raw.compute_local_aabb();
        assert!((standing.mins.y + 0.9).abs() < 1e-5 && (standing.maxs.y - 0.9).abs() < 1e-5);
        assert!((crouched.mins.y + 0.9).abs() < 1e-5, "same feet");
        assert!((crouched.maxs.y - 0.2).abs() < 1e-5, "1.1 m tall");
        // The room needed to stand up: inside the standing capsule, up to
        // its top, and starting inside the crouched one.
        let room = crouch.headroom().raw.compute_local_aabb();
        assert!(room.maxs.y < 0.9 && room.maxs.y > 0.85, "{room:?}");
        assert!(room.mins.y > -0.9 && room.mins.y < 0.2, "{room:?}");
        assert!(room.maxs.x < 0.3);
    }
}
