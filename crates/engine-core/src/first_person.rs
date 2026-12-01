//! Data of the First Person Controller and its presets.
//!
//! One component describes a whole first person character: how it moves,
//! jumps, what its camera does and how big it is. A preset is a named set of
//! these values; every preset runs on the same controller.
//!
//! Units: meters, seconds, radians.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::components::{ComponentData, to_value};

/// A named set of values, or `Custom` once a value was changed by hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FirstPersonPreset {
    Tactical,
    #[default]
    Modern,
    Arena,
    Realistic,
    Retro,
    Custom,
}

impl FirstPersonPreset {
    /// The presets that carry values, in the order they are listed.
    pub const NAMED: [Self; 5] = [
        Self::Tactical,
        Self::Modern,
        Self::Arena,
        Self::Realistic,
        Self::Retro,
    ];

    /// The text stored in scene files.
    pub fn key(self) -> &'static str {
        match self {
            Self::Tactical => "tactical",
            Self::Modern => "modern",
            Self::Arena => "arena",
            Self::Realistic => "realistic",
            Self::Retro => "retro",
            Self::Custom => "custom",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Tactical => "Tactical",
            Self::Modern => "Modern",
            Self::Arena => "Arena",
            Self::Realistic => "Realistic",
            Self::Retro => "Retro",
            Self::Custom => "Custom",
        }
    }

    /// Whether the preset can be chosen today. The others are announced as
    /// coming soon: their values stay in the table, and a scene that already
    /// uses one keeps working, but it cannot be chosen in the editor. Only
    /// Modern is supported while the First Person template is being
    /// validated (docs/PLAN.md).
    pub fn is_available(self) -> bool {
        matches!(self, Self::Modern | Self::Custom)
    }
}

