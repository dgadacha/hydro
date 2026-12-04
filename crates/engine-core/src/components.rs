//! Typed data of the built-in components, as stored in scene files.
//!
//! Units: meters, seconds, radians. Y is up, -Z is forward.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::assets::AssetRef;
pub use crate::bindings::{BindingData, BindingsData};
pub use crate::first_person::FirstPersonControllerData;
use crate::paths::validate_relative;

/// A built-in component with a fixed name in the `components` map of an object.
pub trait ComponentData: Serialize + DeserializeOwned {
    const NAME: &'static str;

    /// Checks the values beyond what the JSON shape guarantees.
    fn validate(&self) -> Result<(), String> {
        Ok(())
    }
}

/// Turns typed data into JSON, writing `f32` values the short way (`0.1`).
///
/// `serde_json::to_value` widens an `f32` to the nearest `f64`, which a scene
/// file would then show as `0.10000000149011612`. Going through text keeps
/// the number a person typed.
pub fn to_value<T: Serialize>(data: &T) -> serde_json::Value {
    serde_json::to_string(data)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .expect("component data serializes to JSON")
}

/// A stored asset reference: a path must stay inside the project; the hint
/// of an identifier, when there is one, too. `suffix` is the end the file
/// name must have (`.prefab.json`).
fn validate_reference(reference: &AssetRef, suffix: Option<&str>) -> Result<(), String> {
    let path = reference.shown_path();
    if path.is_empty() && reference.id().is_some() {
        return Ok(());
    }
    validate_relative(path)?;
    if let Some(suffix) = suffix
        && !path.ends_with(suffix)
    {
        return Err(format!("{path} is not a {suffix} file"));
    }
    Ok(())
}

fn finite(label: &str, values: &[f32]) -> Result<(), String> {
    if values.iter().all(|value| value.is_finite()) {
        Ok(())
    } else {
        Err(format!("{label} must be finite"))
    }
}

fn positive(label: &str, value: f32) -> Result<(), String> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(format!("{label} must be greater than 0"))
    }
}

/// Local transform. `rotation` is a quaternion `[x, y, z, w]`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TransformData {
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub scale: [f32; 3],
}

impl Default for TransformData {
    fn default() -> Self {
        Self {
            position: [0.0; 3],
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0; 3],
        }
    }
}

impl ComponentData for TransformData {
    const NAME: &'static str = "Transform";

    fn validate(&self) -> Result<(), String> {
        finite("position", &self.position)?;
        finite("rotation", &self.rotation)?;
        finite("scale", &self.scale)?;
        let length_squared: f32 = self.rotation.iter().map(|v| v * v).sum();
        if length_squared < 1e-6 {
            return Err("rotation quaternion has zero length".into());
        }
        Ok(())
    }
}

