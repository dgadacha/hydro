//! Prefab files (`*.prefab.json`): an object and everything below it, kept
//! in the project to be copied into a scene or created while the game runs.
//!
//! A copy placed in a scene is an ordinary object: it does not stay linked
//! to its prefab. A prefab only references its own objects.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::commands::copies_with_ids;
use crate::components::TransformData;
use crate::scene::{SceneFile, SceneObject};

/// Newest prefab format this build can read and write.
/// Version 2 (ADR 0007): asset references may be written by identifier.
pub const PREFAB_SCHEMA_VERSION: u32 = 2;

/// Where prefabs live, under the project's `assets` folder.
pub const PREFAB_FOLDER: &str = "prefabs";

/// End of a prefab file name.
pub const PREFAB_SUFFIX: &str = ".prefab.json";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrefabFile {
    pub schema_version: u32,
    /// Objects in display order; the first one is the root.
    pub objects: Vec<SceneObject>,
    /// Fields this build does not know, kept so that saving loses nothing.
    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, Value>,
}

/// What [`PrefabFile::from_scene`] had to leave out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Extraction {
    /// References to objects outside the prefab, emptied: one per value,
    /// as `Object › Component`.
    pub cleared: Vec<String>,
}

impl PrefabFile {
    /// The object `root` of `scene` and everything below it. The root keeps
    /// its rotation and scale but is placed at the origin, without parent.
    /// A reference to an object outside the prefab is emptied and reported.
    pub fn from_scene(scene: &SceneFile, root: Uuid) -> Result<(Self, Extraction), String> {
        if scene.object(root).is_none() {
            return Err(format!("object {root} does not exist"));
        }
        let members = scene.subtree(root);
        let outside: HashSet<String> = scene
            .objects
            .iter()
            .filter(|object| !members.contains(&object.id))
            .map(|object| object.id.to_string())
            .collect();
        let mut extraction = Extraction::default();
        let mut objects: Vec<SceneObject> = scene
            .objects
            .iter()
            .filter(|object| members.contains(&object.id))
            .cloned()
            .collect();
        // The root first, whatever the order of the scene.
        if let Some(index) = objects.iter().position(|object| object.id == root) {
            let first = objects.remove(index);
            objects.insert(0, first);
        }
        for object in &mut objects {
            for (name, data) in &mut object.components {
                let cleared = clear_ids(data, &outside);
                for _ in 0..cleared {
                    extraction.cleared.push(format!("{} › {name}", object.name));
                }
            }
            if object.id == root {
                object.parent = None;
                let mut transform = object.component::<TransformData>().unwrap_or_default();
                transform.position = [0.0; 3];
                object.set_component(&transform);
            }
        }
        let prefab = Self {
            schema_version: PREFAB_SCHEMA_VERSION,
            objects,
            extra: Default::default(),
        };
        prefab.validate()?;
        Ok((prefab, extraction))
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        let header: Value =
            serde_json::from_str(text).map_err(|error| format!("not a prefab: {error}"))?;
        let found = header.get("schemaVersion").and_then(Value::as_u64);
        if found.is_some_and(|found| found > u64::from(PREFAB_SCHEMA_VERSION)) {
            return Err(format!(
                "this prefab was saved by a newer Hydro (format {}, this one reads {PREFAB_SCHEMA_VERSION})",
                found.unwrap_or_default()
            ));
        }
        let prefab: Self =
            serde_json::from_value(header).map_err(|error| format!("not a prefab: {error}"))?;
        prefab.validate()?;
        Ok(prefab)
    }

    pub fn to_json(&self) -> String {
        let mut text = serde_json::to_string_pretty(self).unwrap_or_default();
        text.push('\n');
        text
    }

    /// One root, first, and a valid group of objects.
    pub fn validate(&self) -> Result<(), String> {
        let Some(root) = self.objects.first() else {
            return Err("a prefab holds at least one object".into());
        };
        if root.parent.is_some() || self.objects[1..].iter().any(|o| o.parent.is_none()) {
            return Err("a prefab has a single root object, listed first".into());
        }
        let scene = SceneFile {
            objects: self.objects.clone(),
            ..SceneFile::new("Prefab")
        };
        scene.validate().map_err(|errors| {
            errors
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ")
        })
    }

    /// The root's name: what the prefab is called.
    pub fn name(&self) -> &str {
        self.objects.first().map_or("", |root| root.name.as_str())
    }

    /// A new copy of the prefab, with new ids, its root at `position` under
    /// `parent`. Returns the objects, the root first.
    pub fn instantiate(&self, parent: Option<Uuid>, position: [f32; 3]) -> Vec<SceneObject> {
        self.instantiate_as(Uuid::new_v4(), parent, position)
    }