/// How the speed on the ground plane follows what the player asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MovementModel {
    /// The speed goes toward the speed asked, at the acceleration that applies.
    #[default]
    Standard,
    /// Speed is added along the direction asked, friction only slows the
    /// character on the ground, and nothing slows it in the air. Turning
    /// while strafing in the air gains speed.
    Arena,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MovementData {
    /// Speed on the ground in m/s.
    pub walk_speed: f32,
    pub sprint: bool,
    pub sprint_speed: f32,
    pub crouch: bool,
    pub crouch_speed: f32,
    /// Multiplies the sideways part of the movement.
    pub strafe_multiplier: f32,
    /// Multiplies the backward part of the movement.
    pub backward_multiplier: f32,
    /// How fast the character speeds up on the ground, in m/s².
    pub ground_acceleration: f32,
    /// How fast it slows down on the ground, in m/s².
    pub ground_deceleration: f32,
    /// How fast its speed changes in the air, in m/s². 0 keeps the speed it
    /// left the ground with.
    pub air_acceleration: f32,
    pub model: MovementModel,
    /// Arena only: the speed that steering in the air cannot go beyond, in
    /// m/s. A speed already above it is kept.
    pub air_speed_limit: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct JumpData {
    pub enabled: bool,
    /// Downward acceleration in m/s². Applies whether jumping is on or not.
    pub gravity: f32,
    /// Upward speed a jump gives, in m/s.
    pub velocity: f32,
    /// Fastest fall, in m/s.
    pub max_fall_speed: f32,
    /// Seconds after walking off an edge during which a jump still works.
    pub coyote_time: f32,
    /// Seconds a jump pressed too early waits for the ground.
    pub buffer: f32,
    /// Holding the jump key jumps again on every landing.
    pub auto_bunny_hop: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ViewData {
    /// Vertical field of view in radians.
    pub fov_y: f32,
    /// Whether the field of view changes with what the character does.
    pub fov_effects: bool,
    /// Added to the field of view while sprinting, in radians.
    pub sprint_fov_boost: f32,
    /// Height of the eyes above the feet, in meters.
    pub eye_height: f32,
    pub head_bob: bool,
    /// How far the view moves up and down while walking, in meters.
    pub head_bob_amplitude: f32,
    /// Bobs per second at walking speed.
    pub head_bob_frequency: f32,
    pub tilt: bool,
    /// How far the view leans when strafing at walking speed, in radians.
    pub tilt_angle: f32,
    /// How far the view dips on landing, in meters. 0 for none.
    pub landing_dip: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CollisionData {
    /// Total height of the capsule, caps included.
    pub height: f32,
    pub radius: f32,
    /// Total height while crouched. The feet stay where they are.
    pub crouch_height: f32,
    /// Tallest step climbed without jumping.
    pub step_height: f32,
    /// Steepest slope climbed, in radians.
    pub slope_limit: f32,
}

/// A whole first person character on one object: it reads the player's
/// keys, moves the object and drives the camera it is given.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FirstPersonControllerData {
    pub preset: FirstPersonPreset,
    /// The named preset the values started from. `Reset to Preset` goes back to it.
    pub based_on: FirstPersonPreset,
    /// The camera object that shows what the character sees.
    pub camera: Option<uuid::Uuid>,
    /// Multiplies how far the view turns for a given mouse movement.
    pub sensitivity: f32,
    /// How far up and down the view can turn, in radians.
    pub pitch_limit: f32,
    pub movement: MovementData,
    pub jump: JumpData,
    pub view: ViewData,
    pub collision: CollisionData,
}

/// The parts of the data a preset sets. The camera, the sensitivity and the
/// on/off switch belong to the scene and to the player, not to a preset.
pub const PRESET_OWNED: [&str; 4] = ["movement", "jump", "view", "collision"];

struct Row {
    walk: f32,
    sprint: Option<f32>,
    crouch: Option<(f32, f32)>,
    strafe: f32,
    backward: f32,
    accelerate: f32,
    decelerate: f32,
    air: f32,
    gravity: f32,
    jump: Option<f32>,
    max_fall: f32,
    coyote: f32,
    buffer: f32,
    fov: f32,
    fov_boost: f32,
    bob: (f32, f32),
    tilt: f32,
    dip: f32,
    step: f32,
    slope: f32,
}

impl FirstPersonControllerData {
    /// The values of a named preset. `Custom` has none of its own: it gives Modern.
    pub fn preset(preset: FirstPersonPreset) -> Self {
        use FirstPersonPreset::{Arena, Custom, Modern, Realistic, Retro, Tactical};
        let row = match preset {
            Tactical => Row {
                walk: 4.5,
                sprint: None,
                crouch: Some((1.8, 1.2)),
                strafe: 1.0,
                backward: 1.0,
                accelerate: 45.0,
                decelerate: 60.0,
                air: 5.0,
                gravity: 22.0,
                jump: Some(5.0),
                max_fall: 50.0,
                coyote: 0.0,
                buffer: 0.05,
                fov: 60.0,
                fov_boost: 0.0,
                bob: (0.01, 1.8),
                tilt: 0.0,
                dip: 0.02,
                step: 0.3,
                slope: 45.0,
            },
            Modern | Custom => Row {
                walk: 5.0,
                sprint: Some(7.5),
                crouch: Some((2.0, 1.1)),
                strafe: 0.9,
                backward: 0.8,
                accelerate: 35.0,
                decelerate: 45.0,
                air: 8.0,
                gravity: 20.0,
                jump: Some(5.5),
                max_fall: 50.0,
                coyote: 0.08,
                buffer: 0.1,
                fov: 65.0,
                fov_boost: 8.0,
                bob: (0.025, 2.0),
                tilt: 1.5,
                dip: 0.05,
                step: 0.35,
                slope: 45.0,
            },
            Arena => Row {
                walk: 8.0,
                sprint: None,
                crouch: Some((3.0, 1.1)),
                strafe: 1.0,
                backward: 1.0,
                accelerate: 80.0,
                decelerate: 60.0,
                air: 20.0,
                gravity: 20.0,
                jump: Some(7.0),
                max_fall: 60.0,
                coyote: 0.1,
                buffer: 0.15,
                fov: 80.0,
                fov_boost: 0.0,
                bob: (0.0, 0.0),
                tilt: 2.0,
                dip: 0.0,
                step: 0.4,
                slope: 50.0,
            },
            Realistic => Row {
                walk: 2.5,
                sprint: Some(5.5),
                crouch: Some((1.2, 1.2)),
                strafe: 0.75,
                backward: 0.65,
                accelerate: 15.0,
                decelerate: 20.0,
                air: 1.0,
                gravity: 9.81,
                jump: Some(3.0),
                max_fall: 55.0,
                coyote: 0.0,
                buffer: 0.0,
                fov: 60.0,
                fov_boost: 3.0,
                bob: (0.035, 1.6),
                tilt: 0.5,
                dip: 0.06,
                step: 0.25,
                slope: 35.0,
            },
            Retro => Row {
                walk: 8.0,
                sprint: Some(12.0),
                crouch: None,
                strafe: 1.0,
                backward: 1.0,
                accelerate: 100.0,
                decelerate: 100.0,
                air: 0.0,
                gravity: 20.0,
                jump: None,
                max_fall: 50.0,
                coyote: 0.0,
                buffer: 0.0,
                fov: 75.0,
                fov_boost: 0.0,
                bob: (0.04, 2.5),
                tilt: 0.0,
                dip: 0.0,
                step: 0.4,
                slope: 45.0,
            },
        };
        let arena = preset == Arena;
        // A feature that is off keeps a usable value, for when it is switched on.
        let (crouch_speed, crouch_height) = row.crouch.unwrap_or((row.walk * 0.4, 1.1));
        Self {
            preset,
            based_on: if preset == Custom { Modern } else { preset },
            camera: None,
            sensitivity: 1.0,
            pitch_limit: 85.0_f32.to_radians(),
            movement: MovementData {
                walk_speed: row.walk,
                sprint: row.sprint.is_some(),
                sprint_speed: row.sprint.unwrap_or(row.walk * 1.5),
                crouch: row.crouch.is_some(),
                crouch_speed,
                strafe_multiplier: row.strafe,
                backward_multiplier: row.backward,
                ground_acceleration: row.accelerate,
                ground_deceleration: row.decelerate,
                air_acceleration: row.air,
                model: if arena {
                    MovementModel::Arena
                } else {
                    MovementModel::Standard
                },
                air_speed_limit: row.walk * 2.0,
            },
            jump: JumpData {
                enabled: row.jump.is_some(),
                gravity: row.gravity,
                velocity: row.jump.unwrap_or(5.5),
                max_fall_speed: row.max_fall,
                coyote_time: row.coyote,
                buffer: row.buffer,
                auto_bunny_hop: arena,
            },
            view: ViewData {
                fov_y: row.fov.to_radians(),
                fov_effects: row.fov_boost > 0.0,
                sprint_fov_boost: row.fov_boost.to_radians(),
                eye_height: 1.65,
                head_bob: row.bob.0 > 0.0,
                head_bob_amplitude: row.bob.0,
                head_bob_frequency: row.bob.1,
                tilt: row.tilt > 0.0,
                tilt_angle: row.tilt.to_radians(),
                landing_dip: row.dip,
            },
            collision: CollisionData {
                height: 1.8,
                radius: 0.3,
                crouch_height,
                step_height: row.step,
                slope_limit: row.slope.to_radians(),
            },
        }
    }

    /// What a preset sets, as stored in a scene: the `PRESET_OWNED` parts only.
    pub fn preset_values(preset: FirstPersonPreset) -> Value {
        let data = to_value(&Self::preset(preset));
        let mut owned = serde_json::Map::new();
        for key in PRESET_OWNED {
            owned.insert(key.to_owned(), data[key].clone());
        }
        Value::Object(owned)
    }

    /// Height a jump reaches on flat ground, in meters: v² / 2g.
    pub fn jump_height(&self) -> f32 {
        self.jump.velocity * self.jump.velocity / (2.0 * self.jump.gravity)
    }

    /// Time a jump lasts on flat ground, in seconds: 2v / g.
    pub fn jump_duration(&self) -> f32 {
        2.0 * self.jump.velocity / self.jump.gravity
    }
}

impl Default for MovementData {
    fn default() -> Self {
        FirstPersonControllerData::default().movement
    }
}

impl Default for JumpData {
    fn default() -> Self {
        FirstPersonControllerData::default().jump
    }
}

impl Default for ViewData {
    fn default() -> Self {
        FirstPersonControllerData::default().view
    }
}

impl Default for CollisionData {
    fn default() -> Self {
        FirstPersonControllerData::default().collision
    }
}

impl Default for FirstPersonControllerData {
    fn default() -> Self {
        Self::preset(FirstPersonPreset::Modern)
    }
}

fn at_least_zero(label: &str, value: f32) -> Result<(), String> {
    if value.is_finite() && value >= 0.0 {
        Ok(())
    } else {
        Err(format!("{label} must be 0 or more"))
    }
}

fn above_zero(label: &str, value: f32) -> Result<(), String> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(format!("{label} must be greater than 0"))
    }
}