/// Built-in meshes. Each fits in a 1 m box before the transform scale:
/// the cube is 1 m wide, the sphere has a 0.5 m radius, the plane is 1 x 1 m
/// facing up, capsule and cylinder are 1 m tall with a 0.25 m and 0.5 m radius.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PrimitiveShape {
    Cube,
    Sphere,
    Plane,
    Capsule,
    Cylinder,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MeshSource {
    /// `{"primitive": "cube"}`
    Primitive(PrimitiveShape),
    /// `{"model": …}`: first scene of a glTF file, as an asset reference
    /// (`"models/gem.glb"` or `{"asset": …, "path": …}`, ADR 0007).
    Model(AssetRef),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MeshRendererData {
    pub mesh: MeshSource,
    /// sRGB color `[r, g, b, a]`, 0 to 1. Ignored for models.
    #[serde(default = "white")]
    pub color: [f32; 4],
}

fn white() -> [f32; 4] {
    [1.0; 4]
}

impl ComponentData for MeshRendererData {
    const NAME: &'static str = "MeshRenderer";

    fn validate(&self) -> Result<(), String> {
        finite("color", &self.color)?;
        match &self.mesh {
            MeshSource::Model(reference) => validate_reference(reference, None),
            MeshSource::Primitive(_) => Ok(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CameraData {
    /// Vertical field of view in radians.
    pub fov_y: f32,
    pub near: f32,
    pub far: f32,
}

impl Default for CameraData {
    fn default() -> Self {
        Self {
            fov_y: std::f32::consts::FRAC_PI_4,
            near: 0.1,
            far: 1000.0,
        }
    }
}

impl ComponentData for CameraData {
    const NAME: &'static str = "Camera";

    fn validate(&self) -> Result<(), String> {
        positive("near", self.near)?;
        if !(self.fov_y > 0.0 && self.fov_y < std::f32::consts::PI) {
            return Err("fovY must be between 0 and pi radians".into());
        }
        if !(self.far.is_finite() && self.far > self.near) {
            return Err("far must be greater than near".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DirectionalLightData {
    pub color: [f32; 3],
    /// Illuminance in lux.
    pub illuminance: f32,
    pub shadows: bool,
}

impl Default for DirectionalLightData {
    fn default() -> Self {
        Self {
            color: [1.0; 3],
            illuminance: 10_000.0,
            shadows: true,
        }
    }
}

impl ComponentData for DirectionalLightData {
    const NAME: &'static str = "DirectionalLight";

    fn validate(&self) -> Result<(), String> {
        finite("color", &self.color)?;
        if !(self.illuminance.is_finite() && self.illuminance >= 0.0) {
            return Err("illuminance must be 0 or more".into());
        }
        Ok(())
    }
}

/// Collider shapes, before the transform scale.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ColliderShape {
    /// Full size on each axis.
    Box {
        size: [f32; 3],
    },
    Sphere {
        radius: f32,
    },
    /// Upright capsule. `height` is the total height, caps included.
    Capsule {
        radius: f32,
        height: f32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ColliderData {
    pub shape: ColliderShape,
    /// A sensor detects overlaps without blocking.
    #[serde(default)]
    pub sensor: bool,
    /// What kind of thing this is, for the behaviors that only react to some.
    #[serde(default)]
    pub layer: CollisionLayer,
}

/// What kind of thing a collider is. Zones and checkpoints
/// can be told to react to one kind only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CollisionLayer {
    #[default]
    Default,
    Player,
    Enemy,
}

/// Which characters a zone, or a checkpoint reacts to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Affects {
    /// Every character, whatever its layer.
    #[default]
    Anything,
    Player,
    Enemy,
}

impl Affects {
    /// Whether something on `layer` is concerned.
    pub fn includes(self, layer: CollisionLayer) -> bool {
        match self {
            Self::Anything => true,
            Self::Player => layer == CollisionLayer::Player,
            Self::Enemy => layer == CollisionLayer::Enemy,
        }
    }
}

impl ComponentData for ColliderData {
    const NAME: &'static str = "Collider";

    fn validate(&self) -> Result<(), String> {
        match self.shape {
            ColliderShape::Box { size } => {
                for value in size {
                    positive("box size", value)?;
                }
                Ok(())
            }
            ColliderShape::Sphere { radius } => positive("radius", radius),
            ColliderShape::Capsule { radius, height } => {
                positive("radius", radius)?;
                if !(height.is_finite() && height >= 2.0 * radius) {
                    return Err("capsule height must be at least twice its radius".into());
                }
                Ok(())
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BodyKind {
    Static,
    Dynamic,
    Kinematic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RigidBodyData {
    #[serde(rename = "type")]
    pub kind: BodyKind,
}

impl ComponentData for RigidBodyData {
    const NAME: &'static str = "RigidBody";
}

/// Key every component may carry: `false` switches the component off
/// without removing it or losing its settings. Absent means enabled.
pub const ENABLED_KEY: &str = "enabled";

/// True unless the component data says `"enabled": false`.
pub fn is_enabled(value: &serde_json::Value) -> bool {
    value.get(ENABLED_KEY).and_then(serde_json::Value::as_bool) != Some(false)
}

/// Moves an object like a character: it walks on the ground, climbs slopes
/// and steps, is stopped by walls, falls and jumps. It does what it is asked
/// through a move intent; it never reads the keyboard itself.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CharacterMotorData {
    /// Walking speed in m/s.
    pub speed: f32,
    /// Speed while sprinting, in m/s.
    pub sprint_speed: f32,
    /// How fast the speed changes, in m/s².
    pub acceleration: f32,
    /// Downward acceleration in m/s².
    pub gravity: f32,
    /// Upward speed given by a jump, in m/s. 0 disables jumping.
    pub jump_speed: f32,
    /// Tallest step climbed without jumping, in meters.
    pub step_height: f32,
    /// Steepest slope climbed, in radians.
    pub slope_limit: f32,
}

impl Default for CharacterMotorData {
    fn default() -> Self {
        Self {
            speed: 5.0,
            sprint_speed: 8.0,
            acceleration: 25.0,
            gravity: 9.81,
            jump_speed: 5.0,
            step_height: 0.25,
            slope_limit: 45.0_f32.to_radians(),
        }
    }
}

impl ComponentData for CharacterMotorData {
    const NAME: &'static str = "CharacterMotor";

    fn validate(&self) -> Result<(), String> {
        for (label, value) in [
            ("speed", self.speed),
            ("sprintSpeed", self.sprint_speed),
            ("jumpSpeed", self.jump_speed),
            ("stepHeight", self.step_height),
        ] {
            if !(value.is_finite() && value >= 0.0) {
                return Err(format!("{label} must be 0 or more"));
            }
        }
        positive("acceleration", self.acceleration)?;
        positive("gravity", self.gravity)?;
        if !(self.slope_limit.is_finite() && (0.0..=1.55).contains(&self.slope_limit)) {
            return Err("slopeLimit must be between 0 and 89 degrees".into());
        }
        Ok(())
    }
}

/// Turns the player's actions (move, jump, sprint) into a move intent for
/// the Character Motor of the same object. It has no settings of its own.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerInputData {}

impl ComponentData for PlayerInputData {
    const NAME: &'static str = "PlayerInput";
}

/// A camera at the eyes of a target object, turned with the mouse.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FirstPersonCameraData {
    /// The object the camera rides, usually the player.
    pub target: Option<uuid::Uuid>,
    /// Height of the eyes above the feet of the target, in meters.
    pub eye_height: f32,
    /// Multiplies how far the view turns for a given mouse movement.
    pub sensitivity: f32,
    /// How far up and down the view can turn, in radians.
    pub pitch_limit: f32,
}

impl Default for FirstPersonCameraData {
    fn default() -> Self {
        Self {
            target: None,
            eye_height: 1.65,
            sensitivity: 1.0,
            pitch_limit: 85.0_f32.to_radians(),
        }
    }
}

impl ComponentData for FirstPersonCameraData {
    const NAME: &'static str = "FirstPersonCamera";

    fn validate(&self) -> Result<(), String> {
        if !(self.eye_height.is_finite() && self.eye_height >= 0.0) {
            return Err("eyeHeight must be 0 or more".into());
        }
        positive("sensitivity", self.sensitivity)?;
        if !(self.pitch_limit.is_finite() && (0.0..=1.55).contains(&self.pitch_limit)) {
            return Err("pitchLimit must be between 0 and 89 degrees".into());
        }
        Ok(())
    }
}

/// A camera that orbits a target from behind, turned with the mouse, and
/// comes closer rather than go through a wall.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ThirdPersonCameraData {
    /// The object the camera follows, usually the player.
    pub target: Option<uuid::Uuid>,
    /// How far behind the point it looks at, in meters.
    pub distance: f32,
    /// Height of the point it looks at above the feet of the target, in meters.
    pub height: f32,
    /// How fast the camera catches up with the target, per second.
    pub damping: f32,
    /// Room the camera keeps around itself against walls, in meters.
    pub collision_radius: f32,
    /// Multiplies how far the view turns for a given mouse movement.
    pub sensitivity: f32,
    /// How far the view can look up from under the target, in radians.
    pub look_up_limit: f32,
    /// How far the view can look down from above the target, in radians.
    pub look_down_limit: f32,
}

impl Default for ThirdPersonCameraData {
    fn default() -> Self {
        Self {
            target: None,
            distance: 4.0,
            height: 1.5,
            damping: 12.0,
            collision_radius: 0.2,
            sensitivity: 1.0,
            look_up_limit: 30.0_f32.to_radians(),
            look_down_limit: 70.0_f32.to_radians(),
        }
    }
}

impl ComponentData for ThirdPersonCameraData {
    const NAME: &'static str = "ThirdPersonCamera";

    fn validate(&self) -> Result<(), String> {
        positive("distance", self.distance)?;
        positive("damping", self.damping)?;
        positive("collisionRadius", self.collision_radius)?;
        positive("sensitivity", self.sensitivity)?;
        finite("height", &[self.height])?;
        for (label, value) in [
            ("lookUpLimit", self.look_up_limit),
            ("lookDownLimit", self.look_down_limit),
        ] {
            if !(value.is_finite() && (0.0..=1.55).contains(&value)) {
                return Err(format!("{label} must be between 0 and 89 degrees"));
            }
        }
        Ok(())
    }
}

/// A camera above a target, looking down at a fixed angle and following it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TopDownCameraData {
    /// The object the camera follows, usually the player.
    pub target: Option<uuid::Uuid>,
    /// Height of the camera above the target, in meters. An orthographic
    /// view shows this many meters from top to bottom.
    pub height: f32,
    /// Angle of the view under the horizon, in radians. 90° looks straight down.
    pub tilt: f32,
    /// No perspective: far things are as big as near ones.
    pub orthographic: bool,
    /// How fast the camera catches up with the target, per second.
    pub damping: f32,
}

impl Default for TopDownCameraData {
    fn default() -> Self {
        Self {
            target: None,
            height: 12.0,
            tilt: 55.0_f32.to_radians(),
            orthographic: false,
            damping: 10.0,
        }
    }
}

impl ComponentData for TopDownCameraData {
    const NAME: &'static str = "TopDownCamera";

    fn validate(&self) -> Result<(), String> {
        positive("height", self.height)?;
        positive("damping", self.damping)?;
        let (low, high) = (10.0_f32.to_radians(), 90.0_f32.to_radians() + 1e-4);
        if !(self.tilt.is_finite() && (low..=high).contains(&self.tilt)) {
            return Err("tilt must be between 10 and 90 degrees".into());
        }
        Ok(())
    }
}

/// Where an Aim Controller turns its object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AimMode {
    /// The way the object is asked to move. It keeps facing there when it stops.
    #[default]
    MoveDirection,
    /// The way the active camera looks, flat on the ground.
    CameraForward,
    /// The point of the ground under the pointer.
    CursorGround,
}

/// Turns an object around the vertical toward where it aims.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AimControllerData {
    pub mode: AimMode,
    /// Fastest turn, in radians per second.
    pub turn_speed: f32,
}

impl Default for AimControllerData {
    fn default() -> Self {
        Self {
            mode: AimMode::default(),
            turn_speed: 720.0_f32.to_radians(),
        }
    }
}

impl ComponentData for AimControllerData {
    const NAME: &'static str = "AimController";

    fn validate(&self) -> Result<(), String> {
        positive("turnSpeed", self.turn_speed)
    }
}

/// A whole number that counts something: points, coins, kills.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ScoreData {
    /// The score when the game starts.
    pub initial: i32,
}

impl ComponentData for ScoreData {
    const NAME: &'static str = "Score";
}

/// Which way a Timer counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TimerMode {
    /// From the duration down to zero.
    #[default]
    Countdown,
    /// From zero up to the duration.
    Elapsed,
}

/// Which time a Timer counts (ADR 0012).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TimerClock {
    /// Game time: stops while the game is paused or ended, follows the
    /// time scale.
    #[default]
    Game,
    /// Real time: goes on while the game is paused, ended or slowed down.
    Real,
}

/// Counts time and says once when it is done.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TimerData {
    /// Seconds until it is finished.
    pub duration: f32,
    pub mode: TimerMode,
    /// Starts counting when the game starts.
    pub auto_start: bool,
    /// Game time or real time.
    pub clock: TimerClock,
}

impl Default for TimerData {
    fn default() -> Self {
        Self {
            duration: 60.0,
            mode: TimerMode::default(),
            auto_start: true,
            clock: TimerClock::Game,
        }
    }
}

impl ComponentData for TimerData {
    const NAME: &'static str = "Timer";

    fn validate(&self) -> Result<(), String> {
        positive("duration", self.duration)
    }
}

/// Walks a character toward a target, or toward the nearest character the
/// player drives, through its Character Motor.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FollowTargetData {
    /// The object to follow. Empty: the nearest character the player drives.
    pub target: Option<uuid::Uuid>,
    /// Walking speed in m/s, never more than the speed of the motor.
    pub speed: f32,
    /// It stops this close to the target, in meters.
    pub stop_distance: f32,
    /// It only notices a target this close, in meters.
    pub detection_radius: f32,
    /// Finds its way around walls, on one floor.
    pub navigate: bool,
}

impl Default for FollowTargetData {
    fn default() -> Self {
        Self {
            target: None,
            speed: 3.0,
            stop_distance: 0.8,
            detection_radius: 30.0,
            navigate: true,
        }
    }
}

impl ComponentData for FollowTargetData {
    const NAME: &'static str = "FollowTarget";

    fn validate(&self) -> Result<(), String> {
        positive("speed", self.speed)?;
        positive("detectionRadius", self.detection_radius)?;
        if !(self.stop_distance.is_finite() && self.stop_distance >= 0.0) {
            return Err("stopDistance must be 0 or more".into());
        }
        Ok(())
    }
}

/// How an Interactable is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum InteractMode {
    /// The player presses the interact key within range.
    #[default]
    Press,
    /// A character walks into its collider, which becomes a trigger.
    Trigger,
}

/// Something the player can use: a button, a lever, a door handle. What
/// using it does is decided by links.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InteractableData {
    pub mode: InteractMode,
    /// Press mode: how close the player must be, in meters.
    pub range: f32,
    /// Press mode: shown at the bottom of the screen while the player can
    /// use it. Empty: nothing is shown.
    pub prompt: String,
}