    /// The copy of the prefab whose root is `root`. The other objects get
    /// ids derived from it by [`instance_id`]: the same root always gives
    /// the same ids, so a copy can be found again after a reload (ADR 0007).
    pub fn instantiate_as(
        &self,
        root: Uuid,
        parent: Option<Uuid>,
        position: [f32; 3],
    ) -> Vec<SceneObject> {
        let prefab_root = self.objects.first().map(|object| object.id);
        let (mut copies, _) = copies_with_ids(&self.objects, |object| {
            if Some(object.id) == prefab_root {
                root
            } else {
                instance_id(root, object.id)
            }
        });
        if let Some(root) = copies.first_mut() {
            root.parent = parent;
            let mut transform = root.component::<TransformData>().unwrap_or_default();
            transform.position = position;
            root.set_component(&transform);
        }
        copies
    }
}

/// The id of the object `prefab_object` of a prefab in the copy whose root
/// is `copy_root`: `UUIDv5(copy_root, prefab_object as lowercase text)`.
pub fn instance_id(copy_root: Uuid, prefab_object: Uuid) -> Uuid {
    Uuid::new_v5(
        &copy_root,
        prefab_object.hyphenated().to_string().as_bytes(),
    )
}

/// The path of the prefab named `name`, relative to `assets`, with
/// characters a file name cannot hold replaced.
pub fn prefab_path(name: &str) -> String {
    let clean: String = name
        .trim()
        .chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | ':') || c.is_control() {
                '-'
            } else {
                c
            }
        })
        .collect();
    let clean = clean.trim_start_matches('.');
    let clean = if clean.is_empty() { "Prefab" } else { clean };
    format!("{PREFAB_FOLDER}/{clean}{PREFAB_SUFFIX}")
}

