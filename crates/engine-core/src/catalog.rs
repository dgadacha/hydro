//! Description of the built-in components: what they are for, their default
//! data and how each property is edited. The editor builds its inspector and
//! its Add Component list from this, so it never hard-codes a component.

use std::sync::OnceLock;

use serde::Serialize;
use serde_json::{Value, json};

use crate::components::{
    AimControllerData, AnimatorData, BindingsData, BodyKind, CameraData, CharacterMotorData,
    CheckpointData, CollectibleData, ColliderData, ColliderShape, ComponentData, ContactDamageData,
    CrosshairData, DeathActionData, DirectionalLightData, ENABLED_KEY, FirstPersonCameraData,
    FirstPersonControllerData, FollowTargetData, GameFlowData, HealthData, InteractableData,
    KillZoneData, MeshRendererData, MeshSource, MoverData, PROMPT_MAX_LENGTH, PlayerInputData,
    PrimitiveShape, PurchasableData, RigidBodyData, ScoreData, SpawnerData, ThirdPersonCameraData,
    TimerData, TopDownCameraData, TransformData, UI_TEXT_MAX_LENGTH, UiTextData, WaveDirectorData,
    WeaponData, to_value,
};

/// Bumped when the shape of the catalog changes.
pub const CATALOG_VERSION: u32 = 20;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentInfo {
    /// Stable public identifier, never reused for something else: `hydro.health`.
    pub id: &'static str,
    /// Version of the data of this component; a change comes with a migration.
    pub version: u32,
    /// Key of the component in the `components` table of an object.
    pub name: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    /// Data given to a new component.
    pub default: Value,
    /// Components added along with this one when missing.
    pub requires: Vec<&'static str>,
    /// Components that cannot be on the same object.
    pub conflicts: Vec<&'static str>,
    /// False for components every object has and keeps.
    pub removable: bool,
    /// A behavior can be switched off with `"enabled": false`.
    pub behavior: bool,
    /// Other words a user may search for.
    pub synonyms: Vec<&'static str>,
    pub fields: Vec<FieldInfo>,
    /// Values that only exist while the game runs, shown during Play.
    pub live: Vec<LiveInfo>,
    /// What the behavior announces while the game runs.
    pub events: Vec<SignalInfo>,
    /// What can be asked of the behavior while the game runs.
    pub actions: Vec<SignalInfo>,
    /// Values computed from properties, shown read-only next to them.
    pub readouts: Vec<ReadoutInfo>,
    /// Named sets of values the component can be switched to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presets: Option<PresetInfo>,
    /// Sections shown open in the inspector, besides the first one: the
    /// others start folded.
    #[serde(rename = "openSections", skip_serializing_if = "Vec::is_empty")]
    pub open_sections: Vec<&'static str>,
}

/// A value computed from properties of the component, read-only.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ReadoutInfo {
    pub label: &'static str,
    pub unit: &'static str,
    pub section: &'static str,
    /// `jumpHeight` is a² / 2b and `jumpDuration` is 2a / b, for the inputs a and b.
    pub formula: &'static str,
    /// Where the inputs of the formula live inside the component data.
    pub inputs: Vec<Vec<&'static str>>,
    pub help: &'static str,
}

/// Named sets of values of a component. Choosing one writes its values;
/// changing one of these values by hand turns the choice into `custom`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetInfo {
    /// Property that holds the name of the preset.
    pub field: &'static str,
    /// Property that remembers the last named preset, for Reset to Preset.
    pub base_field: &'static str,
    /// Value of `field` once a value was changed by hand.
    pub custom: &'static str,
    /// Top-level properties a preset sets. The others are left alone.
    pub owned: Vec<&'static str>,
    /// `[{"value", "label", "data"}]`, `data` holding the owned properties.
    pub values: Value,
}

impl PresetInfo {
    /// Keeps the data consistent after `path` was set: choosing a named
    /// preset writes its values, and changing an owned value by hand makes
    /// the preset `custom`. `changed` tells whether the edit changed the data.
    pub fn after_edit(&self, data: &mut Value, path: &[String], changed: bool) {
        let Some(first) = path.first().map(String::as_str) else {
            return;
        };
        if first == self.field && path.len() == 1 {
            let chosen = data.get(self.field).and_then(Value::as_str).unwrap_or("");
            let Some(preset) = self
                .values
                .as_array()
                .and_then(|values| values.iter().find(|preset| preset["value"] == chosen))
            else {
                return;
            };
            let chosen = Value::from(chosen);
            for key in &self.owned {
                data[*key] = preset["data"][*key].clone();
            }
            data[self.base_field] = chosen;
        } else if self.owned.contains(&first) && changed {
            data[self.field] = Value::from(self.custom);
        }
    }
}

/// A value of the running game, read-only in the inspector.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LiveInfo {
    pub key: &'static str,
    pub label: &'static str,
    pub unit: &'static str,
}

/// An event or an action of a behavior, with a stable identifier.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SignalInfo {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub parameters: Vec<ParameterInfo>,
    /// For an action: the events of the same behavior it can make it
    /// announce. Used to find loops of links. Empty for an event.
    pub causes: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ParameterInfo {
    pub name: &'static str,
    pub label: &'static str,
    /// `number` is the only kind so far.
    pub kind: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldInfo {
    /// Where the value lives inside the component data.
    pub path: Vec<&'static str>,
    pub label: &'static str,
    #[serde(flatten)]
    pub kind: FieldKind,
    /// Group the property is shown in. Without one it comes first, ungrouped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section: Option<&'static str>,
    /// One sentence shown when the pointer rests on the property.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub help: Option<&'static str>,
    /// The property only matters while another one has a given value. It
    /// is shown dimmed otherwise, and keeps its value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled_by: Option<EnabledBy>,
}

/// When a dimmed property matters: the value at `path` equals `equals`, or,
/// with `present`, there is a value at `path` at all. `present` is for a
/// choice stored as an object with one key, such as `{"primitive": "cube"}`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EnabledBy {
    pub path: Vec<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub equals: Option<Value>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub present: bool,
}

impl FieldInfo {
    fn section(mut self, section: &'static str) -> Self {
        self.section = Some(section);
        self
    }

    fn help(mut self, help: &'static str) -> Self {
        self.help = Some(help);
        self
    }