/// Longest prompt an Interactable accepts, in characters.
pub const PROMPT_MAX_LENGTH: usize = 60;

impl Default for InteractableData {
    fn default() -> Self {
        Self {
            mode: InteractMode::default(),
            range: 2.0,
            prompt: "E  USE".into(),
        }
    }
}

impl ComponentData for InteractableData {
    const NAME: &'static str = "Interactable";

    fn validate(&self) -> Result<(), String> {
        if self.prompt.chars().count() > PROMPT_MAX_LENGTH {
            return Err(format!(
                "prompt must be {PROMPT_MAX_LENGTH} characters or fewer"
            ));
        }
        positive("range", self.range)
    }
}

/// Creates copies of a prefab around its object when asked by a link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SpawnerData {
    /// The prefab created, as an asset reference
    /// (`prefabs/Walker.prefab.json` or `{"asset": …}`). Empty: none chosen yet.
    pub prefab: AssetRef,
    /// Copies appear at a random point within this many meters of the
    /// object, on the ground plane of the object, so that they do not
    /// appear inside one another.
    pub radius: f32,
}

impl Default for SpawnerData {
    fn default() -> Self {
        Self {
            prefab: AssetRef::default(),
            radius: 1.0,
        }
    }
}

impl ComponentData for SpawnerData {
    const NAME: &'static str = "Spawner";