fn angle(label: &str, value: f32, max_degrees: f32) -> Result<(), String> {
    if value.is_finite() && (0.0..=max_degrees.to_radians() + 1e-4).contains(&value) {
        Ok(())
    } else {
        Err(format!(
            "{label} must be between 0 and {max_degrees} degrees"
        ))
    }
}

impl ComponentData for FirstPersonControllerData {
    const NAME: &'static str = "FirstPersonController";

    fn validate(&self) -> Result<(), String> {
        if self.based_on == FirstPersonPreset::Custom {
            return Err("basedOn must be a named preset".into());
        }
        above_zero("sensitivity", self.sensitivity)?;
        angle("pitchLimit", self.pitch_limit, 89.0)?;

        let m = &self.movement;
        for (label, value) in [
            ("walkSpeed", m.walk_speed),
            ("sprintSpeed", m.sprint_speed),
            ("crouchSpeed", m.crouch_speed),
            ("airAcceleration", m.air_acceleration),
            ("airSpeedLimit", m.air_speed_limit),
        ] {
            at_least_zero(label, value)?;
        }
        for (label, value) in [
            ("strafeMultiplier", m.strafe_multiplier),
            ("backwardMultiplier", m.backward_multiplier),
        ] {
            if !(value.is_finite() && (0.0..=2.0).contains(&value)) {
                return Err(format!("{label} must be between 0 and 2"));
            }
        }
        above_zero("groundAcceleration", m.ground_acceleration)?;
        above_zero("groundDeceleration", m.ground_deceleration)?;

        let j = &self.jump;
        above_zero("gravity", j.gravity)?;
        above_zero("maxFallSpeed", j.max_fall_speed)?;
        at_least_zero("jump velocity", j.velocity)?;
        at_least_zero("coyoteTime", j.coyote_time)?;
        at_least_zero("jump buffer", j.buffer)?;

        let v = &self.view;
        if !(v.fov_y.is_finite() && v.fov_y > 0.0) {
            return Err("fovY must be greater than 0".into());
        }
        angle("sprintFovBoost", v.sprint_fov_boost, 60.0)?;
        if v.fov_y + v.sprint_fov_boost >= 179.0_f32.to_radians() {
            return Err("fovY and sprintFovBoost must stay under 179 degrees together".into());
        }
        at_least_zero("eyeHeight", v.eye_height)?;
        at_least_zero("headBobAmplitude", v.head_bob_amplitude)?;
        at_least_zero("headBobFrequency", v.head_bob_frequency)?;
        angle("tiltAngle", v.tilt_angle, 45.0)?;
        at_least_zero("landingDip", v.landing_dip)?;

        let c = &self.collision;
        above_zero("radius", c.radius)?;
        if !(c.height.is_finite() && c.height >= 2.0 * c.radius) {
            return Err("height must be at least twice the radius".into());
        }
        if !(c.crouch_height.is_finite()
            && c.crouch_height >= 2.0 * c.radius
            && c.crouch_height <= c.height)
        {
            return Err("crouchHeight must be between twice the radius and the height".into());
        }
        at_least_zero("stepHeight", c.step_height)?;
        angle("slopeLimit", c.slope_limit, 89.0)
    }
}