    /// Dimmed unless the switch at `path` is on.
    fn when(mut self, path: &[&'static str]) -> Self {
        self.enabled_by = Some(EnabledBy {
            path: path.to_vec(),
            equals: Some(Value::Bool(true)),
            present: false,
        });
        self
    }

    fn when_equals(mut self, path: &[&'static str], value: &'static str) -> Self {
        self.enabled_by = Some(EnabledBy {
            path: path.to_vec(),
            equals: Some(Value::from(value)),
            present: false,
        });
        self
    }

    /// Dimmed unless something is at `path`.
    fn when_present(mut self, path: &[&'static str]) -> Self {
        self.enabled_by = Some(EnabledBy {
            path: path.to_vec(),
            equals: None,
            present: true,
        });
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FieldKind {
    /// One number. `unit` is shown after it; `min` is the smallest accepted value.
    Number {
        unit: &'static str,
        #[serde(skip_serializing_if = "Option::is_none")]
        min: Option<f64>,
    },
    /// An angle stored in radians and edited in degrees. `min` is the
    /// smallest accepted value in degrees; left out, the angle must be above 0.
    Angle {
        #[serde(skip_serializing_if = "Option::is_none")]
        min: Option<f64>,
    },
    /// Three numbers edited as X, Y, Z.
    Vector3 {
        unit: &'static str,
    },
    /// Euler angles in degrees, backed by the quaternion of the transform.
    RotationDegrees,
    /// sRGB components from 0 to 1.
    Color {
        alpha: bool,
    },
    Bool,
    /// One of a few text values.
    Choice {
        options: Vec<ChoiceOption>,
    },
    /// A primitive shape or a model file: `{"primitive": …}` or `{"model": …}`.
    Mesh {
        primitives: Vec<ChoiceOption>,
    },
    /// Another object of the scene, stored as its id or `null`. A required
    /// reference must be set, and its object must exist, for the game to start.
    Object {
        required: bool,
    },
    /// The name of an animation of the model shown by the Mesh Renderer of
    /// the same object, or an empty text for none.
    Clip,
    /// A file of the project's `assets` folder, stored as its path there.
    /// `assetKind` says which files fit (`prefab`). A required one must be
    /// chosen, and its file must exist, for the game to start.
    Asset {
        #[serde(rename = "assetKind")]
        asset_kind: &'static str,
        required: bool,
    },
    /// One of several shapes, each with its own properties:
    /// `{"box": {"size": […]}}`.
    Variant {
        options: Vec<VariantOption>,
    },
    /// Free text of at most `max_length` characters. With `values_from`,
    /// the text can name live values as `{Component.key}`, read from the
    /// object chosen in that field of the same component, or from this
    /// object when it is empty: the editor offers them for insertion.
    Text {
        #[serde(rename = "maxLength")]
        max_length: usize,
        #[serde(rename = "valuesFrom", skip_serializing_if = "Option::is_none")]
        values_from: Option<&'static str>,
    },
    /// A value of the running game, `Component.key`, read from the object
    /// chosen in the field `object_field` of the same component, or from
    /// this object when that field is empty. The editor offers the live
    /// values of the behaviors that object has.
    LiveValue {
        #[serde(rename = "objectField")]
        object_field: &'static str,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChoiceOption {
    pub value: &'static str,
    pub label: &'static str,
    /// Listed but not selectable yet. A stored value that already uses it
    /// stays valid; only choosing it is refused.
    #[serde(rename = "comingSoon", skip_serializing_if = "std::ops::Not::not")]
    pub coming_soon: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VariantOption {
    pub key: &'static str,
    pub label: &'static str,
    /// Data of the variant when the user switches to it.
    pub default: Value,
    /// Paths are relative to the data of the variant.
    pub fields: Vec<FieldInfo>,
}

fn field(path: &[&'static str], label: &'static str, kind: FieldKind) -> FieldInfo {
    FieldInfo {
        path: path.to_vec(),
        label,
        kind,
        section: None,
        help: None,
        enabled_by: None,
    }
}

/// A number with a unit that cannot go below zero.
fn amount_of(unit: &'static str) -> FieldKind {
    FieldKind::Number {
        unit,
        min: Some(0.0),
    }
}

/// An angle that may be zero.
fn angle_from_zero() -> FieldKind {
    FieldKind::Angle { min: Some(0.0) }
}

fn length(min: Option<f64>) -> FieldKind {
    FieldKind::Number { unit: "m", min }
}

fn choice(value: &'static str, label: &'static str) -> ChoiceOption {
    ChoiceOption {
        value,
        label,
        coming_soon: false,
    }
}

/// The label of the option `value` of the choice at `path` of `component`,
/// when that option is announced as coming soon. Choosing it is refused.
pub fn coming_soon_choice(component: &str, path: &[String], value: &Value) -> Option<&'static str> {
    let info = self::component(component)?;
    let field = info.fields.iter().find(|field| {
        field
            .path
            .iter()
            .copied()
            .eq(path.iter().map(String::as_str))
    })?;
    let FieldKind::Choice { options } = &field.kind else {
        return None;
    };
    options
        .iter()
        .find(|option| option.coming_soon && value.as_str() == Some(option.value))
        .map(|option| option.label)
}

fn build() -> Vec<ComponentInfo> {
    vec![
        ComponentInfo {
            id: "hydro.transform",
            version: 1,
            name: TransformData::NAME,
            title: "Transform",
            category: "General",
            description: "Position, rotation and scale relative to the parent.",
            default: to_value(&TransformData::default()),
            requires: vec![],
            conflicts: vec![],
            removable: false,
            readouts: vec![],
            presets: None,
            open_sections: vec![],
            behavior: false,
            synonyms: vec!["position", "rotation", "scale"],
            live: vec![],
            events: vec![],
            // Every object has a Transform: what any object can be asked.
            actions: vec![
                signal(
                    "activate",
                    "Activate",
                    "Shows the object and everything under it, and makes them solid again.",
                ),
                signal(
                    "deactivate",
                    "Deactivate",
                    "Hides the object and everything under it, and lets things pass through them: an open door.",
                ),
            ],
            fields: vec![
                field(&["position"], "Position", FieldKind::Vector3 { unit: "" }),
                field(
                    &[crate::commands::ROTATION_DEGREES],
                    "Rotation",
                    FieldKind::RotationDegrees,
                ),
                field(&["scale"], "Scale", FieldKind::Vector3 { unit: "" }),
            ],
        },
        ComponentInfo {
            id: "hydro.mesh_renderer",
            version: 1,
            name: MeshRendererData::NAME,
            title: "Mesh Renderer",
            category: "Rendering",
            description: "Draws a primitive shape or a 3D model.",
            default: to_value(&MeshRendererData {
                mesh: MeshSource::Primitive(PrimitiveShape::Cube),
                color: [0.8, 0.8, 0.8, 1.0],
            }),
            requires: vec![],
            conflicts: vec![],
            removable: true,
            readouts: vec![],
            presets: None,
            open_sections: vec![],
            behavior: false,
            synonyms: vec!["model", "shape", "cube", "sphere"],
            live: vec![],
            events: vec![],
            actions: vec![],
            fields: vec![
                field(
                    &["mesh"],
                    "Mesh",
                    FieldKind::Mesh {
                        primitives: vec![
                            choice("cube", "Cube"),
                            choice("sphere", "Sphere"),
                            choice("plane", "Plane"),
                            choice("capsule", "Capsule"),
                            choice("cylinder", "Cylinder"),
                        ],
                    },
                ),
                field(&["color"], "Color", FieldKind::Color { alpha: true })
                    .help("Color of a primitive shape. A model keeps its own materials.")
                    .when_present(&["mesh", "primitive"]),
            ],
        },
        ComponentInfo {
            id: "hydro.camera",
            version: 1,
            name: CameraData::NAME,
            title: "Camera",
            category: "Rendering",
            description: "The point of view the game is drawn from.",
            default: to_value(&CameraData::default()),
            requires: vec![],
            conflicts: vec![],
            removable: true,
            readouts: vec![],
            presets: None,
            open_sections: vec![],
            behavior: false,
            synonyms: vec!["view", "lens"],
            live: vec![],
            events: vec![],
            actions: vec![],
            fields: vec![
                field(&["fovY"], "Field of View", FieldKind::Angle { min: None }),
                field(&["near"], "Near", length(Some(0.001))),
                field(&["far"], "Far", length(Some(0.001))),
            ],
        },
        ComponentInfo {
            id: "hydro.directional_light",
            version: 1,
            name: DirectionalLightData::NAME,
            title: "Directional Light",
            category: "Rendering",
            description: "Light from one direction, like the sun.",
            default: to_value(&DirectionalLightData::default()),
            requires: vec![],
            conflicts: vec![],
            removable: true,
            readouts: vec![],
            presets: None,
            open_sections: vec![],
            behavior: false,
            synonyms: vec!["sun", "lamp"],
            live: vec![],
            events: vec![],
            actions: vec![],
            fields: vec![
                field(&["color"], "Color", FieldKind::Color { alpha: false }),
                field(
                    &["illuminance"],
                    "Illuminance",
                    FieldKind::Number {
                        unit: "lx",
                        min: Some(0.0),
                    },
                ),
                field(&["shadows"], "Shadows", FieldKind::Bool),
            ],
        },
        ComponentInfo {
            id: "hydro.collider",
            version: 1,
            name: ColliderData::NAME,
            title: "Collider",
            category: "Physics",
            description: "The shape other objects collide with.",
            default: to_value(&ColliderData {
                shape: ColliderShape::Box {
                    size: [1.0, 1.0, 1.0],
                },
                sensor: false,
                layer: Default::default(),
            }),
            requires: vec![],
            conflicts: vec![],
            removable: true,
            readouts: vec![],
            presets: None,
            open_sections: vec![],
            behavior: false,
            synonyms: vec!["collision", "trigger", "hitbox"],
            live: vec![],
            events: vec![],
            actions: vec![],
            fields: vec![
                field(
                    &["shape"],
                    "Shape",
                    FieldKind::Variant {
                        options: vec![
                            VariantOption {
                                key: "box",
                                label: "Box",
                                default: json!({"size": [1.0, 1.0, 1.0]}),
                                fields: vec![field(
                                    &["size"],
                                    "Size",
                                    FieldKind::Vector3 { unit: "m" },
                                )],
                            },
                            VariantOption {
                                key: "sphere",
                                label: "Sphere",
                                default: json!({"radius": 0.5}),
                                fields: vec![field(&["radius"], "Radius", length(Some(0.001)))],
                            },
                            VariantOption {
                                key: "capsule",
                                label: "Capsule",
                                default: json!({"radius": 0.25, "height": 1.0}),
                                fields: vec![
                                    field(&["radius"], "Radius", length(Some(0.001))),
                                    field(&["height"], "Height", length(Some(0.001))),
                                ],
                            },
                        ],
                    },
                ),
                field(&["sensor"], "Sensor", FieldKind::Bool),
                field(
                    &["layer"],
                    "Layer",
                    FieldKind::Choice {
                        options: vec![
                            choice("default", "Default"),
                            choice("player", "Player"),
                            choice("enemy", "Enemy"),
                        ],
                    },
                )
                .help("What kind of thing this is. Zones, checkpoints and collectibles can react to one kind only."),
            ],
        },
        ComponentInfo {
            id: "hydro.rigid_body",
            version: 1,
            name: RigidBodyData::NAME,
            title: "Rigid Body",
            category: "Physics",
            description: "Lets physics move the object. Needs a collider.",
            default: to_value(&RigidBodyData {
                kind: BodyKind::Dynamic,
            }),
            requires: vec![ColliderData::NAME],
            conflicts: vec![CharacterMotorData::NAME],
            removable: true,
            readouts: vec![],
            presets: None,
            open_sections: vec![],
            behavior: false,
            synonyms: vec!["physics", "gravity", "mass"],
            live: vec![],
            events: vec![],
            actions: vec![],
            fields: vec![field(
                &["type"],
                "Body Type",
                FieldKind::Choice {
                    options: vec![
                        choice("dynamic", "Dynamic"),
                        choice("static", "Static"),
                        choice("kinematic", "Kinematic"),
                    ],
                },
            )],
        },
        ComponentInfo {
            id: "hydro.health",
            version: 1,
            name: HealthData::NAME,
            title: "Health",
            category: "Combat",
            description: "Hit points. The object dies once when they reach zero.",
            default: to_value(&HealthData::default()),
            requires: vec![],
            conflicts: vec![],
            removable: true,
            readouts: vec![],
            presets: None,
            open_sections: vec![],
            behavior: true,
            synonyms: vec!["hp", "life", "hit points", "damage"],
            live: vec![LiveInfo {
                key: "current",
                label: "Current",
                unit: "",
            }],
            events: vec![
                SignalInfo {
                    id: "damaged",
                    label: "On Damaged",
                    description: "Health went down.",
                    parameters: vec![amount()],
                    causes: vec![],
                },
                SignalInfo {
                    id: "healed",
                    label: "On Healed",
                    description: "Health went up.",
                    parameters: vec![amount()],
                    causes: vec![],
                },
                SignalInfo {
                    id: "died",
                    label: "On Died",
                    description: "Health reached zero. Sent once per life.",
                    parameters: vec![],
                    causes: vec![],
                },
            ],
            actions: vec![
                SignalInfo {
                    id: "damage",
                    label: "Damage",
                    description: "Removes health, unless the object is invulnerable.",
                    parameters: vec![amount()],
                    causes: vec!["damaged", "died"],
                },
                SignalInfo {
                    id: "heal",
                    label: "Heal",
                    description: "Adds health, up to the maximum.",
                    parameters: vec![amount()],
                    causes: vec!["healed"],
                },
                SignalInfo {
                    id: "kill",
                    label: "Kill",
                    description: "Sets health to zero.",
                    parameters: vec![],
                    causes: vec!["damaged", "died"],
                },
                SignalInfo {
                    id: "revive",
                    label: "Revive",
                    description: "Gives back the initial health and starts a new life.",
                    parameters: vec![],
                    causes: vec![],
                },
            ],
            fields: vec![
                field(
                    &["max"],
                    "Maximum",
                    FieldKind::Number {
                        unit: "",
                        min: Some(0.001),
                    },
                ),
                field(
                    &["initial"],
                    "Initial",
                    FieldKind::Number {
                        unit: "",
                        min: Some(0.001),
                    },
                ),
                field(
                    &["invulnerability"],
                    "Invulnerability",
                    FieldKind::Number {
                        unit: "s",
                        min: Some(0.0),
                    },
                ),
            ],
        },
        ComponentInfo {
            id: "hydro.character_motor",
            version: 1,
            name: CharacterMotorData::NAME,
            title: "Character Motor",
            category: "Movement",
            description: "Moves the object like a character: ground, slopes, steps, walls, gravity and jumps.",
            default: to_value(&CharacterMotorData::default()),
            requires: vec![ColliderData::NAME],
            conflicts: vec![RigidBodyData::NAME],
            removable: true,
            readouts: vec![],
            presets: None,
            open_sections: vec![],
            behavior: true,
            synonyms: vec!["controller", "walk", "run", "jump", "player", "movement"],
            live: vec![
                LiveInfo {
                    key: "grounded",
                    label: "On Ground",
                    unit: "",
                },
                LiveInfo {
                    key: "speed",
                    label: "Speed",
                    unit: " m/s",
                },
            ],
            events: vec![],
            actions: vec![],
            fields: vec![
                field(&["speed"], "Speed", speed()),
                field(&["sprintSpeed"], "Sprint Speed", speed()),
                field(
                    &["acceleration"],
                    "Acceleration",
                    FieldKind::Number {
                        unit: "m/s²",
                        min: Some(0.001),
                    },
                ),
                field(
                    &["gravity"],
                    "Gravity",
                    FieldKind::Number {
                        unit: "m/s²",
                        min: Some(0.001),
                    },
                ),
                field(&["jumpSpeed"], "Jump Speed", speed()),
                field(&["stepHeight"], "Step Height", length(Some(0.0))),
                field(
                    &["slopeLimit"],
                    "Slope Limit",
                    FieldKind::Angle { min: None },
                ),
            ],
        },
        ComponentInfo {
            id: "hydro.player_input",
            version: 1,
            name: PlayerInputData::NAME,
            title: "Player Input",
            category: "Movement",
            description: "Lets the player drive the Character Motor: move with W A S D or the arrows, Space to jump, Shift to sprint, C or Control to crouch, E to interact.",
            default: to_value(&PlayerInputData::default()),
            requires: vec![CharacterMotorData::NAME, ColliderData::NAME],
            conflicts: vec![],
            removable: true,
            readouts: vec![],
            presets: None,
            open_sections: vec![],
            behavior: true,
            synonyms: vec!["keyboard", "controls", "wasd", "zqsd"],
            live: vec![],
            events: vec![],
            actions: vec![],
            fields: vec![],
        },
        ComponentInfo {
            id: "hydro.first_person_camera",
            version: 1,
            name: FirstPersonCameraData::NAME,
            title: "First Person Camera",
            category: "Camera",
            description: "Puts the camera at the eyes of a target and turns it with the mouse. The target turns with the view.",
            default: to_value(&FirstPersonCameraData::default()),
            requires: vec![CameraData::NAME],
            conflicts: vec![],
            removable: true,
            readouts: vec![],
            presets: None,
            open_sections: vec![],
            behavior: true,
            synonyms: vec!["fps", "look", "mouse look", "view"],
            live: vec![],
            events: vec![],
            actions: vec![],
            fields: vec![
                field(&["target"], "Target", FieldKind::Object { required: true }),
                field(&["eyeHeight"], "Eye Height", length(Some(0.0))),
                field(
                    &["sensitivity"],
                    "Sensitivity",
                    FieldKind::Number {
                        unit: "",
                        min: Some(0.001),
                    },
                ),
                field(
                    &["pitchLimit"],
                    "Pitch Limit",
                    FieldKind::Angle { min: None },
                ),
            ],
        },
        first_person_controller(),
        third_person_camera(),
        top_down_camera(),
        aim_controller(),
        score(),
        collectible(),
        timer(),
        follow_target(),
        weapon(),
        contact_damage(),
        death_action(),
        interactable(),
        mover(),
        purchasable(),
        spawner(),
        wave_director(),
        animator(),
        game_flow(),
        ui_text(),
        crosshair(),
        ComponentInfo {
            id: "hydro.kill_zone",
            version: 1,
            name: KillZoneData::NAME,
            title: "Kill Zone",
            category: "World",
            description: "A volume characters must not stay in. Entering it sends them back to their last checkpoint, or takes all their health. Its collider becomes a trigger.",
            default: to_value(&KillZoneData::default()),
            requires: vec![ColliderData::NAME],
            conflicts: vec![
                CharacterMotorData::NAME,
                FirstPersonControllerData::NAME,
                CheckpointData::NAME,
            ],
            removable: true,
            readouts: vec![],
            presets: None,
            open_sections: vec![],
            behavior: true,
            synonyms: vec!["death", "pit", "void", "respawn", "fall", "out of bounds"],
            live: vec![],
            events: vec![SignalInfo {
                id: "entered",
                label: "On Entered",
                description: "A character entered the zone.",
                parameters: vec![],
                causes: vec![],
            }],
            actions: vec![],
            fields: vec![field(
                &["mode"],
                "Mode",
                FieldKind::Choice {
                    options: vec![choice("respawn", "Respawn"), choice("kill", "Kill")],
                },
            ), affects()],
        },
        ComponentInfo {
            id: "hydro.checkpoint",
            version: 1,
            name: CheckpointData::NAME,
            title: "Checkpoint",
            category: "World",
            description: "A place a character comes back to. Entering its volume makes it the respawn point. Its collider becomes a trigger.",
            default: to_value(&CheckpointData::default()),
            requires: vec![ColliderData::NAME],
            conflicts: vec![
                CharacterMotorData::NAME,
                FirstPersonControllerData::NAME,
                KillZoneData::NAME,
            ],
            removable: true,
            readouts: vec![],
            presets: None,
            open_sections: vec![],
            behavior: true,
            synonyms: vec!["spawn", "respawn", "save point", "start"],
            live: vec![],
            events: vec![SignalInfo {
                id: "reached",
                label: "On Reached",
                description: "A character made this its respawn point.",
                parameters: vec![],
                causes: vec![],
            }],
            actions: vec![],
            fields: vec![affects()],
        },
    ]
}

/// The choice of which characters a trigger reacts to.
fn affects() -> FieldInfo {
    field(
        &["affects"],
        "Affects",
        FieldKind::Choice {
            options: vec![
                choice("anything", "Anything"),
                choice("player", "Player"),
                choice("enemy", "Enemy"),
            ],
        },
    )
    .help("Which characters it reacts to, by the layer of their collider. A First Person Controller is on the Player layer.")
}

fn follow_target() -> ComponentInfo {
    ComponentInfo {
        requires: vec![CharacterMotorData::NAME, ColliderData::NAME],
        // One thing drives a character: the player or this, not both.
        conflicts: vec![PlayerInputData::NAME, FirstPersonControllerData::NAME],
        synonyms: vec!["ai", "chase", "enemy", "zombie", "follow", "pursue", "seek"],
        fields: vec![
            field(&["target"], "Target", FieldKind::Object { required: false })
                .help("The object to follow. Empty: the nearest character the player drives, which is what an enemy made from a prefab needs."),
            field(&["speed"], "Speed", speed())
                .help("Walking speed, never more than the speed of the Character Motor."),
            field(&["stopDistance"], "Stop Distance", length(Some(0.0)))
                .help("It stops this close to the target."),
            field(&["detectionRadius"], "Detection Radius", length(Some(0.001)))
                .help("It only notices a target this close, and gives up beyond."),
            field(&["navigate"], "Navigate Around Walls", FieldKind::Bool).help(
                "Finds its way around walls and through open doors, on one floor. Off: straight toward the target.",
            ),
        ],
        live: vec![LiveInfo {
            key: "chasing",
            label: "Chasing",
            unit: "",
        }],
        ..behavior(
            "hydro.follow_target",
            FollowTargetData::NAME,
            "Follow Target",
            "Movement",
            "Walks the character toward a target, or the nearest character the player drives, in a straight line. A dead or missing target is not followed.",
            to_value(&FollowTargetData::default()),
        )
    }
}

fn weapon() -> ComponentInfo {
    ComponentInfo {
        synonyms: vec!["gun", "shoot", "fire", "hitscan", "rifle", "pistol", "turret", "attack"],
        fields: vec![
            field(
                &["aim"],
                "Aim",
                FieldKind::Choice {
                    options: vec![choice("object", "Object"), choice("camera", "Camera")],
                },
            )
            .help("Object shoots from the object, the way it faces: seen from above, or a turret. Camera shoots from the active camera, the way it looks: first person."),
            field(
                &["damage"],
                "Damage",
                FieldKind::Number {
                    unit: "",
                    min: Some(0.001),
                },
            )
            .help("Health taken by one shot."),
            field(
                &["fireRate"],
                "Fire Rate",
                FieldKind::Number {
                    unit: "/s",
                    min: Some(0.001),
                },
            )
            .help("Shots per second while the left mouse button is held."),
            field(&["range"], "Range", length(Some(0.001)))
                .help("Farthest a shot goes."),
            field(
                &["magazine"],
                "Magazine",
                FieldKind::Number {
                    unit: "",
                    min: Some(0.0),
                },
            )
            .help("Shots before reloading, a whole number. 0 never reloads."),
            field(&["reloadTime"], "Reload Time", amount_of("s"))
                .help("Time a reload takes. R reloads before the magazine is empty."),
            affects(),
            field(&["limitedReserve"], "Limited Reserve", FieldKind::Bool)
                .section("Ammo")
                .help("Reloads take from a reserve of ammo. Off: the magazine refills endlessly."),
            field(
                &["reserve"],
                "Reserve",
                FieldKind::Number {
                    unit: "",
                    min: Some(0.0),
                },
            )
            .section("Ammo")
            .when(&["limitedReserve"])
            .help("Ammo outside the magazine when the game starts, a whole number."),
            field(
                &["maxReserve"],
                "Max Reserve",
                FieldKind::Number {
                    unit: "",
                    min: Some(0.0),
                },
            )
            .section("Ammo")
            .when(&["limitedReserve"])
            .help("Most ammo the reserve holds. Refill fills it up to this."),
        ],
        live: vec![
            LiveInfo {
                key: "ammo",
                label: "Ammo",
                unit: "",
            },
            LiveInfo {
                key: "reloading",
                label: "Reloading",
                unit: "",
            },
            LiveInfo {
                key: "reserve",
                label: "Reserve",
                unit: "",
            },
        ],
        events: vec![
            signal("fired", "On Fired", "A shot was fired."),
            signal(
                "hit",
                "On Hit",
                "A shot hit something with Health that it affects.",
            ),
            signal("reloaded", "On Reloaded", "The magazine is full again."),
        ],
        actions: vec![
            SignalInfo {
                causes: vec!["fired", "hit", "reloaded"],
                ..signal(
                    "fire",
                    "Fire",
                    "Fires one shot, if the weapon is ready and has ammo.",
                )
            },
            SignalInfo {
                causes: vec!["reloaded"],
                ..signal("reload", "Reload", "Starts a reload, unless the magazine is full.")
            },
            signal(
                "refill",
                "Refill",
                "Fills the reserve up to Max Reserve: a Max Ammo pickup, ammo bought.",
            ),
            SignalInfo {
                parameters: vec![amount()],
                ..signal(
                    "addAmmo",
                    "Add Ammo",
                    "Adds ammo to the reserve, never above Max Reserve.",
                )
            },
        ],
        ..behavior(
            "hydro.weapon",
            WeaponData::NAME,
            "Weapon",
            "Combat",
            "Shoots in a straight line: the first solid thing on the way is hit at once. The player fires with the left mouse button and reloads with R; a link can fire it too.",
            to_value(&WeaponData::default()),
        )
    }
}

fn contact_damage() -> ComponentInfo {
    ComponentInfo {
        requires: vec![ColliderData::NAME],
        conflicts: vec![
            CharacterMotorData::NAME,
            FirstPersonControllerData::NAME,
            KillZoneData::NAME,
            CheckpointData::NAME,
            CollectibleData::NAME,
        ],
        synonyms: vec![
            "spikes",
            "lava",
            "fire",
            "hurt",
            "trap",
            "poison",
            "damage zone",
        ],
        fields: vec![
            field(
                &["damage"],
                "Damage",
                FieldKind::Number {
                    unit: "",
                    min: Some(0.001),
                },
            )
            .help("Health taken each time."),
            field(
                &["interval"],
                "Interval",
                FieldKind::Number {
                    unit: "s",
                    min: Some(0.001),
                },
            )
            .help("Time between two hits on the same target, while it stays in the volume."),
            affects(),
        ],
        events: vec![signal(
            "hit",
            "On Hit",
            "It just hurt something: once per hit. A zombie's bite can play its attack.",
        )],
        ..behavior(
            "hydro.contact_damage",
            ContactDamageData::NAME,
            "Contact Damage",
            "Combat",
            "Hurts what stays in its volume: spikes, lava. Its collider becomes a trigger. For a solid thing that hurts, put it on a child with its own, slightly larger collider.",
            to_value(&ContactDamageData::default()),
        )
    }
}

fn death_action() -> ComponentInfo {
    ComponentInfo {
        requires: vec![HealthData::NAME],
        synonyms: vec!["die", "death", "destroy", "respawn", "despawn", "remove"],
        fields: vec![
            field(
                &["mode"],
                "Mode",
                FieldKind::Choice {
                    options: vec![
                        choice("disable", "Disable"),
                        choice("destroy", "Destroy"),
                        choice("respawn", "Respawn"),
                    ],
                },
            )
            .help("Disable hides the object and takes it out of the simulation. Destroy removes it. Respawn gives it a new life where it started, or at its last checkpoint."),
            field(&["delay"], "Delay", amount_of("s"))
                .help("Time between the death and what follows."),
        ],
        events: vec![signal(
            "executed",
            "On Executed",
            "The object was disabled, destroyed or respawned.",
        )],
        actions: vec![SignalInfo {
            causes: vec!["executed"],
            ..signal(
                "execute",
                "Execute",
                "Does it now, after the delay, without waiting for a death.",
            )
        }],
        ..behavior(
            "hydro.death_action",
            DeathActionData::NAME,
            "Death Action",
            "Combat",
            "What happens to the object when its Health reaches zero: disabled, destroyed or respawned.",
            to_value(&DeathActionData::default()),
        )
    }
}

fn interactable() -> ComponentInfo {
    ComponentInfo {
        conflicts: vec![
            CharacterMotorData::NAME,
            FirstPersonControllerData::NAME,
            KillZoneData::NAME,
            CheckpointData::NAME,
            CollectibleData::NAME,
        ],
        synonyms: vec!["use", "button", "lever", "switch", "interact", "press", "door"],
        fields: vec![
            field(
                &["mode"],
                "Mode",
                FieldKind::Choice {
                    options: vec![choice("press", "Press"), choice("trigger", "Trigger")],
                },
            )
            .help("Press: the player presses E within range. Trigger: a character walks into its collider, which needs a Collider on the object."),
            field(&["range"], "Range", length(Some(0.001)))
                .when_equals(&["mode"], "press")
                .help("How close the player must be to use it."),
            field(
                &["prompt"],
                "Prompt",
                FieldKind::Text {
                    max_length: PROMPT_MAX_LENGTH,
                    values_from: None,
                },
            )
            .when_equals(&["mode"], "press")
            .help("Shown at the bottom of the screen while the player can use it: E  OPEN. Empty: nothing is shown. Letters without accents."),
        ],
        events: vec![signal(
            "interacted",
            "On Interact",
            "The player used it, or a character walked into it.",
        )],
        actions: vec![
            signal(
                "enable",
                "Enable",
                "It can be used again, and its prompt shows again.",
            ),
            signal(
                "disable",
                "Disable",
                "It can no longer be used, and its prompt no longer shows: a door already paid for.",
            ),
        ],
        ..behavior(
            "hydro.interactable",
            InteractableData::NAME,
            "Interactable",
            "Gameplay",
            "Something the player can use: a button, a lever. What using it does is decided by its links.",
            to_value(&InteractableData::default()),
        )
    }
}

const MOVEMENT: &str = "Movement";
const JUMP: &str = "Jump & Gravity";
const VIEW: &str = "Camera";
const COLLISION: &str = "Collision";
const ADVANCED: &str = "Advanced";

fn first_person_controller() -> ComponentInfo {
    use crate::first_person::{FirstPersonPreset, PRESET_OWNED, preset_table};

    let acceleration = || FieldKind::Number {
        unit: "m/s²",
        min: Some(0.001),
    };
    let mut presets: Vec<ChoiceOption> = FirstPersonPreset::NAMED
        .iter()
        .map(|preset| ChoiceOption {
            coming_soon: !preset.is_available(),
            ..choice(preset.key(), preset.label())
        })
        .collect();
    presets.push(choice(
        FirstPersonPreset::Custom.key(),
        FirstPersonPreset::Custom.label(),
    ));

    ComponentInfo {
        id: "hydro.first_person_controller",
        version: 1,
        name: FirstPersonControllerData::NAME,
        title: "First Person Controller",
        category: "Movement",
        description: "A whole first person character: it reads the keys and the mouse, moves the object with its own capsule and drives a camera. Start from a preset, then tune.",
        default: to_value(&FirstPersonControllerData::default()),
        requires: vec![],
        // It brings its own capsule, its own motor and its own input.
        conflicts: vec![
            ColliderData::NAME,
            RigidBodyData::NAME,
            CharacterMotorData::NAME,
            PlayerInputData::NAME,
            KillZoneData::NAME,
            CheckpointData::NAME,
        ],
        removable: true,
        behavior: true,
        synonyms: vec![
            "fps", "player", "walk", "run", "jump", "crouch", "sprint", "preset", "tactical",
            "modern", "arena", "realistic", "retro",
        ],
        live: vec![
            LiveInfo {
                key: "grounded",
                label: "On Ground",
                unit: "",
            },
            LiveInfo {
                key: "speed",
                label: "Speed",
                unit: " m/s",
            },
            LiveInfo {
                key: "crouched",
                label: "Crouched",
                unit: "",
            },
        ],
        events: vec![],
        actions: vec![],
        readouts: vec![
            ReadoutInfo {
                label: "Jump Height",
                unit: "m",
                section: JUMP,
                formula: "jumpHeight",
                inputs: vec![vec!["jump", "velocity"], vec!["jump", "gravity"]],
                help: "Height a jump reaches on flat ground: velocity² / (2 × gravity).",
            },
            ReadoutInfo {
                label: "Jump Duration",
                unit: "s",
                section: JUMP,
                formula: "jumpDuration",
                inputs: vec![vec!["jump", "velocity"], vec!["jump", "gravity"]],
                help: "Time from takeoff to landing on flat ground: 2 × velocity / gravity.",
            },
        ],
        presets: Some(PresetInfo {
            field: "preset",
            base_field: "basedOn",
            custom: FirstPersonPreset::Custom.key(),
            owned: PRESET_OWNED.to_vec(),
            values: preset_table(),
        }),
        open_sections: vec![],
        fields: vec![
            field(&["preset"], "Preset", FieldKind::Choice { options: presets })
                .help("A named set of values. Changing a value below turns it into Custom."),
            field(&["camera"], "Camera", FieldKind::Object { required: true })
                .help("The camera object that shows what the character sees."),
            // Movement
            field(&["movement", "walkSpeed"], "Walk Speed", speed())
                .section(MOVEMENT)
                .help("Speed on the ground."),
            field(&["movement", "sprint"], "Sprint", FieldKind::Bool)
                .section(MOVEMENT)
                .help("Hold Shift to go faster."),
            field(&["movement", "sprintSpeed"], "Sprint Speed", speed())
                .section(MOVEMENT)
                .when(&["movement", "sprint"]),
            field(&["movement", "crouch"], "Crouch", FieldKind::Bool)
                .section(MOVEMENT)
                .help("Hold C or Control to get lower and slower."),
            field(&["movement", "crouchSpeed"], "Crouch Speed", speed())
                .section(MOVEMENT)
                .when(&["movement", "crouch"]),
            field(
                &["movement", "strafeMultiplier"],
                "Strafe Multiplier",
                amount_of("×"),
            )
            .section(MOVEMENT)
            .help("Multiplies the sideways part of the movement. 1 is as fast as forward."),
            field(
                &["movement", "backwardMultiplier"],
                "Backward Multiplier",
                amount_of("×"),
            )
            .section(MOVEMENT)
            .help("Multiplies the backward part of the movement."),
            field(
                &["movement", "groundAcceleration"],
                "Ground Acceleration",
                acceleration(),
            )
            .section(MOVEMENT)
            .help("How fast the character speeds up on the ground."),
            field(
                &["movement", "groundDeceleration"],
                "Ground Deceleration",
                acceleration(),
            )
            .section(MOVEMENT)
            .help("How fast the character slows down on the ground."),
            field(
                &["movement", "airAcceleration"],
                "Air Acceleration",
                amount_of("m/s²"),
            )
            .section(MOVEMENT)
            .help("How fast the speed changes in the air. 0 keeps the speed it left the ground with."),
            // Jump & Gravity
            field(&["jump", "enabled"], "Jump", FieldKind::Bool)
                .section(JUMP)
                .help("Space jumps. Gravity applies either way."),
            field(&["jump", "gravity"], "Gravity", acceleration()).section(JUMP),
            field(&["jump", "velocity"], "Jump Velocity", speed())
                .section(JUMP)
                .when(&["jump", "enabled"])
                .help("Upward speed a jump gives."),
            field(&["jump", "maxFallSpeed"], "Max Fall Speed", speed()).section(JUMP),
            field(&["jump", "coyoteTime"], "Coyote Time", amount_of("s"))
                .section(JUMP)
                .when(&["jump", "enabled"])
                .help("Time after walking off an edge during which a jump still works."),
            field(&["jump", "buffer"], "Jump Buffer", amount_of("s"))
                .section(JUMP)
                .when(&["jump", "enabled"])
                .help("Time a jump pressed too early waits for the ground."),
            // Camera
            field(&["view", "fovY"], "Vertical FOV", FieldKind::Angle { min: None })
                .section(VIEW)
                .help("Vertical field of view. Replaces the one of the camera while the game runs."),
            field(&["view", "fovEffects"], "FOV Effects", FieldKind::Bool)
                .section(VIEW)
                .help("Lets the field of view change with what the character does."),
            field(
                &["view", "sprintFovBoost"],
                "Sprint FOV Boost",
                angle_from_zero(),
            )
            .section(VIEW)
            .when(&["view", "fovEffects"])
            .help("Added to the field of view while sprinting."),
            field(&["view", "eyeHeight"], "Camera Height", length(Some(0.0)))
                .section(VIEW)
                .help("Height of the eyes above the feet."),
            field(&["view", "headBob"], "Head Bob", FieldKind::Bool).section(VIEW),
            field(
                &["view", "headBobAmplitude"],
                "Head Bob Amplitude",
                length(Some(0.0)),
            )
            .section(VIEW)
            .when(&["view", "headBob"]),
            field(
                &["view", "headBobFrequency"],
                "Head Bob Frequency",
                amount_of("Hz"),
            )
            .section(VIEW)
            .when(&["view", "headBob"])
            .help("Bobs per second at walking speed."),
            field(&["view", "tilt"], "Camera Tilt", FieldKind::Bool).section(VIEW),
            field(&["view", "tiltAngle"], "Tilt Angle", angle_from_zero())
                .section(VIEW)
                .when(&["view", "tilt"])
                .help("How far the view leans when strafing at walking speed."),
            field(&["view", "landingDip"], "Landing Dip", length(Some(0.0)))
                .section(VIEW)
                .help("How far the view dips on landing. 0 for none."),
            field(
                &["sensitivity"],
                "Sensitivity",
                FieldKind::Number {
                    unit: "",
                    min: Some(0.001),
                },
            )
            .section(VIEW)
            .help("Multiplies how far the view turns for a mouse movement. Not part of a preset."),
            field(&["pitchLimit"], "Pitch Limit", FieldKind::Angle { min: None })
                .section(VIEW)
                .help("How far up and down the view can turn. Not part of a preset."),
            // Collision
            field(&["collision", "height"], "Player Height", length(Some(0.001)))
                .section(COLLISION)
                .help("Total height of the capsule, caps included."),
            field(&["collision", "radius"], "Capsule Radius", length(Some(0.001)))
                .section(COLLISION),
            field(
                &["collision", "crouchHeight"],
                "Crouch Height",
                length(Some(0.001)),
            )
            .section(COLLISION)
            .when(&["movement", "crouch"])
            .help("Total height while crouched. The feet stay where they are."),
            field(&["collision", "stepHeight"], "Step Height", length(Some(0.0)))
                .section(COLLISION)
                .help("Tallest step climbed without jumping."),
            field(
                &["collision", "slopeLimit"],
                "Max Slope Angle",
                FieldKind::Angle { min: None },
            )
            .section(COLLISION),
            // Advanced
            field(
                &["movement", "model"],
                "Movement Model",
                FieldKind::Choice {
                    options: vec![choice("standard", "Standard"), choice("arena", "Arena")],
                },
            )
            .section(ADVANCED)
            .help("Standard goes toward the speed asked. Arena adds speed along the direction asked and keeps its momentum in the air."),
            field(&["movement", "airSpeedLimit"], "Air Speed Limit", speed())
                .section(ADVANCED)
                .when_equals(&["movement", "model"], "arena")
                .help("The speed that steering in the air cannot go beyond. A speed already above it is kept."),
            field(&["jump", "autoBunnyHop"], "Auto Bunny Hop", FieldKind::Bool)
                .section(ADVANCED)
                .when(&["jump", "enabled"])
                .help("Holding the jump key jumps again on every landing."),
        ],
    }
}

/// What every camera behavior and the Aim Controller share.
fn behavior(
    id: &'static str,
    name: &'static str,
    title: &'static str,
    category: &'static str,
    description: &'static str,
    default: Value,
) -> ComponentInfo {
    ComponentInfo {
        id,
        version: 1,
        name,
        title,
        category,
        description,
        default,
        requires: vec![],
        conflicts: vec![],
        removable: true,
        behavior: true,
        synonyms: vec![],
        fields: vec![],
        live: vec![],
        events: vec![],
        actions: vec![],
        readouts: vec![],
        presets: None,
        open_sections: vec![],
    }
}

fn per_second() -> FieldKind {
    FieldKind::Number {
        unit: "/s",
        min: Some(0.001),
    }
}

fn third_person_camera() -> ComponentInfo {
    ComponentInfo {
        requires: vec![CameraData::NAME],
        conflicts: vec![FirstPersonCameraData::NAME, TopDownCameraData::NAME],
        synonyms: vec!["tps", "orbit", "follow", "look", "view"],
        fields: vec![
            field(&["target"], "Target", FieldKind::Object { required: true })
                .help("The object the camera follows, usually the player."),
            field(&["distance"], "Distance", length(Some(0.001)))
                .help("How far behind the point it looks at."),
            field(&["height"], "Height", FieldKind::Number { unit: "m", min: None })
                .help("Height of the point it looks at above the feet of the target."),
            field(&["damping"], "Damping", per_second())
                .help("How fast the camera catches up with the target. Higher is tighter."),
            field(&["collisionRadius"], "Collision Radius", length(Some(0.001)))
                .help("Room the camera keeps around itself: it comes closer rather than go through a wall."),
            field(
                &["sensitivity"],
                "Sensitivity",
                FieldKind::Number {
                    unit: "",
                    min: Some(0.001),
                },
            ),
            field(&["lookUpLimit"], "Look Up Limit", angle_from_zero())
                .help("How far the view can look up from under the target."),
            field(&["lookDownLimit"], "Look Down Limit", angle_from_zero())
                .help("How far the view can look down from above the target."),
        ],
        ..behavior(
            "hydro.third_person_camera",
            ThirdPersonCameraData::NAME,
            "Third Person Camera",
            "Camera",
            "Orbits a target from behind, turned with the mouse. It comes closer rather than go through a wall.",
            to_value(&ThirdPersonCameraData::default()),
        )
    }
}

fn top_down_camera() -> ComponentInfo {
    ComponentInfo {
        requires: vec![CameraData::NAME],
        conflicts: vec![FirstPersonCameraData::NAME, ThirdPersonCameraData::NAME],
        synonyms: vec!["top-down", "overhead", "isometric", "follow", "view"],
        fields: vec![
            field(&["target"], "Target", FieldKind::Object { required: true })
                .help("The object the camera follows, usually the player."),
            field(&["height"], "Height", length(Some(0.001)))
                .help("Height of the camera above the target. An orthographic view shows this many meters from top to bottom."),
            field(&["tilt"], "Tilt", FieldKind::Angle { min: Some(10.0) })
                .help("Angle of the view under the horizon. 90° looks straight down."),
            field(&["orthographic"], "Orthographic", FieldKind::Bool)
                .help("No perspective: far things are as big as near ones."),
            field(&["damping"], "Damping", per_second())
                .help("How fast the camera catches up with the target. Higher is tighter."),
        ],
        ..behavior(
            "hydro.top_down_camera",
            TopDownCameraData::NAME,
            "Top Down Camera",
            "Camera",
            "Looks down at a target from a fixed angle and follows it. The pointer stays free, to aim with.",
            to_value(&TopDownCameraData::default()),
        )
    }
}

fn aim_controller() -> ComponentInfo {
    ComponentInfo {
        conflicts: vec![FirstPersonControllerData::NAME],
        synonyms: vec!["aim", "turn", "face", "rotate", "look at", "cursor"],
        live: vec![LiveInfo {
            key: "facing",
            label: "Facing",
            unit: "°",
        }],
        fields: vec![
            field(
                &["mode"],
                "Mode",
                FieldKind::Choice {
                    options: vec![
                        choice("moveDirection", "Move Direction"),
                        choice("cameraForward", "Camera Forward"),
                        choice("cursorGround", "Cursor on Ground"),
                    ],
                },
            )
            .help("Move Direction faces where the object goes. Camera Forward faces where the camera looks. Cursor on Ground faces the point of the ground under the pointer."),
            field(&["turnSpeed"], "Turn Speed", FieldKind::Angle { min: None })
                .help("Fastest turn, per second."),
        ],
        ..behavior(
            "hydro.aim_controller",
            AimControllerData::NAME,
            "Aim Controller",
            "Movement",
            "Turns the object around the vertical toward where it aims: where it moves, where the camera looks, or the pointer.",
            to_value(&AimControllerData::default()),
        )
    }
}

fn signal(id: &'static str, label: &'static str, description: &'static str) -> SignalInfo {
    SignalInfo {
        id,
        label,
        description,
        parameters: vec![],
        causes: vec![],
    }
}

fn score() -> ComponentInfo {
    ComponentInfo {
        synonyms: vec!["points", "coins", "count", "counter", "kills"],
        fields: vec![
            field(
                &["initial"],
                "Initial",
                FieldKind::Number {
                    unit: "",
                    min: None,
                },
            )
            .help("The score when the game starts. A whole number."),
        ],
        live: vec![LiveInfo {
            key: "value",
            label: "Value",
            unit: "",
        }],
        events: vec![signal("changed", "On Changed", "The score changed.")],
        actions: vec![
            SignalInfo {
                parameters: vec![amount()],
                causes: vec!["changed"],
                ..signal(
                    "add",
                    "Add",
                    "Adds to the score. A negative amount takes away.",
                )
            },
            SignalInfo {
                causes: vec!["changed"],
                ..signal(
                    "reset",
                    "Reset",
                    "Puts the score back to its initial value.",
                )
            },
        ],
        ..behavior(
            "hydro.score",
            ScoreData::NAME,
            "Score",
            "Gameplay",
            "A whole number that counts something: points, coins, kills. Other behaviors add to it through links.",
            to_value(&ScoreData::default()),
        )
    }
}

fn collectible() -> ComponentInfo {
    ComponentInfo {
        requires: vec![ColliderData::NAME],
        conflicts: vec![
            CharacterMotorData::NAME,
            FirstPersonControllerData::NAME,
            KillZoneData::NAME,
            CheckpointData::NAME,
        ],
        synonyms: vec!["coin", "pickup", "item", "collect", "gem", "star"],
        fields: vec![
            field(&["consume"], "Consume", FieldKind::Bool)
                .help("The object disappears once collected."),
            affects(),
        ],
        events: vec![signal(
            "collected",
            "On Collected",
            "A character touched it. Sent once.",
        )],
        ..behavior(
            "hydro.collectible",
            CollectibleData::NAME,
            "Collectible",
            "Gameplay",
            "Something a character picks up by touching it. Its collider becomes a trigger. It is collected once.",
            to_value(&CollectibleData::default()),
        )
    }
}

fn timer() -> ComponentInfo {
    ComponentInfo {
        synonyms: vec!["countdown", "clock", "time", "delay", "stopwatch"],
        fields: vec![
            field(
                &["duration"],
                "Duration",
                FieldKind::Number {
                    unit: "s",
                    min: Some(0.001),
                },
            ),
            field(
                &["mode"],
                "Mode",
                FieldKind::Choice {
                    options: vec![
                        choice("countdown", "Countdown"),
                        choice("elapsed", "Elapsed"),
                    ],
                },
            )
            .help("Countdown shows the time left. Elapsed shows the time gone by."),
            field(&["autoStart"], "Auto Start", FieldKind::Bool)
                .help("Starts counting when the game starts."),
        ],
        live: vec![
            LiveInfo {
                key: "time",
                label: "Time",
                unit: " s",
            },
            LiveInfo {
                key: "running",
                label: "Running",
                unit: "",
            },
        ],
        events: vec![signal(
            "finished",
            "On Finished",
            "The duration is over. Sent once per run.",
        )],
        actions: vec![
            signal("start", "Start", "Starts or resumes counting."),
            signal("stop", "Stop", "Stops counting and keeps the time."),
            signal(
                "reset",
                "Reset",
                "Goes back to the beginning, ready for a new run.",
            ),
        ],
        ..behavior(
            "hydro.timer",
            TimerData::NAME,
            "Timer",
            "Gameplay",
            "Counts game time and says once when it is done.",
            to_value(&TimerData::default()),
        )
    }
}

fn mover() -> ComponentInfo {
    ComponentInfo {
        synonyms: vec![
            "door", "slide", "move", "animate", "tween", "lift", "elevator", "bridge", "platform",
            "secret",
        ],
        fields: vec![
            field(&["offset"], "Offset", FieldKind::Vector3 { unit: "m" }).help(
                "Where the object goes when opened, from where it starts. 0, 4, 0 lifts it by 4 m.",
            ),
            field(
                &["duration"],
                "Duration",
                FieldKind::Number {
                    unit: "s",
                    min: Some(0.001),
                },
            )
            .help("Seconds a move takes. It starts and ends smoothly."),
        ],
        live: vec![
            LiveInfo {
                key: "open",
                label: "Open",
                unit: "",
            },
            LiveInfo {
                key: "moving",
                label: "Moving",
                unit: "",
            },
        ],
        events: vec![
            signal("opened", "On Opened", "It arrived at its offset."),
            signal("closed", "On Closed", "It arrived back where it started."),
        ],
        actions: vec![
            SignalInfo {
                causes: vec!["opened"],
                ..signal(
                    "open",
                    "Open",
                    "Moves to the offset. Nothing if already there or on its way.",
                )
            },
            SignalInfo {
                causes: vec!["closed"],
                ..signal("close", "Close", "Moves back to where it started.")
            },
            SignalInfo {
                causes: vec!["opened", "closed"],
                ..signal(
                    "toggle",
                    "Toggle",
                    "Opens it if it is closed or closing, closes it otherwise.",
                )
            },
        ],
        ..behavior(
            "hydro.mover",
            MoverData::NAME,
            "Mover",
            "World",
            "Moves the object by an offset and back, smoothly: a door that slides open, a bridge that comes down. Asked by links. It stays solid while it moves.",
            to_value(&MoverData::default()),
        )
    }
}

fn purchasable() -> ComponentInfo {
    ComponentInfo {
        synonyms: vec![
            "buy", "purchase", "price", "cost", "shop", "pay", "points", "door", "wall buy",
            "money",
        ],
        fields: vec![
            field(
                &["price"],
                "Price",
                FieldKind::Number {
                    unit: "",
                    min: Some(0.0),
                },
            )
            .help("Points taken from the Wallet when bought."),
            field(&["wallet"], "Wallet", FieldKind::Object { required: true })
                .help("The object whose Score is spent: the player's points."),
            field(&["once"], "Once", FieldKind::Bool)
                .help("Bought once only: a door. Off: bought again and again, such as ammo."),
        ],
        live: vec![LiveInfo {
            key: "bought",
            label: "Bought",
            unit: "",
        }],
        events: vec![
            signal(
                "purchased",
                "On Purchased",
                "The price was taken from the Wallet: open the door, give the weapon.",
            ),
            signal(
                "refused",
                "On Refused",
                "Not enough points: nothing was taken.",
            ),
        ],
        actions: vec![SignalInfo {
            causes: vec!["purchased", "refused"],
            ..signal(
                "buy",
                "Buy",
                "Takes the price from the Wallet if it has enough, in one step. Once bought with Once on, nothing more happens.",
            )
        }],
        ..behavior(
            "hydro.purchasable",
            PurchasableData::NAME,
            "Purchasable",
            "Gameplay",
            "Something bought with points: a door, a weapon on a wall, ammo. Link the use of an Interactable to Buy, and On Purchased to what is bought.",
            to_value(&PurchasableData::default()),
        )
    }
}

fn spawner() -> ComponentInfo {
    ComponentInfo {
        synonyms: vec![
            "spawn", "spawn point", "enemy", "zombie", "wave", "create", "instantiate", "prefab",
            "generator",
        ],
        fields: vec![
            field(
                &["prefab"],
                "Prefab",
                FieldKind::Asset {
                    asset_kind: "prefab",
                    required: true,
                },
            )
            .help("What is created: a prefab of the project (Object › Create Prefab)."),
            field(&["radius"], "Radius", length(Some(0.0))).help(
                "Copies appear at a random point within this distance, so that they do not appear inside one another. 0: exactly on the object.",
            ),
        ],
        live: vec![LiveInfo {
            key: "spawned",
            label: "Spawned",
            unit: "",
        }],
        events: vec![signal(
            "spawned",
            "On Spawned",
            "A copy was just created, once per copy.",
        )],
        actions: vec![SignalInfo {
            causes: vec!["spawned"],
            parameters: vec![ParameterInfo {
                name: "count",
                label: "Count",
                kind: "number",
            }],
            ..signal(
                "spawn",
                "Spawn",
                "Creates Count copies of the prefab around the object (1 when left out).",
            )
        }],
        ..behavior(
            "hydro.spawner",
            SpawnerData::NAME,
            "Spawner",
            "Gameplay",
            "Creates copies of a prefab around its object when asked: by a link, or by a Wave Director. Put one at each place enemies come from.",
            to_value(&SpawnerData::default()),
        )
    }
}

fn animator() -> ComponentInfo {
    let clip = |path: &'static str, label: &'static str, help: &'static str| {
        field(&[path], label, FieldKind::Clip)
            .section("Clips")
            .help(help)
    };
    let speed = |path: &'static str, label: &'static str, help: &'static str| {
        field(
            &[path],
            label,
            FieldKind::Number {
                unit: "m/s",
                min: Some(0.01),
            },
        )
        .section("Motion")
        .help(help)
    };
    ComponentInfo {
        requires: vec![MeshRendererData::NAME],
        synonyms: vec![
            "animation",
            "animate",
            "skeleton",
            "rig",
            "walk",
            "run",
            "idle",
            "attack",
            "death",
            "clip",
        ],
        open_sections: vec!["Motion"],
        fields: vec![
            clip("idle", "Idle", "Played while the character stands still."),
            clip(
                "walk",
                "Walk",
                "Played while it moves, faster or slower with its speed.",
            ),
            clip(
                "run",
                "Run",
                "Played above Run Speed. Empty: Walk, played faster.",
            ),
            clip(
                "attack",
                "Attack",
                "Played once by the Attack action, from a link.",
            ),
            clip(
                "hit",
                "Hit",
                "Played once by the Hit action: the character is hurt.",
            ),
            clip(
                "death",
                "Death",
                "Played once when its Health reaches zero; the last pose stays.",
            ),
            speed(
                "walkSpeed",
                "Walk Speed",
                "The speed the Walk clip was made for: its feet do not slide at that speed.",
            ),
            speed(
                "runSpeed",
                "Run Speed",
                "Above this speed, Run is played instead of Walk.",
            ),
            field(
                &["blend"],
                "Blend",
                FieldKind::Number {
                    unit: "s",
                    min: Some(0.0),
                },
            )
            .section("Motion")
            .help("Seconds to fade from one clip to the next."),
        ],
        live: vec![LiveInfo {
            key: "playing",
            label: "Playing",
            unit: "",
        }],
        events: vec![signal(
            "finished",
            "On Finished",
            "Attack, Hit or Death has played to its end.",
        )],
        actions: vec![
            SignalInfo {
                causes: vec!["finished"],
                ..signal(
                    "attack",
                    "Attack",
                    "Plays the Attack clip once, then goes back.",
                )
            },
            SignalInfo {
                causes: vec!["finished"],
                ..signal("hit", "Hit", "Plays the Hit clip once, then goes back.")
            },
        ],
        ..behavior(
            "hydro.animator",
            AnimatorData::NAME,
            "Animator",
            "Rendering",
            "Plays the animations of a model: idle, walk and run with the speed of the character above it, death when its Health reaches zero, attack and hit when a link asks.",
            to_value(&AnimatorData::default()),
        )
    }
}

fn wave_director() -> ComponentInfo {
    let count = |min: f64| FieldKind::Number {
        unit: "",
        min: Some(min),
    };
    let seconds = |min: f64| FieldKind::Number {
        unit: "s",
        min: Some(min),
    };
    ComponentInfo {
        synonyms: vec![
            "wave", "waves", "horde", "survival", "round", "director", "enemies", "zombies",
            "spawn",
        ],
        fields: vec![
            field(&["waves"], "Waves", count(0.0))
                .help("Waves to clear for the victory. 0: no end, the waves keep coming."),
            field(&["firstWave"], "First Wave", count(1.0)).help("Enemies of the first wave."),
            field(&["perWave"], "Per Wave", count(0.0))
                .help("Enemies added at each wave after the first: 5 then 3 gives 5, 8, 11."),
            field(&["maxAlive"], "Max Alive", count(1.0))
                .help("Enemies alive at the same time, at most. The others come as they die."),
            field(&["spawnInterval"], "Spawn Interval", seconds(0.001))
                .help("Seconds between two enemies."),
            field(&["breakTime"], "Break", seconds(0.0))
                .help("Seconds between the end of a wave and the next one."),
            field(&["startDelay"], "Start Delay", seconds(0.0))
                .help("Seconds before the first wave."),
            field(&["autoStart"], "Auto Start", FieldKind::Bool)
                .help("Starts when the game starts. Off: waits for its Start action, from a link."),
        ],
        live: vec![
            LiveInfo {
                key: "wave",
                label: "Wave",
                unit: "",
            },
            LiveInfo {
                key: "alive",
                label: "Alive",
                unit: "",
            },
            LiveInfo {
                key: "remaining",
                label: "Remaining",
                unit: "",
            },
            LiveInfo {
                key: "breakIn",
                label: "Next Wave In",
                unit: " s",
            },
        ],
        events: vec![
            signal("waveStarted", "On Wave Started", "A wave begins."),
            signal(
                "waveCleared",
                "On Wave Cleared",
                "Every enemy of the wave was created, then died or was removed.",
            ),
            signal(
                "enemyKilled",
                "On Enemy Killed",
                "An enemy of the waves died: link it to Score › Add.",
            ),
            signal("victory", "On Victory", "The last wave was cleared."),
        ],
        actions: vec![SignalInfo {
            causes: vec!["waveStarted"],
            ..signal(
                "start",
                "Start",
                "Starts the waves, after Start Delay. Nothing if they already started.",
            )
        }],
        ..behavior(
            "hydro.wave_director",
            WaveDirectorData::NAME,
            "Wave Director",
            "Gameplay",
            "Sends waves of enemies through the active Spawners of the scene, each bigger than the last, with a break between them, then announces the victory. One per game.",
            to_value(&WaveDirectorData::default()),
        )
    }
}

/// Every prefab or other asset a scene asks for, with the words to say when
/// it is missing: `(path, message)`. The editor checks the files before Play.
pub fn asset_references(scene: &crate::SceneFile) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for object in &scene.objects {
        for (name, data) in &object.components {
            let Some(info) = component(name) else {
                continue;
            };
            if !crate::components::is_enabled(data) || !scene.is_active_in_hierarchy(object.id) {
                continue;
            }
            for field in &info.fields {
                if !matches!(field.kind, FieldKind::Asset { .. }) {
                    continue;
                }
                let path = field
                    .path
                    .iter()
                    .try_fold(data, |value, key| value.get(key))
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                if !path.is_empty() {
                    found.push((
                        path.to_owned(),
                        format!(
                            "{} of “{}”: its {} {path} is missing. Choose another one in the inspector.",
                            info.title, object.name, field.label
                        ),
                    ));
                }
            }
        }
    }
    found
}

fn game_flow() -> ComponentInfo {
    ComponentInfo {
        synonyms: vec![
            "game over",
            "win",
            "lose",
            "victory",
            "defeat",
            "restart",
            "reset",
            "end",
            "level",
        ],
        live: vec![
            LiveInfo {
                key: "ended",
                label: "Ended",
                unit: "",
            },
            LiveInfo {
                key: "restartIn",
                label: "Restart In",
                unit: " s",
            },
        ],
        actions: vec![
            signal(
                "end",
                "End Game",
                "Freezes the game: physics, behaviors and controls stop. The picture and the interface stay. A restart lifts it.",
            ),
            SignalInfo {
                parameters: vec![ParameterInfo {
                    name: "delay",
                    label: "Delay",
                    kind: "number",
                }],
                ..signal(
                    "restart",
                    "Restart",
                    "Starts the scene again from the beginning after Delay seconds. Asked again while waiting, it is ignored.",
                )
            },
        ],
        ..behavior(
            "hydro.game_flow",
            GameFlowData::NAME,
            "Game Flow",
            "Gameplay",
            "Ends and restarts the game, through links: the player dies, End Game, then Restart after a few seconds.",
            to_value(&GameFlowData::default()),
        )
    }
}

fn ui_text() -> ComponentInfo {
    let point = |min| FieldKind::Number {
        unit: "pt",
        min: Some(min),
    };
    ComponentInfo {
        // Few settings: everything in view.
        open_sections: vec!["Style"],
        synonyms: vec![
            "hud", "label", "text", "ui", "interface", "message", "score display", "health bar",
        ],
        fields: vec![
            field(&["source"], "Source", FieldKind::Object { required: false })
                .help("The object whose values the text shows. Empty: this object."),
            field(
                &["text"],
                "Text",
                FieldKind::Text {
                    max_length: UI_TEXT_MAX_LENGTH,
                    values_from: Some("source"),
                },
            )
            .help("What is written. {value} is replaced by the value followed, {Component.key} by any live value of the source, such as {Weapon.reserve}. The default font has no accents."),
            field(
                &["value"],
                "Value",
                FieldKind::LiveValue {
                    object_field: "source",
                },
            )
            .help("The value of the running game written in place of {value}. Empty: the text is shown as it is."),
            field(
                &["decimals"],
                "Decimals",
                FieldKind::Number {
                    unit: "",
                    min: Some(0.0),
                },
            )
            .help("Digits after the decimal point of a number, from 0 to 3."),
            field(
                &["anchor"],
                "Anchor",
                FieldKind::Choice {
                    options: vec![
                        choice("topLeft", "Top Left"),
                        choice("top", "Top"),
                        choice("topRight", "Top Right"),
                        choice("left", "Left"),
                        choice("center", "Center"),
                        choice("right", "Right"),
                        choice("bottomLeft", "Bottom Left"),
                        choice("bottom", "Bottom"),
                        choice("bottomRight", "Bottom Right"),
                    ],
                },
            )
            .section("Layout")
            .help("The corner, edge or center of the screen the text keeps to."),
            field(&["offsetX"], "Offset X", point(-10_000.0))
                .section("Layout")
                .help("Distance from the anchor, toward the inside of the screen."),
            field(&["offsetY"], "Offset Y", point(-10_000.0))
                .section("Layout")
                .help("Distance from the anchor, toward the inside of the screen."),
            field(&["size"], "Size", point(1.0))
                .section("Style")
                .help("Height of the letters."),
            field(&["color"], "Color", FieldKind::Color { alpha: true }).section("Style"),
            field(&["visible"], "Visible at Start", FieldKind::Bool)
                .section("Style")
                .help("Shown when the game starts. The Show and Hide actions change it."),
        ],
        live: vec![
            LiveInfo {
                key: "text",
                label: "Shown",
                unit: "",
            },
            LiveInfo {
                key: "visible",
                label: "Visible",
                unit: "",
            },
        ],
        actions: vec![
            signal("show", "Show", "Shows the text."),
            signal("hide", "Hide", "Hides the text."),
        ],
        ..behavior(
            "hydro.ui_text",
            UiTextData::NAME,
            "UI Text",
            "Interface",
            "A line of text over the game: a score, a health count, a message. It can show a value of the running game. Drawn in Play and in the exported game only.",
            to_value(&UiTextData::default()),
        )
    }
}

fn crosshair() -> ComponentInfo {
    let point = |min| FieldKind::Number {
        unit: "pt",
        min: Some(min),
    };
    ComponentInfo {
        synonyms: vec![
            "reticle",
            "aim",
            "sight",
            "cursor",
            "hud",
            "ui",
            "interface",
        ],
        fields: vec![
            field(&["size"], "Size", point(0.5)).help("Length of each of the four bars."),
            field(&["thickness"], "Thickness", point(0.5)).help("Width of the bars."),
            field(&["gap"], "Gap", point(0.0)).help("Empty space at the center."),
            field(&["color"], "Color", FieldKind::Color { alpha: true }),
        ],
        ..behavior(
            "hydro.crosshair",
            CrosshairData::NAME,
            "Crosshair",
            "Interface",
            "The aiming mark at the exact center of the screen. Drawn in Play and in the exported game only.",
            to_value(&CrosshairData::default()),
        )
    }
}

fn speed() -> FieldKind {
    FieldKind::Number {
        unit: "m/s",
        min: Some(0.0),
    }
}

fn amount() -> ParameterInfo {
    ParameterInfo {
        name: "amount",
        label: "Amount",
        kind: "number",
    }
}

/// Every built-in component, in the order the editor lists them.
pub fn components() -> &'static [ComponentInfo] {
    static CATALOG: OnceLock<Vec<ComponentInfo>> = OnceLock::new();
    CATALOG.get_or_init(build)
}

pub fn component(name: &str) -> Option<&'static ComponentInfo> {
    components().iter().find(|info| info.name == name)
}

/// Prefix of the public identifiers of the built-in components.
pub const ID_PREFIX: &str = "hydro.";

/// Prefix the identifiers had before Hydro became the public name, when
/// the engine was public as D2O. Still read, never written.
pub const LEGACY_ID_PREFIX: &str = "d2o.";

/// The current form of a component identifier: `d2o.health` becomes
/// `hydro.health`; anything else is returned as it is.
pub fn migrate_id(id: &str) -> std::borrow::Cow<'_, str> {
    match id.strip_prefix(LEGACY_ID_PREFIX) {
        Some(rest) => format!("{ID_PREFIX}{rest}").into(),
        None => id.into(),
    }
}

/// The component with this stable identifier, in its current or its
/// former form. What reads identifiers written by someone else (a script,
/// a package) goes through here, so that an old one still works.
pub fn component_by_id(id: &str) -> Option<&'static ComponentInfo> {
    let id = migrate_id(id);
    components().iter().find(|info| info.id == id)
}