    fn validate(&self) -> Result<(), String> {
        if !self.prefab.is_empty() {
            validate_reference(&self.prefab, Some(crate::prefab::PREFAB_SUFFIX))
                .map_err(|error| format!("prefab: {error}"))?;
        }
        if !(self.radius.is_finite() && self.radius >= 0.0) {
            return Err("radius must be 0 or more".into());
        }
        Ok(())
    }
}

/// Plays the animations of the model of its object, from the state of the
/// character it belongs to. Clips are named as in the model file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AnimatorData {
    pub idle: String,
    pub walk: String,
    pub run: String,
    pub attack: String,
    pub hit: String,
    pub death: String,
    /// Meters per second the Walk clip was made for.
    pub walk_speed: f32,
    /// Above this, Run instead of Walk.
    pub run_speed: f32,
    /// Seconds of fade between two clips.
    pub blend: f32,
}

impl Default for AnimatorData {
    fn default() -> Self {
        Self {
            idle: String::new(),
            walk: String::new(),
            run: String::new(),
            attack: String::new(),
            hit: String::new(),
            death: String::new(),
            walk_speed: 1.5,
            run_speed: 4.0,
            blend: 0.2,
        }
    }
}

impl ComponentData for AnimatorData {
    const NAME: &'static str = "Animator";

