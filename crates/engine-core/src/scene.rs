//! Scene file format (`*.scene.json`).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::components::{ComponentData, validate_component};

/// Newest scene format this build can read and write.
/// Version 2 (ADR 0007): asset references may be written by identifier.
pub const SCENE_SCHEMA_VERSION: u32 = 2;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneFile {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    /// Objects in display order. Siblings keep the order of this list.
    pub objects: Vec<SceneObject>,
    /// Fields this build does not know, kept so that saving loses nothing.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneObject {
    pub id: Uuid,
    pub name: String,
    #[serde(default)]
    pub parent: Option<Uuid>,
    #[serde(default = "yes")]
    pub active: bool,
    /// Component name to raw JSON. Components this build does not know are
    /// kept untouched so that saving never loses data.
    #[serde(default)]
    pub components: BTreeMap<String, Value>,
    /// Fields this build does not know, kept so that saving loses nothing.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq)]
pub enum SceneError {
    /// The text is not valid JSON or does not have the scene shape.
    Json(String),
    /// The file was written by a newer engine.
    FutureSchema {
        found: u32,
        supported: u32,
    },
    DuplicateId(Uuid),
    MissingParent {
        object: Uuid,
        parent: Uuid,
    },
    /// The object is its own ancestor.
    Cycle(Uuid),
    Component {
        object: Uuid,
        component: String,
        message: String,
    },
    Io(String),
}

impl fmt::Display for SceneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(message) => write!(f, "invalid scene file: {message}"),
            Self::FutureSchema { found, supported } => write!(
                f,
                "scene uses format version {found}, this build supports up to {supported}; update the engine to open it"
            ),
            Self::DuplicateId(id) => write!(f, "two objects share the id {id}"),
            Self::MissingParent { object, parent } => {
                write!(
                    f,
                    "object {object} has a parent {parent} that does not exist"
                )
            }
            Self::Cycle(id) => write!(f, "object {id} is its own ancestor"),
            Self::Component {
                object,
                component,
                message,
            } => write!(f, "object {object}, component {component}: {message}"),
            Self::Io(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for SceneError {}

/// Joins several errors in one message, one per line.
pub fn describe(errors: &[SceneError]) -> String {
    errors
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n")
}

impl SceneObject {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            parent: None,
            active: true,
            components: BTreeMap::new(),
            extra: BTreeMap::new(),
        }
    }

    /// Typed copy of a built-in component, if present and well formed.
    pub fn component<T: ComponentData>(&self) -> Option<T> {
        self.components
            .get(T::NAME)
            .and_then(|value| serde_json::from_value(value.clone()).ok())
    }

    /// Like [`Self::component`], but `None` when the component is switched off.
    pub fn enabled_component<T: ComponentData>(&self) -> Option<T> {
        self.components
            .get(T::NAME)
            .filter(|value| crate::components::is_enabled(value))
            .and_then(|value| serde_json::from_value(value.clone()).ok())
    }

    pub fn has<T: ComponentData>(&self) -> bool {
        self.components.contains_key(T::NAME)
    }

    pub fn set_component<T: ComponentData>(&mut self, data: &T) {
        let value = crate::components::to_value(data);
        self.components.insert(T::NAME.to_owned(), value);
    }

    pub fn with<T: ComponentData>(mut self, data: &T) -> Self {
        self.set_component(data);
        self
    }
}