/// The object references of a scene that cannot be followed: a required
/// one left empty, or one that names an object that is gone. In words, for
/// the user, with the object and the property to fix.
pub fn broken_references(scene: &crate::SceneFile) -> Vec<String> {
    let mut problems = Vec::new();
    for object in &scene.objects {
        for (name, data) in &object.components {
            let Some(info) = component(name) else {
                continue;
            };
            if !crate::components::is_enabled(data) || !scene.is_active_in_hierarchy(object.id) {
                continue;
            }
            for field in &info.fields {
                if let FieldKind::Asset { required: true, .. } = field.kind {
                    let path = field
                        .path
                        .iter()
                        .try_fold(data, |value, key| value.get(key))
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    if path.is_empty() {
                        problems.push(format!(
                            "{} of “{}” has no {}. Choose one in the inspector.",
                            info.title, object.name, field.label
                        ));
                    }
                    continue;
                }
                let FieldKind::Object { required } = field.kind else {
                    continue;
                };
                let value = field
                    .path
                    .iter()
                    .try_fold(data, |value, key| value.get(key));
                let id = value
                    .and_then(Value::as_str)
                    .and_then(|text| uuid::Uuid::parse_str(text).ok());
                match id {
                    None if required => problems.push(format!(
                        "{} of “{}” has no {}. Choose one in the inspector.",
                        info.title, object.name, field.label
                    )),
                    Some(id) if scene.object(id).is_none() => problems.push(format!(
                        "{} of “{}”: its {} was deleted. Choose another one in the inspector.",
                        info.title, object.name, field.label
                    )),
                    _ => {}
                }
            }
        }
    }
    problems
}