    fn validate(&self) -> Result<(), String> {
        positive("walkSpeed", self.walk_speed)?;
        positive("runSpeed", self.run_speed)?;
        if !(self.blend.is_finite() && self.blend >= 0.0) {
            return Err("blend must be 0 or more".into());
        }
        Ok(())
    }
}

/// What a Kill Zone does to a character that enters it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum KillZoneMode {
    /// Puts the character back at its last checkpoint.
    #[default]
    Respawn,
}

/// A volume that characters must not stay in: a pit, the void under a
/// level. Its collider becomes a trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct KillZoneData {
    pub mode: KillZoneMode,
    pub affects: Affects,
}

impl ComponentData for KillZoneData {
    const NAME: &'static str = "KillZone";
}

/// A place a character comes back to. Entering its volume makes it the
/// character's respawn point. Its collider becomes a trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CheckpointData {
    pub affects: Affects,
}

impl ComponentData for CheckpointData {
    const NAME: &'static str = "Checkpoint";
}

/// Ends and restarts the game. It has no settings: links ask it for End
/// Game and Restart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct GameFlowData {}

impl ComponentData for GameFlowData {
    const NAME: &'static str = "GameFlow";
}

/// Where a piece of the game interface sits on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UiAnchor {
    #[default]
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