/// Empties every text of `value` that is one of `ids`; returns how many.
fn clear_ids(value: &mut Value, ids: &HashSet<String>) -> usize {
    match value {
        Value::String(text) if ids.contains(text.as_str()) => {
            *value = Value::Null;
            1
        }
        Value::Array(items) => items.iter_mut().map(|item| clear_ids(item, ids)).sum(),
        Value::Object(fields) => fields.values_mut().map(|item| clear_ids(item, ids)).sum(),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_prefab_keeps_the_fields_it_does_not_know() {
        let text = r#"{"schemaVersion": 1, "author": "kit", "objects": [{"id": "6a1f0c3e-9a41-4f1c-8b55-2d7f0e3a9b10",
            "name": "Coin", "note": "spins", "components": {}}]}"#;
        let prefab = PrefabFile::from_json(text).unwrap();
        let again: Value = serde_json::from_str(&prefab.to_json()).unwrap();
        assert_eq!(again["author"], "kit");
        assert_eq!(again["objects"][0]["note"], "spins");
        assert_eq!(PrefabFile::from_json(&prefab.to_json()).unwrap(), prefab);
    }
    use crate::SceneEditor;
    use crate::commands::SceneCommand;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn object(n: u128, name: &str, parent: Option<u128>, components: Value) -> SceneObject {
        let mut object = SceneObject::new(name);
        object.id = id(n);
        object.parent = parent.map(id);
        object.components = serde_json::from_value(components).unwrap();
        object
    }

    /// A zombie (1) with a body (2) and a bite (3) that names the zombie, a
    /// player (4) it is told to follow, and a link of the bite toward the
    /// player.
    fn scene() -> SceneFile {
        let link = |target: u128| {
            serde_json::json!({"links": [{"component": "Score", "event": "changed", "target": id(target),
                "targetComponent": "Score", "action": "reset"}]})
        };
        SceneFile {
            objects: vec![
                object(
                    4,
                    "Player",
                    None,
                    serde_json::json!({"Transform": {}, "Score": {}}),
                ),
                object(
                    1,
                    "Walker",
                    None,
                    serde_json::json!({
                        "Transform": {"position": [3, 1, -2], "scale": [2, 2, 2]},
                        "Score": {},
                        "FollowTarget": {"target": id(4)},
                        "Bindings": link(4),
                    }),
                ),
                object(2, "Body", Some(1), serde_json::json!({"Transform": {}})),
                object(
                    3,
                    "Bite",
                    Some(1),
                    serde_json::json!({
                        "Transform": {}, "Score": {}, "Bindings": link(1),
                    }),
                ),
            ],
            ..SceneFile::new("Main")
        }
    }

    #[test]
    fn a_prefab_keeps_the_subtree_and_empties_what_points_outside() {
        let (prefab, extraction) = PrefabFile::from_scene(&scene(), id(1)).unwrap();
        assert_eq!(prefab.name(), "Walker");
        let ids: Vec<Uuid> = prefab.objects.iter().map(|o| o.id).collect();
        assert_eq!(
            ids,
            [id(1), id(2), id(3)],
            "the root first, the player left out"
        );
        let root = &prefab.objects[0];
        assert_eq!(root.parent, None);
        let transform = root.component::<TransformData>().unwrap();
        assert_eq!(transform.position, [0.0; 3], "placed where it is created");
        assert_eq!(transform.scale, [2.0; 3]);
        // The follow target and the link toward the player are emptied.
        assert_eq!(root.components["FollowTarget"]["target"], Value::Null);
        assert_eq!(
            root.components["Bindings"]["links"][0]["target"],
            Value::Null
        );
        assert_eq!(
            extraction.cleared,
            ["Walker › Bindings", "Walker › FollowTarget"]
        );
        // The bite's link toward its own zombie stays.
        assert_eq!(
            prefab.objects[2].components["Bindings"]["links"][0]["target"],
            id(1).to_string()
        );
        // Written and read back the same.
        assert_eq!(PrefabFile::from_json(&prefab.to_json()).unwrap(), prefab);
    }

    #[test]
    fn two_copies_have_their_own_ids_and_their_own_links() {
        let (prefab, _) = PrefabFile::from_scene(&scene(), id(1)).unwrap();
        let first = prefab.instantiate(None, [5.0, 0.0, 1.0]);
        let second = prefab.instantiate(None, [0.0; 3]);
        let ids = |objects: &[SceneObject]| objects.iter().map(|o| o.id).collect::<HashSet<_>>();
        assert!(ids(&first).is_disjoint(&ids(&second)));
        assert!(ids(&first).is_disjoint(&ids(&prefab.objects)));
        assert_eq!(
            first[0].component::<TransformData>().unwrap().position,
            [5.0, 0.0, 1.0]
        );
        // Children under their own root; the bite names its own zombie.
        assert_eq!(first[1].parent, Some(first[0].id));
        assert_eq!(
            first[2].components["Bindings"]["links"][0]["target"],
            first[0].id.to_string()
        );
        assert_eq!(
            second[2].components["Bindings"]["links"][0]["target"],
            second[0].id.to_string()
        );
    }

    #[test]
    fn a_copy_derives_its_ids_from_its_root_the_same_way_every_time() {
        let (prefab, _) = PrefabFile::from_scene(&scene(), id(1)).unwrap();
        let root = Uuid::parse_str("00000000-0000-4000-8000-0000000000a1").unwrap();
        let first = prefab.instantiate_as(root, None, [0.0; 3]);
        let again = prefab.instantiate_as(root, None, [1.0; 3]);
        let ids = |objects: &[SceneObject]| objects.iter().map(|o| o.id).collect::<Vec<_>>();
        assert_eq!(ids(&first), ids(&again));
        assert_eq!(first[0].id, root);
        // UUIDv5 of the root and the prefab object's id as text: any tool
        // can compute it. Values from Python's uuid.uuid5.
        let body = Uuid::parse_str("00000000-0000-4000-8000-000000000002").unwrap();
        assert_eq!(
            instance_id(root, body).to_string(),
            "fc80e4c8-056e-5975-aca7-69aa3012d474"
        );
        assert_eq!(first[1].id, instance_id(root, prefab.objects[1].id));
        // Links inside the copy follow the derived ids.
        assert_eq!(first[1].parent, Some(root));
        assert_eq!(
            first[2].components["Bindings"]["links"][0]["target"],
            root.to_string()
        );
        // Another root, other ids.
        let other = prefab.instantiate_as(Uuid::new_v4(), None, [0.0; 3]);
        assert!(ids(&first).iter().all(|id| !ids(&other).contains(id)));
    }

    #[test]
    fn a_copy_is_added_to_a_scene_in_one_undo_step() {
        let (prefab, _) = PrefabFile::from_scene(&scene(), id(1)).unwrap();
        let mut editor = SceneEditor::new(scene());
        let objects = prefab.instantiate(None, [0.0, 1.0, 0.0]);
        let root = objects[0].id;
        let outcome = editor
            .transact("Add Walker", &[SceneCommand::AddObjects { objects }])
            .unwrap();
        assert_eq!(outcome.created, [root], "only the root is selected");
        assert_eq!(editor.scene().objects.len(), 7);
        editor.undo();
        assert_eq!(editor.scene().objects.len(), 4);
        // Adding the same objects twice is refused, the scene unchanged.
        let objects = prefab.instantiate(None, [0.0; 3]);
        let twice = [
            SceneCommand::AddObjects {
                objects: objects.clone(),
            },
            SceneCommand::AddObjects { objects },
        ];
        assert!(editor.transact("Twice", &twice).is_err());
        assert_eq!(editor.scene().objects.len(), 4);
    }

    #[test]
    fn files_from_a_newer_hydro_or_without_a_root_are_refused() {
        assert!(
            PrefabFile::from_json(r#"{"schemaVersion": 9, "objects": []}"#)
                .unwrap_err()
                .contains("newer")
        );
        assert!(PrefabFile::from_json(r#"{"schemaVersion": 1, "objects": []}"#).is_err());
        let orphan = format!(
            r#"{{"schemaVersion": 1, "objects": [{{"id": "{}", "name": "Child", "parent": "{}"}}]}}"#,
            id(2),
            id(1)
        );
        assert!(PrefabFile::from_json(&orphan).is_err());
    }

    #[test]
    fn a_name_becomes_a_file_of_the_prefabs_folder() {
        assert_eq!(prefab_path("Walker"), "prefabs/Walker.prefab.json");
        assert_eq!(prefab_path("A/B:C"), "prefabs/A-B-C.prefab.json");
        assert_eq!(prefab_path(" ..hidden "), "prefabs/hidden.prefab.json");
        assert_eq!(prefab_path("  "), "prefabs/Prefab.prefab.json");
        assert!(crate::paths::validate_relative(&prefab_path("A/B")).is_ok());
    }
}