/// The presets as the catalog lists them: `[{"value", "label", "data"}]`.
pub fn preset_table() -> Value {
    Value::Array(
        FirstPersonPreset::NAMED
            .iter()
            .map(|preset| {
                json!({
                    "value": preset.key(),
                    "label": preset.label(),
                    "data": FirstPersonControllerData::preset_values(*preset),
                })
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_is_valid_and_names_itself() {
        for preset in FirstPersonPreset::NAMED {
            let data = FirstPersonControllerData::preset(preset);
            data.validate()
                .unwrap_or_else(|error| panic!("{}: {error}", preset.key()));
            assert_eq!(data.preset, preset);
            assert_eq!(data.based_on, preset);
            assert_eq!(to_value(&data)["preset"], preset.key());
        }
        assert_eq!(
            FirstPersonControllerData::default(),
            FirstPersonControllerData::preset(FirstPersonPreset::Modern)
        );
    }

    #[test]
    fn presets_carry_the_values_of_the_specification() {
        let modern = FirstPersonControllerData::preset(FirstPersonPreset::Modern);
        assert_eq!(modern.movement.walk_speed, 5.0);
        assert_eq!(modern.movement.sprint_speed, 7.5);
        assert_eq!(modern.movement.backward_multiplier, 0.8);
        assert_eq!(modern.jump.coyote_time, 0.08);
        assert!((modern.jump_height() - 0.756).abs() < 0.001);
        assert!((modern.jump_duration() - 0.55).abs() < 0.001);
        assert!((modern.view.fov_y.to_degrees() - 65.0).abs() < 1e-3);

        let tactical = FirstPersonControllerData::preset(FirstPersonPreset::Tactical);
        assert!(!tactical.movement.sprint && tactical.movement.crouch);
        assert!((tactical.jump_height() - 0.568).abs() < 0.001);

        let arena = FirstPersonControllerData::preset(FirstPersonPreset::Arena);
        assert_eq!(arena.movement.model, MovementModel::Arena);
        assert!(arena.jump.auto_bunny_hop && !arena.movement.sprint);
        assert!((arena.jump_height() - 1.225).abs() < 0.001);

        let realistic = FirstPersonControllerData::preset(FirstPersonPreset::Realistic);
        assert_eq!(realistic.jump.gravity, 9.81);
        assert_eq!(realistic.jump.buffer, 0.0);

        // Retro: no jump and no crouch, but gravity and usable values stay.
        let retro = FirstPersonControllerData::preset(FirstPersonPreset::Retro);
        assert!(!retro.jump.enabled && !retro.movement.crouch && retro.movement.sprint);
        assert_eq!(retro.jump.gravity, 20.0);
        assert_eq!(retro.movement.air_acceleration, 0.0);
        assert!(retro.jump.velocity > 0.0 && retro.movement.crouch_speed > 0.0);
    }

    #[test]
    fn a_preset_sets_only_its_own_parts() {
        let values = FirstPersonControllerData::preset_values(FirstPersonPreset::Arena);
        let keys: Vec<&str> = values
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, ["collision", "jump", "movement", "view"]);
        assert_eq!(values["movement"]["walkSpeed"], 8.0);
        assert_eq!(preset_table().as_array().unwrap().len(), 5);
    }

    #[test]
    fn bad_values_are_refused_in_words() {
        let mut data = FirstPersonControllerData::default();
        data.collision.crouch_height = 2.5;
        assert!(data.validate().unwrap_err().contains("crouchHeight"));
        let mut data = FirstPersonControllerData::default();
        data.jump.gravity = 0.0;
        assert!(data.validate().unwrap_err().contains("gravity"));
        let mut data = FirstPersonControllerData::default();
        data.movement.strafe_multiplier = -1.0;
        assert!(data.validate().is_err());
    }
}