/// Longest text a UI Text accepts, in characters.
pub const UI_TEXT_MAX_LENGTH: usize = 200;

/// A line of text drawn over the game: a score, a time, a message.
/// Shown while the game runs, never in the editing view.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UiTextData {
    /// What is written. `{value}` is replaced by the value followed.
    pub text: String,
    /// The object whose value is shown. Empty: this object.
    pub source: Option<uuid::Uuid>,
    /// The value followed, `Component.key`, as `Score.value`. Empty:
    /// the text is shown as it is.
    pub value: String,
    /// Digits after the decimal point of a number.
    pub decimals: u32,
    pub anchor: UiAnchor,
    /// Distance from the anchor in points, toward the inside of the screen.
    pub offset_x: f32,
    pub offset_y: f32,
    /// Height of the letters, in points.
    pub size: f32,
    /// sRGB color `[r, g, b, a]`, 0 to 1.
    pub color: [f32; 4],
    /// Shown when the game starts. Show and Hide change it while it runs.
    pub visible: bool,
}

impl Default for UiTextData {
    fn default() -> Self {
        Self {
            text: "{value}".into(),
            source: None,
            value: String::new(),
            decimals: 0,
            anchor: UiAnchor::default(),
            offset_x: 24.0,
            offset_y: 24.0,
            size: 24.0,
            color: [1.0; 4],
            visible: true,
        }
    }
}

impl ComponentData for UiTextData {
    const NAME: &'static str = "UIText";

    fn validate(&self) -> Result<(), String> {
        if self.text.chars().count() > UI_TEXT_MAX_LENGTH {
            return Err(format!(
                "text must be {UI_TEXT_MAX_LENGTH} characters or fewer"
            ));
        }
        if !self.value.is_empty() && !self.value.contains('.') {
            return Err("value must look like Component.key".into());
        }
        if self.decimals > 3 {
            return Err("decimals must be 3 or fewer".into());
        }
        if !(self.offset_x.is_finite() && self.offset_y.is_finite()) {
            return Err("offset must be a number".into());
        }
        if !(self.size.is_finite() && (1.0..=400.0).contains(&self.size)) {
            return Err("size must be between 1 and 400".into());
        }
        unit_color("color", &self.color)
    }
}