impl SceneFile {
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            schema_version: SCENE_SCHEMA_VERSION,
            id: format!("scene-{}", Uuid::new_v4()),
            name,
            objects: Vec::new(),
            extra: BTreeMap::new(),
        }
    }

    /// Parses and validates a scene. A scene from a newer format is refused
    /// before anything else is read.
    pub fn from_json(text: &str) -> Result<Self, Vec<SceneError>> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Header {
            schema_version: u32,
        }
        let header: Header = serde_json::from_str(text)
            .map_err(|error| vec![SceneError::Json(error.to_string())])?;
        if header.schema_version > SCENE_SCHEMA_VERSION {
            return Err(vec![SceneError::FutureSchema {
                found: header.schema_version,
                supported: SCENE_SCHEMA_VERSION,
            }]);
        }
        let scene: Self = serde_json::from_str(text)
            .map_err(|error| vec![SceneError::Json(error.to_string())])?;
        scene.validate()?;
        Ok(scene)
    }

    /// Pretty JSON with a trailing newline, stable across saves.
    pub fn to_json(&self) -> String {
        let mut text = serde_json::to_string_pretty(self).expect("scene serializes to JSON");
        text.push('\n');
        text
    }

    pub fn object(&self, id: Uuid) -> Option<&SceneObject> {
        self.objects.iter().find(|object| object.id == id)
    }

    /// True when the object and all its ancestors are active.
    pub fn is_active_in_hierarchy(&self, id: Uuid) -> bool {
        let mut current = self.object(id);
        let mut steps = 0;
        while let Some(object) = current {
            if !object.active {
                return false;
            }
            steps += 1;
            if steps > self.objects.len() {
                return false; // cycle: validation reports it
            }
            current = object.parent.and_then(|parent| self.object(parent));
        }
        true
    }

    /// Checks ids, parents, cycles and built-in components. Returns every problem found.
    pub fn validate(&self) -> Result<(), Vec<SceneError>> {
        let mut errors = Vec::new();
        if self.schema_version > SCENE_SCHEMA_VERSION {
            errors.push(SceneError::FutureSchema {
                found: self.schema_version,
                supported: SCENE_SCHEMA_VERSION,
            });
        }

        let mut parents: HashMap<Uuid, Option<Uuid>> = HashMap::new();
        for object in &self.objects {
            if parents.insert(object.id, object.parent).is_some() {
                errors.push(SceneError::DuplicateId(object.id));
            }
        }

        for object in &self.objects {
            if let Some(parent) = object.parent
                && !parents.contains_key(&parent)
            {
                errors.push(SceneError::MissingParent {
                    object: object.id,
                    parent,
                });
            }

            let mut seen = HashSet::from([object.id]);
            let mut current = object.parent;
            while let Some(ancestor) = current {
                if !seen.insert(ancestor) {
                    errors.push(SceneError::Cycle(object.id));
                    break;
                }
                current = parents.get(&ancestor).copied().flatten();
            }

            for (name, value) in &object.components {
                if let Err(message) = validate_component(name, value) {
                    errors.push(SceneError::Component {
                        object: object.id,
                        component: name.clone(),
                        message,
                    });
                }
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::{
        BodyKind, ColliderData, ColliderShape, MeshRendererData, MeshSource, PrimitiveShape,
        RigidBodyData, TransformData,
    };

    fn sample() -> SceneFile {
        let mut scene = SceneFile::new("Main");
        let parent = SceneObject::new("Parent").with(&TransformData::default());
        let mut child = SceneObject::new("Child")
            .with(&TransformData {
                position: [0.0, 1.0, 0.0],
                ..TransformData::default()
            })
            .with(&MeshRendererData {
                mesh: MeshSource::Primitive(PrimitiveShape::Cube),
                color: [1.0, 0.5, 0.25, 1.0],
            })
            .with(&ColliderData {
                shape: ColliderShape::Box { size: [1.0; 3] },
                sensor: false,
                layer: Default::default(),
            })
            .with(&RigidBodyData {
                kind: BodyKind::Dynamic,
            });
        child.parent = Some(parent.id);
        scene.objects = vec![parent, child];
        scene
    }

    #[test]
    fn round_trips_through_json() {
        let scene = sample();
        let text = scene.to_json();
        let reloaded = SceneFile::from_json(&text).unwrap();
        assert_eq!(reloaded, scene);
        assert_eq!(
            reloaded.to_json(),
            text,
            "saving twice gives the same bytes"
        );
        assert!(text.contains("\"schemaVersion\": 2"));
        assert!(text.contains("\"primitive\": \"cube\""));
        assert!(text.contains("\"type\": \"dynamic\""));
    }

    #[test]
    fn reads_the_format_of_the_specification() {
        let text = r#"{
          "schemaVersion": 1, "id": "scene-main", "name": "Main",
          "objects": [{
            "id": "550e8400-e29b-41d4-a716-446655440000",
            "name": "Player", "parent": null, "active": true,
            "components": {
              "Transform": {"position":[0,1,0],"rotation":[0,0,0,1],"scale":[1,1,1]},
              "CharacterController": {"speed":5,"jumpSpeed":6,"radius":0.35,"height":1.7}
            }
          }]
        }"#;
        let scene = SceneFile::from_json(text).unwrap();
        let player = &scene.objects[0];
        assert_eq!(
            player.component::<TransformData>().unwrap().position,
            [0.0, 1.0, 0.0]
        );
    }

    #[test]
    fn keeps_unknown_components_when_saving() {
        let mut scene = sample();
        let unknown = json!({"speed": 5, "nested": {"list": [1, 2, 3]}});
        scene.objects[0]
            .components
            .insert("FutureThing".into(), unknown.clone());
        let reloaded = SceneFile::from_json(&scene.to_json()).unwrap();
        assert_eq!(reloaded.objects[0].components["FutureThing"], unknown);
    }

    #[test]
    fn refuses_a_newer_format_even_with_unknown_shape() {
        let errors = SceneFile::from_json(r#"{"schemaVersion": 3, "whatever": true}"#).unwrap_err();
        assert_eq!(
            errors,
            vec![SceneError::FutureSchema {
                found: 3,
                supported: 2
            }]
        );
    }

    #[test]
    fn reports_duplicate_ids_missing_parents_and_cycles() {
        let mut scene = sample();
        let (a, b) = (scene.objects[0].id, scene.objects[1].id);

        scene.objects[0].parent = Some(b); // a -> b -> a
        let errors = scene.validate().unwrap_err();
        assert!(errors.contains(&SceneError::Cycle(a)));
        assert!(errors.contains(&SceneError::Cycle(b)));

        let mut scene = sample();
        let a = scene.objects[0].id;
        let ghost = Uuid::new_v4();
        scene.objects[0].parent = Some(ghost);
        assert!(
            scene
                .validate()
                .unwrap_err()
                .contains(&SceneError::MissingParent {
                    object: a,
                    parent: ghost
                })
        );

        let mut scene = sample();
        let a = scene.objects[0].id;
        scene.objects[1].id = a;
        scene.objects[1].parent = None;
        assert!(
            scene
                .validate()
                .unwrap_err()
                .contains(&SceneError::DuplicateId(a))
        );

        let mut scene = sample();
        let a = scene.objects[0].id;
        scene.objects[0].parent = Some(a);
        assert!(
            scene
                .validate()
                .unwrap_err()
                .contains(&SceneError::Cycle(a))
        );
    }

    #[test]
    fn reports_invalid_component_values() {
        let cases = [
            ("Transform", json!({"position": "nope"})),
            ("Transform", json!({"rotation": [0, 0, 0, 0]})),
            ("MeshRenderer", json!({"mesh": {"model": "../outside.glb"}})),
            ("MeshRenderer", json!({"mesh": {"primitive": "teapot"}})),
            ("Collider", json!({"shape": {"sphere": {"radius": 0}}})),
            (
                "Collider",
                json!({"shape": {"capsule": {"radius": 1, "height": 1}}}),
            ),
            ("RigidBody", json!({"type": "ghost"})),
            ("Camera", json!({"near": 5, "far": 1})),
        ];
        for (name, value) in cases {
            let mut scene = sample();
            scene.objects[0]
                .components
                .insert(name.into(), value.clone());
            let errors = scene.validate().unwrap_err();
            assert!(
                matches!(&errors[0], SceneError::Component { component, .. } if component == name),
                "{name} {value} should be rejected, got {errors:?}"
            );
        }
    }

    #[test]
    fn inactive_parents_deactivate_their_children() {
        let mut scene = sample();
        let child = scene.objects[1].id;
        assert!(scene.is_active_in_hierarchy(child));
        scene.objects[0].active = false;
        assert!(!scene.is_active_in_hierarchy(child));
    }
}