/// `{"version": 1, "components": […]}` for the editor.
pub fn to_json() -> String {
    json!({
        "version": CATALOG_VERSION,
        "components": components(),
        // Where the links between events and actions of an object are kept.
        // It is not a component the user adds: the editor shows its links
        // under the behavior that announces each event.
        "bindingsComponent": BindingsData::NAME,
    })
    .to_string()
}

/// The data of a built-in component with every defaulted property written
/// out. Data that does not have the expected shape, and unknown components,
/// come back unchanged.
pub fn normalized(name: &str, value: &Value) -> Value {
    fn through<T: ComponentData>(value: &Value) -> Value {
        let Ok(data) = serde_json::from_value::<T>(value.clone()) else {
            return value.clone();
        };
        let mut written = to_value(&data);
        // The typed data does not know the on/off switch: carry it over.
        if let (Some(enabled), Value::Object(fields)) = (value.get(ENABLED_KEY), &mut written) {
            fields.insert(ENABLED_KEY.to_owned(), enabled.clone());
        }
        written
    }
    match name {
        HealthData::NAME => through::<HealthData>(value),
        CharacterMotorData::NAME => through::<CharacterMotorData>(value),
        PlayerInputData::NAME => through::<PlayerInputData>(value),
        FirstPersonCameraData::NAME => through::<FirstPersonCameraData>(value),
        FirstPersonControllerData::NAME => through::<FirstPersonControllerData>(value),
        ThirdPersonCameraData::NAME => through::<ThirdPersonCameraData>(value),
        TopDownCameraData::NAME => through::<TopDownCameraData>(value),
        AimControllerData::NAME => through::<AimControllerData>(value),
        BindingsData::NAME => through::<BindingsData>(value),
        ScoreData::NAME => through::<ScoreData>(value),
        CollectibleData::NAME => through::<CollectibleData>(value),
        TimerData::NAME => through::<TimerData>(value),
        DeathActionData::NAME => through::<DeathActionData>(value),
        InteractableData::NAME => through::<InteractableData>(value),
        MoverData::NAME => through::<MoverData>(value),
        WeaponData::NAME => through::<WeaponData>(value),
        ContactDamageData::NAME => through::<ContactDamageData>(value),
        FollowTargetData::NAME => through::<FollowTargetData>(value),
        KillZoneData::NAME => through::<KillZoneData>(value),
        CheckpointData::NAME => through::<CheckpointData>(value),
        GameFlowData::NAME => through::<GameFlowData>(value),
        UiTextData::NAME => through::<UiTextData>(value),
        CrosshairData::NAME => through::<CrosshairData>(value),
        TransformData::NAME => through::<TransformData>(value),
        MeshRendererData::NAME => through::<MeshRendererData>(value),
        CameraData::NAME => through::<CameraData>(value),
        DirectionalLightData::NAME => through::<DirectionalLightData>(value),
        ColliderData::NAME => through::<ColliderData>(value),
        RigidBodyData::NAME => through::<RigidBodyData>(value),
        _ => value.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::validate_component;

    #[test]
    fn every_default_is_valid_data_of_its_component() {
        for info in components() {
            validate_component(info.name, &info.default)
                .unwrap_or_else(|error| panic!("{}: {error}", info.name));
            assert_eq!(
                normalized(info.name, &info.default),
                info.default,
                "{}",
                info.name
            );
        }
    }

    #[test]
    fn every_field_points_at_existing_data() {
        fn lookup<'a>(mut value: &'a Value, path: &[&str]) -> Option<&'a Value> {
            for key in path {
                value = value.get(key)?;
            }
            Some(value)
        }
        for info in components() {
            for field in &info.fields {
                if matches!(field.kind, FieldKind::RotationDegrees) {
                    continue; // backed by `rotation`
                }
                let value = lookup(&info.default, &field.path)
                    .unwrap_or_else(|| panic!("{}.{:?} is missing", info.name, field.path));
                if let FieldKind::Variant { options } = &field.kind {
                    for option in options {
                        let mut data = info.default.clone();
                        data[field.path[0]] = json!({option.key: option.default});
                        validate_component(info.name, &data).unwrap_or_else(|error| {
                            panic!("{} {}: {error}", info.name, option.key)
                        });
                        for inner in &option.fields {
                            assert!(lookup(&option.default, &inner.path).is_some());
                        }
                    }
                    assert!(value.is_object());
                }
            }
            for needed in &info.requires {
                assert!(component(needed).is_some(), "{needed}");
            }
        }
    }

    #[test]
    fn normalizing_writes_defaults_and_leaves_the_unknown_alone() {
        assert_eq!(
            normalized("Transform", &json!({"position": [1, 2, 3]})),
            json!({"position": [1.0, 2.0, 3.0], "rotation": [0.0, 0.0, 0.0, 1.0], "scale": [1.0, 1.0, 1.0]})
        );
        let odd = json!({"position": "nowhere"});
        assert_eq!(normalized("Transform", &odd), odd);
        assert_eq!(normalized("Mystery", &odd), odd);
    }

    #[test]
    fn normalizing_keeps_decimal_numbers_short() {
        // A save must not turn 0.1 into 0.10000000149011612.
        let text = normalized("Transform", &json!({"position": [0.1, -2.35, 1e-3]})).to_string();
        assert!(text.contains("[0.1,-2.35,0.001]"), "{text}");
        // What `to_value` works around:
        assert_ne!(json!(0.1_f32).to_string(), "0.1");
    }

    #[test]
    fn catalog_serializes_with_its_version() {
        let value: Value = serde_json::from_str(&to_json()).unwrap();
        assert_eq!(value["version"], CATALOG_VERSION);
        assert_eq!(value["components"][0]["name"], "Transform");
        assert_eq!(value["components"][0]["fields"][0]["kind"], "vector3");
        assert_eq!(value["components"][0]["removable"], false);
    }

    #[test]
    fn identifiers_are_stable_unique_and_namespaced() {
        let mut seen = std::collections::HashSet::new();
        for info in components() {
            assert!(info.id.starts_with("hydro."), "{}", info.id);
            assert!(info.version >= 1);
            assert!(seen.insert(info.id), "{} is used twice", info.id);
            for signal in info.events.iter().chain(&info.actions) {
                assert!(!signal.id.is_empty() && !signal.label.is_empty());
            }
        }
        assert_eq!(component("Health").unwrap().id, "hydro.health");
    }

    #[test]
    fn a_former_identifier_finds_the_same_component() {
        let health = component("Health").unwrap();
        assert_eq!(component_by_id("hydro.health"), Some(health));
        assert_eq!(component_by_id("d2o.health"), Some(health));
        assert_eq!(
            migrate_id("d2o.first_person_controller"),
            "hydro.first_person_controller"
        );
        // Already current, or not ours: left as it is, so migrating twice changes nothing.
        assert_eq!(migrate_id("hydro.health"), "hydro.health");
        assert_eq!(migrate_id("acme.jetpack"), "acme.jetpack");
        assert_eq!(migrate_id(&migrate_id("d2o.score")), "hydro.score");
        assert!(component_by_id("d2o.mystery").is_none());
        for info in components() {
            let former = info.id.replacen(ID_PREFIX, LEGACY_ID_PREFIX, 1);
            assert_eq!(
                component_by_id(&former).map(|found| found.name),
                Some(info.name)
            );
        }
    }

    #[test]
    fn no_shipped_file_carries_a_former_public_identifier() {
        // Scenes store component names, not identifiers: nothing on disk
        // needs migrating. This keeps it true for every file the engine ships.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut files = Vec::new();
        let mut pending = vec![
            root.join("templates"),
            root.join("examples"),
            root.join("benchmarks"),
        ];
        while let Some(folder) = pending.pop() {
            for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    pending.push(path);
                } else if path.extension().is_some_and(|ext| ext == "json") {
                    files.push(path);
                }
            }
        }
        assert!(files.len() >= 10, "{} files", files.len());
        for path in files {
            let text = std::fs::read_to_string(&path).unwrap();
            assert!(!text.to_lowercase().contains("d2o"), "{}", path.display());
        }
    }

    #[test]
    fn only_behaviors_declare_events_actions_and_live_values() {
        for info in components() {
            if !info.behavior {
                assert!(info.events.is_empty() && info.live.is_empty());
                // Except the Transform: what any object can be asked.
                if info.name != TransformData::NAME {
                    assert!(info.actions.is_empty(), "{}", info.name);
                }
            }
        }
        let transform = component(TransformData::NAME).unwrap();
        assert_eq!(
            transform
                .actions
                .iter()
                .map(|action| action.id)
                .collect::<Vec<_>>(),
            ["activate", "deactivate"]
        );
        let health = component("Health").unwrap();
        assert!(health.behavior);
        assert!(health.events.iter().any(|event| event.id == "died"));
        assert!(health.actions.iter().any(|action| action.id == "damage"));
    }

    #[test]
    fn sections_help_and_dimming_reach_the_editor() {
        let value: Value = serde_json::from_str(&to_json()).unwrap();
        let controller = value["components"]
            .as_array()
            .unwrap()
            .iter()
            .find(|info| info["name"] == "FirstPersonController")
            .unwrap();
        let fields = controller["fields"].as_array().unwrap();
        let find = |label: &str| fields.iter().find(|field| field["label"] == label).unwrap();
        assert!(find("Preset").get("section").is_none());
        assert_eq!(find("Walk Speed")["section"], "Movement");
        assert_eq!(
            find("Sprint Speed")["enabledBy"]["path"],
            json!(["movement", "sprint"])
        );
        assert_eq!(find("Sprint Speed")["enabledBy"]["equals"], true);
        assert_eq!(find("Air Speed Limit")["enabledBy"]["equals"], "arena");
        assert_eq!(find("Tilt Angle")["min"], 0.0);
        assert!(find("Jump Velocity")["help"].is_string());
        assert_eq!(controller["readouts"][0]["formula"], "jumpHeight");
        assert_eq!(controller["presets"]["baseField"], "basedOn");
        assert_eq!(controller["presets"]["values"][1]["value"], "modern");
        // A component without presets says nothing about them.
        assert!(value["components"][0].get("presets").is_none());
        // Every section used is one of the five of the inspector.
        for field in fields {
            if let Some(section) = field.get("section") {
                assert!(
                    [MOVEMENT, JUMP, VIEW, COLLISION, ADVANCED]
                        .contains(&section.as_str().unwrap())
                );
            }
        }
    }

    /// Only Modern can be chosen while the First Person template is being
    /// validated; the four other presets are listed as coming soon.
    #[test]
    fn only_the_modern_preset_can_be_chosen() {
        let value: Value = serde_json::from_str(&to_json()).unwrap();
        let controller = value["components"]
            .as_array()
            .unwrap()
            .iter()
            .find(|info| info["name"] == "FirstPersonController")
            .unwrap();
        let options = controller["fields"]
            .as_array()
            .unwrap()
            .iter()
            .find(|field| field["label"] == "Preset")
            .unwrap()["options"]
            .as_array()
            .unwrap();
        let soon: Vec<&str> = options
            .iter()
            .filter(|option| option["comingSoon"] == true)
            .map(|option| option["value"].as_str().unwrap())
            .collect();
        let open: Vec<&str> = options
            .iter()
            .filter(|option| option.get("comingSoon").is_none())
            .map(|option| option["value"].as_str().unwrap())
            .collect();
        assert_eq!(soon, ["tactical", "arena", "realistic", "retro"]);
        assert_eq!(open, ["modern", "custom"]);
        let preset = |value: &str| {
            coming_soon_choice("FirstPersonController", &["preset".into()], &json!(value))
        };
        assert_eq!(preset("arena"), Some("Arena"));
        assert_eq!(preset("modern"), None);
        // The values of every preset stay in the table, for scenes that use one.
        assert_eq!(controller["presets"]["values"].as_array().unwrap().len(), 5);
    }

    /// The color of a Mesh Renderer only matters for a primitive: a model
    /// keeps its own materials, so the field is dimmed and says why.
    #[test]
    fn the_color_of_a_mesh_renderer_is_dimmed_for_a_model() {
        let value: Value = serde_json::from_str(&to_json()).unwrap();
        let renderer = value["components"]
            .as_array()
            .unwrap()
            .iter()
            .find(|info| info["name"] == "MeshRenderer")
            .unwrap();
        let color = renderer["fields"]
            .as_array()
            .unwrap()
            .iter()
            .find(|field| field["label"] == "Color")
            .unwrap();
        assert_eq!(
            color["enabledBy"],
            json!({"path": ["mesh", "primitive"], "present": true})
        );
        assert!(color["help"].as_str().unwrap().contains("model"));
        // The older rules keep their shape: no `present` key.
        let controller = value["components"]
            .as_array()
            .unwrap()
            .iter()
            .find(|info| info["name"] == "FirstPersonController")
            .unwrap();
        let rules: Vec<&Value> = controller["fields"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|field| field.get("enabledBy"))
            .collect();
        assert!(!rules.is_empty());
        assert!(rules.iter().all(|rule| rule.get("present").is_none()));
    }

    #[test]
    fn dimming_points_at_existing_properties() {
        for info in components() {
            for field in &info.fields {
                if let Some(rule) = &field.enabled_by {
                    let found = rule
                        .path
                        .iter()
                        .try_fold(&info.default, |v, key| v.get(key));
                    assert!(found.is_some(), "{} {:?}", info.name, rule.path);
                }
            }
            for readout in &info.readouts {
                for input in &readout.inputs {
                    assert!(
                        input
                            .iter()
                            .try_fold(&info.default, |v, key| v.get(key))
                            .is_some()
                    );
                }
            }
        }
    }

    #[test]
    fn normalizing_keeps_the_enabled_switch() {
        let written = normalized("Health", &json!({"max": 50, "enabled": false}));
        assert_eq!(written["enabled"], false);
        assert_eq!(written["max"], 50.0);
        assert_eq!(written["initial"], 100.0);
        assert!(normalized("Health", &json!({})).get("enabled").is_none());
    }
}