/// The aiming mark at the exact center of the screen. Shown while the game
/// runs, never in the editing view.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CrosshairData {
    /// Length of each bar, in points.
    pub size: f32,
    /// Width of the bars, in points.
    pub thickness: f32,
    /// Empty space at the center, in points.
    pub gap: f32,
    /// sRGB color `[r, g, b, a]`, 0 to 1.
    pub color: [f32; 4],
}

impl Default for CrosshairData {
    fn default() -> Self {
        Self {
            size: 8.0,
            thickness: 2.0,
            gap: 4.0,
            color: [1.0, 1.0, 1.0, 0.9],
        }
    }
}

impl ComponentData for CrosshairData {
    const NAME: &'static str = "Crosshair";

    fn validate(&self) -> Result<(), String> {
        for (label, value) in [("size", self.size), ("thickness", self.thickness)] {
            if !(value.is_finite() && (0.5..=200.0).contains(&value)) {
                return Err(format!("{label} must be between 0.5 and 200"));
            }
        }
        if !(self.gap.is_finite() && (0.0..=200.0).contains(&self.gap)) {
            return Err("gap must be between 0 and 200".into());
        }
        unit_color("color", &self.color)
    }
}

/// Each component between 0 and 1.
fn unit_color(label: &str, color: &[f32]) -> Result<(), String> {
    if color
        .iter()
        .all(|value| value.is_finite() && (0.0..=1.0).contains(value))
    {
        Ok(())
    } else {
        Err(format!("{label} components must be between 0 and 1"))
    }
}

/// Validates the JSON of a built-in component. Unknown names are accepted:
/// they belong to a newer engine or to a plugin and must be preserved.
pub fn validate_component(name: &str, value: &serde_json::Value) -> Result<(), String> {
    fn check<T: ComponentData>(value: &serde_json::Value) -> Result<(), String> {
        let data: T = serde_json::from_value(value.clone()).map_err(|error| error.to_string())?;
        data.validate()
    }
    if value
        .get(ENABLED_KEY)
        .is_some_and(|enabled| !enabled.is_boolean())
    {
        return Err(format!("{ENABLED_KEY} must be true or false"));
    }
    match name {
        CharacterMotorData::NAME => check::<CharacterMotorData>(value),
        PlayerInputData::NAME => check::<PlayerInputData>(value),
        FirstPersonCameraData::NAME => check::<FirstPersonCameraData>(value),
        FirstPersonControllerData::NAME => check::<FirstPersonControllerData>(value),
        ThirdPersonCameraData::NAME => check::<ThirdPersonCameraData>(value),
        TopDownCameraData::NAME => check::<TopDownCameraData>(value),
        AimControllerData::NAME => check::<AimControllerData>(value),
        BindingsData::NAME => check::<BindingsData>(value),
        ScoreData::NAME => check::<ScoreData>(value),
        TimerData::NAME => check::<TimerData>(value),
        InteractableData::NAME => check::<InteractableData>(value),
        SpawnerData::NAME => check::<SpawnerData>(value),
        AnimatorData::NAME => check::<AnimatorData>(value),
        FollowTargetData::NAME => check::<FollowTargetData>(value),
        KillZoneData::NAME => check::<KillZoneData>(value),
        CheckpointData::NAME => check::<CheckpointData>(value),
        GameFlowData::NAME => check::<GameFlowData>(value),
        UiTextData::NAME => check::<UiTextData>(value),
        CrosshairData::NAME => check::<CrosshairData>(value),
        TransformData::NAME => check::<TransformData>(value),
        MeshRendererData::NAME => check::<MeshRendererData>(value),
        CameraData::NAME => check::<CameraData>(value),
        DirectionalLightData::NAME => check::<DirectionalLightData>(value),
        ColliderData::NAME => check::<ColliderData>(value),
        RigidBodyData::NAME => check::<RigidBodyData>(value),
        crate::logic::LOGIC_COMPONENT => crate::logic::validate_sheet(value),
        crate::tags::TAGS_COMPONENT => crate::tags::validate_tags(value),
        _ => Ok(()),
    }
}
