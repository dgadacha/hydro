//! Edits of a scene. Every change the editor makes is one of these commands.
//!
//! A command names the single thing that changes. Setting the X position
//! sends `["position", "0"]` and one number: the other values keep their
//! full precision, whatever the editor displays.

use std::collections::{BTreeMap, HashSet};

use glam::{EulerRot, Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::bindings::{BindingData, BindingsData};
use crate::catalog;
use crate::components::{ComponentData, TransformData, to_value};
use crate::scene::{SceneFile, SceneObject, describe};

/// Longest object name the editor accepts, in bytes.
pub const MAX_NAME_BYTES: usize = 200;

/// Pseudo property of `Transform`: the rotation as Euler angles in degrees,
/// `[pitch X, yaw Y, roll Z]`, applied in Y, X, Z order.
pub const ROTATION_DEGREES: &str = "rotationDegrees";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SceneCommand {
    /// Adds an object at the end of its parent's children.
    CreateObject {
        /// Left out, the engine picks a new id and reports it.
        #[serde(default)]
        id: Option<Uuid>,
        name: String,
        #[serde(default)]
        parent: Option<Uuid>,
        #[serde(default)]
        components: BTreeMap<String, Value>,
    },
    /// Adds ready-made objects at the end of the scene, such as the copy of
    /// a prefab. Their ids must be new; their parents are among them or in
    /// the scene. The roots are reported as created.
    AddObjects {
        objects: Vec<SceneObject>,
    },
    /// Removes objects and everything below them.
    DeleteObjects {
        ids: Vec<Uuid>,
    },
    /// Copies objects and everything below them, with new ids, next to the originals.
    DuplicateObjects {
        ids: Vec<Uuid>,
    },
    Rename {
        id: Uuid,
        name: String,
    },
    SetActive {
        id: Uuid,
        active: bool,
    },
    /// Moves an object under `parent` (or to the root), before the sibling
    /// `before` or at the end. The object keeps its place in the world.
    Reparent {
        id: Uuid,
        #[serde(default)]
        parent: Option<Uuid>,
        #[serde(default)]
        before: Option<Uuid>,
    },
    /// Sets one value inside a component. `path` walks object keys and array
    /// indexes; an empty path replaces the whole component.
    SetProperty {
        id: Uuid,
        component: String,
        #[serde(default)]
        path: Vec<String>,
        value: Value,
    },
    /// Adds a component with the given data, or its default. Components it
    /// needs are added with their defaults.
    AddComponent {
        id: Uuid,
        component: String,
        #[serde(default)]
        value: Option<Value>,
    },
    RemoveComponent {
        id: Uuid,
        component: String,
    },
    /// Adds a link at the end of the links of an object: an event of one
    /// of its behaviors asks an action of another object.
    AddBinding {
        id: Uuid,
        binding: BindingData,
    },
    /// Removes the link at this position in the links of an object.
    RemoveBinding {
        id: Uuid,
        index: usize,
    },
}

/// What a transaction did, for the editor to follow up (select the new objects).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Outcome {
    /// Roots of what was created or duplicated, in command order.
    pub created: Vec<Uuid>,
    /// Every object that no longer exists.
    pub deleted: Vec<Uuid>,
}

impl SceneFile {
    /// Applies a group of commands to a copy and returns it only if every
    /// command succeeded and the result is a valid scene. `self` never changes.
    pub fn transact(&self, commands: &[SceneCommand]) -> Result<(SceneFile, Outcome), String> {
        if commands.is_empty() {
            return Err("a transaction needs at least one command".into());
        }
        let mut scene = self.clone();
        let mut outcome = Outcome::default();
        for command in commands {
            scene.apply(command, &mut outcome)?;
        }
        scene.validate().map_err(|errors| describe(&errors))?;
        Ok((scene, outcome))
    }

    fn index_of(&self, id: Uuid) -> Result<usize, String> {
        self.objects
            .iter()
            .position(|object| object.id == id)
            .ok_or_else(|| format!("object {id} does not exist"))
    }

    fn object_mut(&mut self, id: Uuid) -> Result<&mut SceneObject, String> {
        let index = self.index_of(id)?;
        Ok(&mut self.objects[index])
    }

    /// The object and everything below it.
    pub fn subtree(&self, root: Uuid) -> HashSet<Uuid> {
        let mut ids = HashSet::from([root]);
        loop {
            let before = ids.len();
            for object in &self.objects {
                if object.parent.is_some_and(|parent| ids.contains(&parent)) {
                    ids.insert(object.id);
                }
            }
            if ids.len() == before {
                return ids;
            }
        }
    }

    /// Transform of an object in world space, as a matrix.
    pub fn world_matrix(&self, id: Uuid) -> Mat4 {
        let mut matrix = Mat4::IDENTITY;
        let mut current = self.object(id);
        let mut steps = 0;
        while let Some(object) = current {
            matrix = local_matrix(object) * matrix;
            steps += 1;
            if steps > self.objects.len() {
                break; // cycle: validation reports it
            }
            current = object.parent.and_then(|parent| self.object(parent));
        }
        matrix
    }

    fn apply(&mut self, command: &SceneCommand, outcome: &mut Outcome) -> Result<(), String> {
        match command {
            SceneCommand::CreateObject {
                id,
                name,
                parent,
                components,
            } => {
                let id = id.unwrap_or_else(Uuid::new_v4);
                if self.object(id).is_some() {
                    return Err(format!("object {id} already exists"));
                }
                if let Some(parent) = parent {
                    self.index_of(*parent)?;
                }
                let mut object = SceneObject::new(clean_name(name)?);
                object.id = id;
                object.parent = *parent;
                object.components = components.clone();
                object
                    .components
                    .entry(TransformData::NAME.to_owned())
                    .or_insert_with(|| to_value(&TransformData::default()));
                self.objects.push(object);
                outcome.created.push(id);
            }
            SceneCommand::AddObjects { objects } => {
                let added: HashSet<Uuid> = objects.iter().map(|object| object.id).collect();
                if added.len() != objects.len() {
                    return Err("two added objects share an id".into());
                }
                for object in objects {
                    if self.object(object.id).is_some() {
                        return Err(format!("object {} already exists", object.id));
                    }
                    clean_name(&object.name)?;
                    match object.parent {
                        Some(parent) if added.contains(&parent) => {}
                        Some(parent) => {
                            self.index_of(parent)?;
                            outcome.created.push(object.id);
                        }
                        None => outcome.created.push(object.id),
                    }
                }
                self.objects.extend(objects.iter().cloned());
            }
            SceneCommand::DeleteObjects { ids } => {
                let mut doomed = HashSet::new();
                for id in ids {
                    self.index_of(*id)?;
                    doomed.extend(self.subtree(*id));
                }
                outcome.deleted.extend(
                    self.objects
                        .iter()
                        .filter(|object| doomed.contains(&object.id))
                        .map(|object| object.id),
                );
                self.objects.retain(|object| !doomed.contains(&object.id));
            }
            SceneCommand::DuplicateObjects { ids } => {
                // A selected child of a selected parent comes with its parent.
                let roots: Vec<Uuid> = ids
                    .iter()
                    .copied()
                    .filter(|id| {
                        !ids.iter()
                            .any(|other| other != id && self.subtree(*other).contains(id))
                    })
                    .collect();
                for root in roots {
                    self.index_of(root)?;
                    let members = self.subtree(root);
                    let originals: Vec<SceneObject> = self
                        .objects
                        .iter()
                        .filter(|object| members.contains(&object.id))
                        .cloned()
                        .collect();
                    let names: HashSet<&str> =
                        self.objects.iter().map(|o| o.name.as_str()).collect();
                    let root_name = self.object(root).map(|o| next_name(&o.name, &names));
                    let (mut copies, new_ids) = copies_with_new_ids(&originals);
                    if let Some(copy) = copies.iter_mut().find(|copy| copy.id == new_ids[&root]) {
                        copy.name = root_name.unwrap_or_default();
                    }
                    // Right after the last object of the original subtree.
                    let last = self
                        .objects
                        .iter()
                        .rposition(|object| members.contains(&object.id))
                        .unwrap_or(self.objects.len() - 1);
                    self.objects.splice(last + 1..last + 1, copies);
                    outcome.created.push(new_ids[&root]);
                }
            }
            SceneCommand::Rename { id, name } => {
                self.object_mut(*id)?.name = clean_name(name)?;
            }
            SceneCommand::SetActive { id, active } => {
                self.object_mut(*id)?.active = *active;
            }
            SceneCommand::Reparent { id, parent, before } => {
                self.index_of(*id)?;
                if let Some(parent) = parent {
                    self.index_of(*parent)?;
                    if self.subtree(*id).contains(parent) {
                        return Err(
                            "an object cannot be moved inside itself or one of its children".into(),
                        );
                    }
                }
                if let Some(before) = before {
                    if before == id {
                        return Err("an object cannot be placed before itself".into());
                    }
                    if self.object(*before).map(|sibling| sibling.parent) != Some(*parent) {
                        return Err("the sibling to insert before is not under that parent".into());
                    }
                    if self.subtree(*id).contains(before) {
                        return Err(
                            "the sibling to insert before is inside the moved object".into()
                        );
                    }
                }
                // Keep the place in the world.
                let world = self.world_matrix(*id);
                let parent_world =
                    parent.map_or(Mat4::IDENTITY, |parent| self.world_matrix(parent));
                let local = parent_world.inverse() * world;
                if !local.is_finite() {
                    return Err(
                        "the new parent has a zero scale: the object cannot keep its place".into(),
                    );
                }
                let (scale, rotation, translation) = local.to_scale_rotation_translation();

                // Move the whole subtree as one block of the list.
                let members = self.subtree(*id);
                let (block, mut rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.objects)
                    .into_iter()
                    .partition(|object| members.contains(&object.id));
                let at = match before {
                    Some(before) => rest
                        .iter()
                        .position(|object| object.id == *before)
                        .unwrap_or(rest.len()),
                    None => match parent {
                        // After the last object below the new parent.
                        Some(parent) => {
                            let family = subtree_of(&rest, *parent);
                            rest.iter()
                                .rposition(|object| family.contains(&object.id))
                                .map_or(rest.len(), |index| index + 1)
                        }
                        None => rest.len(),
                    },
                };
                rest.splice(at..at, block);
                self.objects = rest;

                let object = self.object_mut(*id)?;
                object.parent = *parent;
                let mut transform = object.component::<TransformData>().unwrap_or_default();
                transform.position = translation.to_array();
                transform.rotation = rotation.normalize().to_array();
                transform.scale = scale.to_array();
                object.set_component(&transform);
            }
            SceneCommand::SetProperty {
                id,
                component,
                path,
                value,
            } => {
                let object = self.object_mut(*id)?;
                let Some(current) = object.components.get(component) else {
                    return Err(format!("the object has no {component} component"));
                };
                // Fill in what the file left to defaults, so that every
                // property has a place to be written.
                let mut data = catalog::normalized(component, current);
                if component == TransformData::NAME
                    && path.first().map(String::as_str) == Some(ROTATION_DEGREES)
                {
                    set_rotation_degrees(&mut data, &path[1..], value)?;
                } else {
                    // An option announced as coming soon cannot be chosen,
                    // even when a scene already stores it.
                    if let Some(label) = catalog::coming_soon_choice(component, path, value) {
                        return Err(format!("{label} is coming soon and cannot be chosen yet."));
                    }
                    let before = data.clone();
                    set_at_path(&mut data, path, value.clone())?;
                    // Choosing a preset writes its values; changing one of
                    // them by hand makes the preset custom.
                    if let Some(presets) =
                        catalog::component(component).and_then(|info| info.presets.as_ref())
                    {
                        // 8 and 8.0 are the same value: compare what would be stored.
                        let changed = catalog::normalized(component, &data) != before;
                        presets.after_edit(&mut data, path, changed);
                    }
                }
                object.components.insert(component.clone(), data);
            }
            SceneCommand::AddComponent {
                id,
                component,
                value,
            } => {
                if component.trim().is_empty() {
                    return Err("a component needs a name".into());
                }
                let info = catalog::component(component);
                let object = self.object_mut(*id)?;
                if object.components.contains_key(component) {
                    return Err(format!("the object already has a {component} component"));
                }
                // Two components that both want to move the object, for example.
                for other in object.components.keys() {
                    let clash = info.is_some_and(|info| info.conflicts.contains(&other.as_str()))
                        || catalog::component(other)
                            .is_some_and(|theirs| theirs.conflicts.contains(&component.as_str()));
                    if clash {
                        let title = |name: &str| {
                            catalog::component(name).map_or(name.to_owned(), |i| i.title.to_owned())
                        };
                        return Err(format!(
                            "{} and {} cannot be on the same object: remove {} first.",
                            title(component),
                            title(other),
                            title(other)
                        ));
                    }
                }
                let data = match (value, info) {
                    (Some(value), _) => value.clone(),
                    (None, Some(info)) => info.default.clone(),
                    (None, None) => {
                        return Err(format!("{component} is not a known component"));
                    }
                };
                object.components.insert(component.clone(), data);
                for needed in info
                    .map(|info| info.requires.as_slice())
                    .unwrap_or_default()
                {
                    if !object.components.contains_key(*needed)
                        && let Some(dependency) = catalog::component(needed)
                    {
                        object
                            .components
                            .insert((*needed).to_owned(), dependency.default.clone());
                    }
                }
            }
            SceneCommand::RemoveComponent { id, component } => {
                if component == TransformData::NAME {
                    return Err("every object keeps its Transform".into());
                }
                let object = self.object_mut(*id)?;
                if object.components.remove(component).is_none() {
                    return Err(format!("the object has no {component} component"));
                }
                // Refuse to leave another component without what it needs.
                for name in object.components.keys() {
                    if catalog::component(name)
                        .is_some_and(|info| info.requires.contains(&component.as_str()))
                    {
                        return Err(format!("{name} needs {component}: remove {name} first"));
                    }
                }
                // Its links go with it: they would announce nothing.
                if let Some(mut bindings) = object.component::<BindingsData>() {
                    bindings.links.retain(|link| &link.component != component);
                    store_bindings(object, &bindings);
                }
            }
            SceneCommand::AddBinding { id, binding } => {
                let object = self.object_mut(*id)?;
                if !object.components.contains_key(&binding.component) {
                    return Err(format!("the object has no {} component", binding.component));
                }
                let mut bindings = object.component::<BindingsData>().unwrap_or_default();
                bindings.links.push(binding.clone());
                store_bindings(object, &bindings);
            }
            SceneCommand::RemoveBinding { id, index } => {
                let object = self.object_mut(*id)?;
                let mut bindings = object.component::<BindingsData>().unwrap_or_default();
                if *index >= bindings.links.len() {
                    return Err(format!("the object has no link {}", index + 1));
                }
                bindings.links.remove(*index);
                store_bindings(object, &bindings);
            }
        }
        Ok(())
    }
}

/// Writes the links of an object. An object without links has no
/// `Bindings` component at all.
fn store_bindings(object: &mut SceneObject, bindings: &BindingsData) {
    if bindings.links.is_empty() {
        object.components.remove(BindingsData::NAME);
    } else {
        object.set_component(bindings);
    }
}

/// Copies of `objects` with new ids. A reference to one of them (parent,
/// object field, link target) follows the copy; a reference to anything
/// else stays as it is. Also returns the new id of each original.
pub fn copies_with_new_ids(objects: &[SceneObject]) -> (Vec<SceneObject>, BTreeMap<Uuid, Uuid>) {
    copies_with_ids(objects, |_| Uuid::new_v4())
}

/// Copies of `objects`, each with the id `new_id` gives it. References
/// follow the copies as in [`copies_with_new_ids`].
pub fn copies_with_ids(
    objects: &[SceneObject],
    new_id: impl Fn(&SceneObject) -> Uuid,
) -> (Vec<SceneObject>, BTreeMap<Uuid, Uuid>) {
    let new_ids: BTreeMap<Uuid, Uuid> = objects
        .iter()
        .map(|object| (object.id, new_id(object)))
        .collect();
    let renamed: BTreeMap<String, String> = new_ids
        .iter()
        .map(|(old, new)| (old.to_string(), new.to_string()))
        .collect();
    let copies = objects
        .iter()
        .map(|original| {
            let mut copy = original.clone();
            for data in copy.components.values_mut() {
                remap_ids(data, &renamed);
            }
            copy.id = new_ids[&original.id];
            copy.parent = original
                .parent
                .map(|parent| new_ids.get(&parent).copied().unwrap_or(parent));
            copy
        })
        .collect();
    (copies, new_ids)
}

/// Replaces every text that is one of the given ids by its new id.
fn remap_ids(value: &mut Value, renamed: &BTreeMap<String, String>) {
    match value {
        Value::String(text) => {
            if let Some(new) = renamed.get(text.as_str()) {
                *text = new.clone();
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|item| remap_ids(item, renamed)),
        Value::Object(fields) => fields
            .values_mut()
            .for_each(|item| remap_ids(item, renamed)),
        _ => {}
    }
}

fn subtree_of(objects: &[SceneObject], root: Uuid) -> HashSet<Uuid> {
    let mut ids = HashSet::from([root]);
    loop {
        let before = ids.len();
        for object in objects {
            if object.parent.is_some_and(|parent| ids.contains(&parent)) {
                ids.insert(object.id);
            }
        }
        if ids.len() == before {
            return ids;
        }
    }
}

fn local_matrix(object: &SceneObject) -> Mat4 {
    let transform = object.component::<TransformData>().unwrap_or_default();
    Mat4::from_scale_rotation_translation(
        Vec3::from_array(transform.scale),
        Quat::from_array(transform.rotation).normalize(),
        Vec3::from_array(transform.position),
    )
}

fn clean_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("an object needs a name".into());
    }
    if name.len() > MAX_NAME_BYTES {
        return Err("this name is too long".into());
    }
    if name.chars().any(char::is_control) {
        return Err("a name cannot contain control characters".into());
    }
    Ok(name.to_owned())
}

/// "Crate" gives "Crate 2", "Crate 2" gives "Crate 3", skipping names in use.
fn next_name(name: &str, taken: &HashSet<&str>) -> String {
    let (stem, mut number) = match name.rsplit_once(' ') {
        Some((stem, digits)) if !stem.is_empty() => match digits.parse::<u32>() {
            Ok(number) => (stem, number),
            Err(_) => (name, 1),
        },
        _ => (name, 1),
    };
    loop {
        number = number.saturating_add(1);
        let candidate = format!("{stem} {number}");
        if !taken.contains(candidate.as_str()) || number == u32::MAX {
            return candidate;
        }
    }
}

fn set_at_path(data: &mut Value, path: &[String], value: Value) -> Result<(), String> {
    let Some((last, parents)) = path.split_last() else {
        *data = value;
        return Ok(());
    };
    let mut current = data;
    for key in parents {
        current = step(current, key)?;
    }
    match current {
        Value::Object(fields) => {
            fields.insert(last.clone(), value);
            Ok(())
        }
        Value::Array(_) => {
            *step(current, last)? = value;
            Ok(())
        }
        _ => Err(format!("{last} is not inside an object or a list")),
    }
}

fn step<'a>(value: &'a mut Value, key: &str) -> Result<&'a mut Value, String> {
    match value {
        Value::Object(fields) => fields
            .get_mut(key)
            .ok_or_else(|| format!("there is no property named {key}")),
        Value::Array(items) => {
            let index: usize = key
                .parse()
                .map_err(|_| format!("{key} is not a position in a list"))?;
            items
                .get_mut(index)
                .ok_or_else(|| format!("the list has no element {index}"))
        }
        _ => Err(format!("{key} is not inside an object or a list")),
    }
}

/// Euler angles in degrees `[pitch, yaw, roll]` of a rotation.
pub fn rotation_degrees(rotation: [f32; 4]) -> [f32; 3] {
    let (yaw, pitch, roll) = Quat::from_array(rotation)
        .normalize()
        .to_euler(EulerRot::YXZ);
    // A half turn is 180, never -180: the same angle, shown as typed.
    [pitch, yaw, roll].map(|angle| {
        let degrees = angle.to_degrees();
        if degrees <= -179.9995 { 180.0 } else { degrees }
    })
}

/// Changes one Euler angle (path `["0"]`, `["1"]` or `["2"]`) or the three
/// (empty path), computed from the stored quaternion at full precision.
fn set_rotation_degrees(data: &mut Value, path: &[String], value: &Value) -> Result<(), String> {
    let mut transform: TransformData =
        serde_json::from_value(data.clone()).map_err(|error| error.to_string())?;
    let mut degrees = rotation_degrees(transform.rotation);
    let number = |value: &Value| -> Result<f32, String> {
        let number = value.as_f64().ok_or("an angle must be a number")? as f32;
        if number.is_finite() {
            Ok(number)
        } else {
            Err("an angle must be finite".into())
        }
    };
    match path {
        [] => {
            let items = value
                .as_array()
                .filter(|items| items.len() == 3)
                .ok_or("a rotation is three angles")?;
            for (slot, item) in degrees.iter_mut().zip(items) {
                *slot = number(item)?;
            }
        }
        [axis] => {
            let index: usize = axis.parse().map_err(|_| "an axis is 0, 1 or 2")?;
            *degrees.get_mut(index).ok_or("an axis is 0, 1 or 2")? = number(value)?;
        }
        _ => return Err("a rotation has no deeper property".into()),
    }
    transform.rotation = Quat::from_euler(
        EulerRot::YXZ,
        degrees[1].to_radians(),
        degrees[0].to_radians(),
        degrees[2].to_radians(),
    )
    .normalize()
    .to_array();
    let Value::Object(fields) = data else {
        return Err("Transform must be an object".into());
    };
    fields.insert("rotation".into(), to_value(&transform.rotation));
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::{ColliderData, RigidBodyData};

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    /// Rig(1) > Camera(2); Crate(3) with an unknown component; Ground(4).
    fn scene() -> SceneFile {
        SceneFile::from_json(
            r#"{"schemaVersion":1,"id":"scene-test","name":"Test","objects":[
              {"id":"00000000-0000-0000-0000-000000000001","name":"Rig","parent":null,"active":true,
               "components":{"Transform":{"position":[10,0,0],"rotation":[0,0.70710678,0,0.70710678],"scale":[2,2,2]}}},
              {"id":"00000000-0000-0000-0000-000000000002","name":"Camera","parent":"00000000-0000-0000-0000-000000000001","active":true,
               "components":{"Transform":{"position":[0,0,1]},"Camera":{}}},
              {"id":"00000000-0000-0000-0000-000000000003","name":"Crate","parent":null,"active":true,
               "components":{"Transform":{"position":[0.123456789,2,3]},"Mystery":{"level":7,"tags":["a"]}}},
              {"id":"00000000-0000-0000-0000-000000000004","name":"Ground","parent":null,"active":true,"components":{}}
            ]}"#,
        )
        .unwrap()
    }

    fn run(scene: &SceneFile, command: SceneCommand) -> Result<(SceneFile, Outcome), String> {
        scene.transact(&[command])
    }

    fn names(scene: &SceneFile) -> Vec<&str> {
        scene.objects.iter().map(|o| o.name.as_str()).collect()
    }

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 1e-4
    }

    #[test]
    fn commands_read_from_json() {
        let command: SceneCommand = serde_json::from_str(
            r#"{"type":"setProperty","id":"00000000-0000-0000-0000-000000000003","component":"Transform","path":["position","0"],"value":5}"#,
        )
        .unwrap();
        assert!(
            matches!(command, SceneCommand::SetProperty { ref path, .. } if path == &["position", "0"])
        );
        let create: SceneCommand =
            serde_json::from_str(r#"{"type":"createObject","name":"Empty"}"#).unwrap();
        assert!(matches!(
            create,
            SceneCommand::CreateObject {
                id: None,
                parent: None,
                ..
            }
        ));
    }

    #[test]
    fn create_gives_a_transform_and_reports_the_id() {
        let (after, outcome) = run(
            &scene(),
            SceneCommand::CreateObject {
                id: None,
                name: "  Lamp ".into(),
                parent: Some(id(1)),
                components: BTreeMap::new(),
            },
        )
        .unwrap();
        let created = after.object(outcome.created[0]).unwrap();
        assert_eq!(created.name, "Lamp");
        assert_eq!(created.parent, Some(id(1)));
        assert!(created.has::<TransformData>());
        assert!(
            run(
                &scene(),
                SceneCommand::CreateObject {
                    id: Some(id(3)),
                    name: "Dup".into(),
                    parent: None,
                    components: BTreeMap::new()
                }
            )
            .is_err()
        );
        assert!(
            run(
                &scene(),
                SceneCommand::CreateObject {
                    id: None,
                    name: " ".into(),
                    parent: None,
                    components: BTreeMap::new()
                }
            )
            .is_err()
        );
    }

    #[test]
    fn delete_takes_the_children_along() {
        let (after, outcome) =
            run(&scene(), SceneCommand::DeleteObjects { ids: vec![id(1)] }).unwrap();
        assert_eq!(names(&after), ["Crate", "Ground"]);
        assert_eq!(outcome.deleted, [id(1), id(2)]);
    }

    #[test]
    fn duplicate_copies_the_subtree_with_new_ids_next_to_it() {
        let (after, outcome) = run(
            &scene(),
            SceneCommand::DuplicateObjects {
                ids: vec![id(1), id(2)],
            },
        )
        .unwrap();
        assert_eq!(
            names(&after),
            ["Rig", "Camera", "Rig 2", "Camera", "Crate", "Ground"]
        );
        assert_eq!(outcome.created.len(), 1, "the child came with its parent");
        let copy = after.object(outcome.created[0]).unwrap();
        assert_eq!(after.objects[3].parent, Some(copy.id));
        assert_ne!(after.objects[3].id, id(2));
        assert_eq!(copy.components, after.object(id(1)).unwrap().components);

        let (again, _) = run(
            &after,
            SceneCommand::DuplicateObjects { ids: vec![copy.id] },
        )
        .unwrap();
        assert!(names(&again).contains(&"Rig 3"));
    }

    #[test]
    fn unknown_components_survive_every_edit() {
        let mystery = scene().object(id(3)).unwrap().components["Mystery"].clone();
        let (after, outcome) = scene()
            .transact(&[
                SceneCommand::Rename {
                    id: id(3),
                    name: "Box".into(),
                },
                SceneCommand::SetProperty {
                    id: id(3),
                    component: "Transform".into(),
                    path: vec!["position".into(), "1".into()],
                    value: json!(9),
                },
                SceneCommand::DuplicateObjects { ids: vec![id(3)] },
            ])
            .unwrap();
        assert_eq!(after.object(id(3)).unwrap().components["Mystery"], mystery);
        assert_eq!(
            after.object(outcome.created[0]).unwrap().components["Mystery"],
            mystery
        );
        // An unknown component can be edited too.
        let (edited, _) = run(
            &after,
            SceneCommand::SetProperty {
                id: id(3),
                component: "Mystery".into(),
                path: vec!["tags".into(), "0".into()],
                value: json!("z"),
            },
        )
        .unwrap();
        assert_eq!(
            edited.object(id(3)).unwrap().components["Mystery"],
            json!({"level": 7, "tags": ["z"]})
        );
    }

    #[test]
    fn setting_one_axis_keeps_the_others_at_full_precision() {
        let (after, _) = run(
            &scene(),
            SceneCommand::SetProperty {
                id: id(3),
                component: "Transform".into(),
                path: vec!["position".into(), "2".into()],
                value: json!(-4.5),
            },
        )
        .unwrap();
        let transform = after
            .object(id(3))
            .unwrap()
            .component::<TransformData>()
            .unwrap();
        assert_eq!(transform.position, [0.123_456_79, 2.0, -4.5]);
        // The scale was not in the file: it is written with its default.
        assert_eq!(transform.scale, [1.0; 3]);
    }

    #[test]
    fn invalid_values_and_paths_are_refused() {
        let s = scene();
        let set = |path: &[&str], value: Value| SceneCommand::SetProperty {
            id: id(3),
            component: "Transform".into(),
            path: path.iter().map(|p| (*p).to_owned()).collect(),
            value,
        };
        assert!(run(&s, set(&["position", "7"], json!(1))).is_err());
        assert!(
            run(&s, set(&["position", "0"], json!("far"))).is_err(),
            "validation refuses text"
        );
        assert!(run(&s, set(&["nope", "x"], json!(1))).is_err());
        assert!(
            run(
                &s,
                SceneCommand::SetProperty {
                    id: id(4),
                    component: "Camera".into(),
                    path: vec![],
                    value: json!({})
                }
            )
            .is_err(),
            "no such component"
        );
        assert!(
            run(
                &s,
                SceneCommand::SetProperty {
                    id: id(2),
                    component: "Camera".into(),
                    path: vec!["near".into()],
                    value: json!(-1)
                }
            )
            .is_err()
        );
    }

    #[test]
    fn one_euler_angle_changes_alone() {
        let s = scene();
        let set = |axis: &str, value: f32| SceneCommand::SetProperty {
            id: id(1),
            component: "Transform".into(),
            path: vec![ROTATION_DEGREES.into(), axis.into()],
            value: json!(value),
        };
        let before = rotation_degrees(
            s.object(id(1))
                .unwrap()
                .component::<TransformData>()
                .unwrap()
                .rotation,
        );
        assert!((before[1] - 90.0).abs() < 1e-3, "{before:?}");
        let (after, _) = run(&s, set("0", 30.0)).unwrap();
        let transform = after
            .object(id(1))
            .unwrap()
            .component::<TransformData>()
            .unwrap();
        let degrees = rotation_degrees(transform.rotation);
        assert!(
            (degrees[0] - 30.0).abs() < 1e-3
                && (degrees[1] - 90.0).abs() < 1e-3
                && degrees[2].abs() < 1e-3,
            "{degrees:?}"
        );
        assert_eq!(transform.position, [10.0, 0.0, 0.0]);
        assert!(run(&s, set("3", 1.0)).is_err());
        assert!(
            run(
                &s,
                SceneCommand::SetProperty {
                    id: id(1),
                    component: "Transform".into(),
                    path: vec![ROTATION_DEGREES.into()],
                    value: json!([0, 45, 0])
                }
            )
            .is_ok()
        );
    }

    #[test]
    fn reparent_keeps_the_place_in_the_world() {
        let s = scene();
        let world_before = s.world_matrix(id(2)).transform_point3(Vec3::ZERO);
        // The rig is at x = 10, turned 90 degrees around Y, scaled by 2.
        assert!(
            close(world_before, Vec3::new(12.0, 0.0, 0.0)),
            "{world_before}"
        );

        let (rooted, _) = run(
            &s,
            SceneCommand::Reparent {
                id: id(2),
                parent: None,
                before: None,
            },
        )
        .unwrap();
        assert_eq!(rooted.object(id(2)).unwrap().parent, None);
        assert!(close(
            rooted.world_matrix(id(2)).transform_point3(Vec3::ZERO),
            world_before
        ));
        assert_eq!(names(&rooted), ["Rig", "Crate", "Ground", "Camera"]);

        let (under_crate, _) = run(
            &s,
            SceneCommand::Reparent {
                id: id(4),
                parent: Some(id(1)),
                before: Some(id(2)),
            },
        )
        .unwrap();
        assert_eq!(names(&under_crate), ["Rig", "Ground", "Camera", "Crate"]);
        assert!(close(
            under_crate.world_matrix(id(4)).transform_point3(Vec3::ZERO),
            Vec3::ZERO
        ));
    }

    #[test]
    fn reparent_refuses_cycles_and_wrong_siblings() {
        let s = scene();
        let error = run(
            &s,
            SceneCommand::Reparent {
                id: id(1),
                parent: Some(id(2)),
                before: None,
            },
        )
        .unwrap_err();
        assert!(error.contains("inside itself"), "{error}");
        assert!(
            run(
                &s,
                SceneCommand::Reparent {
                    id: id(1),
                    parent: Some(id(1)),
                    before: None
                }
            )
            .is_err()
        );
        assert!(
            run(
                &s,
                SceneCommand::Reparent {
                    id: id(3),
                    parent: None,
                    before: Some(id(2))
                }
            )
            .is_err()
        );
        assert!(
            run(
                &s,
                SceneCommand::Reparent {
                    id: id(3),
                    parent: None,
                    before: Some(id(3))
                }
            )
            .is_err()
        );
    }

    #[test]
    fn reorder_among_siblings() {
        let (after, _) = run(
            &scene(),
            SceneCommand::Reparent {
                id: id(4),
                parent: None,
                before: Some(id(1)),
            },
        )
        .unwrap();
        assert_eq!(names(&after), ["Ground", "Rig", "Camera", "Crate"]);
    }

    #[test]
    fn add_component_brings_what_it_needs_and_remove_protects_it() {
        let s = scene();
        let (after, _) = run(
            &s,
            SceneCommand::AddComponent {
                id: id(4),
                component: "RigidBody".into(),
                value: None,
            },
        )
        .unwrap();
        let ground = after.object(id(4)).unwrap();
        assert!(ground.has::<RigidBodyData>() && ground.has::<ColliderData>());
        assert!(
            run(
                &after,
                SceneCommand::AddComponent {
                    id: id(4),
                    component: "RigidBody".into(),
                    value: None
                }
            )
            .is_err()
        );
        let error = run(
            &after,
            SceneCommand::RemoveComponent {
                id: id(4),
                component: "Collider".into(),
            },
        )
        .unwrap_err();
        assert!(error.contains("RigidBody needs Collider"), "{error}");
        let (bare, _) = after
            .transact(&[
                SceneCommand::RemoveComponent {
                    id: id(4),
                    component: "RigidBody".into(),
                },
                SceneCommand::RemoveComponent {
                    id: id(4),
                    component: "Collider".into(),
                },
            ])
            .unwrap();
        assert!(!bare.object(id(4)).unwrap().has::<ColliderData>());
        assert!(
            run(
                &s,
                SceneCommand::RemoveComponent {
                    id: id(3),
                    component: "Transform".into()
                }
            )
            .is_err()
        );
        assert!(
            run(
                &s,
                SceneCommand::AddComponent {
                    id: id(4),
                    component: "Nonsense".into(),
                    value: None
                }
            )
            .is_err()
        );
        assert!(
            run(
                &s,
                SceneCommand::AddComponent {
                    id: id(4),
                    component: "Nonsense".into(),
                    value: Some(json!({"a": 1}))
                }
            )
            .is_ok()
        );
    }

    #[test]
    fn the_original_is_never_touched_and_an_empty_transaction_is_refused() {
        let s = scene();
        let copy = s.clone();
        let _ = s
            .transact(&[SceneCommand::DeleteObjects { ids: vec![id(1)] }])
            .unwrap();
        let _ = s.transact(&[SceneCommand::Rename {
            id: id(9),
            name: "x".into(),
        }]);
        assert_eq!(s, copy);
        assert!(s.transact(&[]).is_err());
    }

    #[test]
    fn next_name_counts_up_and_skips_taken_names() {
        let taken = HashSet::from(["Crate", "Crate 2", "Wall 9"]);
        assert_eq!(next_name("Crate", &taken), "Crate 3");
        assert_eq!(next_name("Wall 9", &taken), "Wall 10");
        assert_eq!(next_name("Level 2 boss", &taken), "Level 2 boss 2");
    }

    #[test]
    fn a_behavior_is_switched_off_without_losing_its_settings() {
        let s = scene();
        let (with_timer, _) = s
            .transact(&[
                SceneCommand::AddComponent {
                    id: id(3),
                    component: "Timer".into(),
                    value: None,
                },
                SceneCommand::SetProperty {
                    id: id(3),
                    component: "Timer".into(),
                    path: vec!["duration".into()],
                    value: json!(5),
                },
                SceneCommand::SetProperty {
                    id: id(3),
                    component: "Timer".into(),
                    path: vec!["mode".into()],
                    value: json!("elapsed"),
                },
                SceneCommand::SetProperty {
                    id: id(3),
                    component: "Timer".into(),
                    path: vec!["enabled".into()],
                    value: json!(false),
                },
            ])
            .unwrap();
        let object = with_timer.object(id(3)).unwrap();
        assert_eq!(
            object.components["Timer"],
            json!({"duration": 5.0, "mode": "elapsed", "autoStart": true, "clock": "game", "enabled": false})
        );
        assert!(object.component::<crate::components::TimerData>().is_some());
        assert!(
            object
                .enabled_component::<crate::components::TimerData>()
                .is_none()
        );

        // Wrong values are refused.
        let set = |path: &str, value: Value| SceneCommand::SetProperty {
            id: id(3),
            component: "Timer".into(),
            path: vec![path.into()],
            value,
        };
        assert!(run(&with_timer, set("enabled", json!("no"))).is_err());
        assert!(run(&with_timer, set("mode", json!("sideways"))).is_err());
        assert!(run(&with_timer, set("duration", json!(0))).is_err());
    }

    #[test]
    fn duplicating_a_group_keeps_its_inner_references_and_leaves_outer_ones() {
        let s = scene();
        // The camera (2) looks at its parent rig (1) and at the crate (3), outside the group.
        let (linked, _) = s
            .transact(&[
                SceneCommand::AddComponent {
                    id: id(2),
                    component: "FirstPersonCamera".into(),
                    value: None,
                },
                SceneCommand::SetProperty {
                    id: id(2),
                    component: "FirstPersonCamera".into(),
                    path: vec!["target".into()],
                    value: json!(id(1)),
                },
                SceneCommand::AddComponent {
                    id: id(2),
                    component: "Note".into(),
                    value: Some(json!({"watches": [id(3)]})),
                },
            ])
            .unwrap();
        let (copied, outcome) =
            run(&linked, SceneCommand::DuplicateObjects { ids: vec![id(1)] }).unwrap();
        let new_rig = outcome.created[0];
        let new_camera = copied
            .objects
            .iter()
            .find(|o| o.parent == Some(new_rig))
            .unwrap();
        assert_eq!(
            new_camera.components["FirstPersonCamera"]["target"],
            json!(new_rig)
        );
        assert_eq!(new_camera.components["Note"]["watches"], json!([id(3)]));
        // The original is untouched.
        assert_eq!(
            copied.object(id(2)).unwrap().components["FirstPersonCamera"]["target"],
            json!(id(1))
        );
    }

    #[test]
    fn conflicting_components_are_refused_both_ways() {
        let s = scene();
        let (with_motor, _) = run(
            &s,
            SceneCommand::AddComponent {
                id: id(4),
                component: "CharacterMotor".into(),
                value: None,
            },
        )
        .unwrap();
        assert!(
            with_motor.object(id(4)).unwrap().has::<ColliderData>(),
            "the collider comes along"
        );
        let error = run(
            &with_motor,
            SceneCommand::AddComponent {
                id: id(4),
                component: "RigidBody".into(),
                value: None,
            },
        )
        .unwrap_err();
        assert!(error.contains("cannot be on the same object"), "{error}");

        let (with_body, _) = run(
            &s,
            SceneCommand::AddComponent {
                id: id(4),
                component: "RigidBody".into(),
                value: None,
            },
        )
        .unwrap();
        let error = run(
            &with_body,
            SceneCommand::AddComponent {
                id: id(4),
                component: "CharacterMotor".into(),
                value: None,
            },
        )
        .unwrap_err();
        assert!(error.contains("remove Rigid Body first"), "{error}");
    }

    #[test]
    fn broken_references_are_named_for_the_user() {
        let s = scene();
        let add = |target: Value| {
            s.transact(&[
                SceneCommand::AddComponent {
                    id: id(2),
                    component: "FirstPersonCamera".into(),
                    value: None,
                },
                SceneCommand::SetProperty {
                    id: id(2),
                    component: "FirstPersonCamera".into(),
                    path: vec!["target".into()],
                    value: target,
                },
            ])
            .unwrap()
            .0
        };
        assert_eq!(catalog::broken_references(&s), Vec::<String>::new());
        let empty = catalog::broken_references(&add(Value::Null));
        assert!(
            empty[0].contains("First Person Camera of “Camera” has no Target"),
            "{empty:?}"
        );
        let (gone, _) = run(
            &add(json!(id(3))),
            SceneCommand::DeleteObjects { ids: vec![id(3)] },
        )
        .unwrap();
        gone.validate()
            .expect("a dangling reference does not make the scene invalid");
        let dangling = catalog::broken_references(&gone);
        assert!(dangling[0].contains("was deleted"), "{dangling:?}");
        assert_eq!(
            catalog::broken_references(&add(json!(id(1)))),
            Vec::<String>::new()
        );
        // A switched-off behavior is not checked.
        let (off, _) = run(
            &add(Value::Null),
            SceneCommand::SetProperty {
                id: id(2),
                component: "FirstPersonCamera".into(),
                path: vec!["enabled".into()],
                value: json!(false),
            },
        )
        .unwrap();
        assert_eq!(catalog::broken_references(&off), Vec::<String>::new());
    }

    #[test]
    fn a_preset_is_one_step_and_a_manual_change_makes_it_custom() {
        const FPC: &str = "FirstPersonController";
        let set = |path: &[&str], value: Value| SceneCommand::SetProperty {
            id: id(4),
            component: FPC.into(),
            path: path.iter().map(|key| (*key).to_owned()).collect(),
            value,
        };
        let mut editor = crate::SceneEditor::new(scene());
        editor
            .transact(
                "Add",
                &[
                    SceneCommand::AddComponent {
                        id: id(4),
                        component: FPC.into(),
                        value: None,
                    },
                    set(&["camera"], json!(id(2))),
                    set(&["sensitivity"], json!(1.5)),
                    set(&["enabled"], json!(false)),
                ],
            )
            .unwrap();
        let data = |editor: &crate::SceneEditor| {
            editor.scene().object(id(4)).unwrap().components[FPC].clone()
        };
        // What belongs to the scene and to the player is not a preset value.
        assert_eq!(data(&editor)["preset"], "modern");
        assert_eq!(data(&editor)["movement"]["walkSpeed"], 5.0);

        let modern = data(&editor);

        // Writing the same value again, or a value presets do not own, changes nothing.
        editor
            .transact("Same", &[set(&["movement", "walkSpeed"], json!(5))])
            .unwrap();
        editor
            .transact("Mouse", &[set(&["sensitivity"], json!(1.5))])
            .unwrap();
        assert_eq!(data(&editor)["preset"], "modern");

        // Changing a value by hand: Custom, and nothing else moves.
        editor
            .transact("Speed", &[set(&["movement", "walkSpeed"], json!(9))])
            .unwrap();
        let custom = data(&editor);
        assert_eq!(custom["preset"], "custom");
        assert_eq!(custom["basedOn"], "modern");
        assert_eq!(custom["movement"]["walkSpeed"], 9.0);
        assert_eq!(custom["jump"], modern["jump"]);
        assert_eq!(custom["view"], modern["view"]);

        editor
            .transact("Mouse", &[set(&["sensitivity"], json!(2))])
            .unwrap();
        editor
            .transact("Tune", &[set(&["jump", "gravity"], json!(30))])
            .unwrap();

        // Choosing a preset: one command, every value of the preset, one undo.
        // Reset to Preset is choosing the base again.
        let depth = editor.undo_depth();
        let before = data(&editor);
        editor
            .transact("Reset", &[set(&["preset"], before["basedOn"].clone())])
            .unwrap();
        let chosen = data(&editor);
        assert_eq!(editor.undo_depth(), depth + 1);
        assert_eq!(chosen["preset"], "modern");
        assert_eq!(chosen["basedOn"], "modern");
        assert_eq!(chosen["movement"], modern["movement"]);
        assert_eq!(chosen["jump"]["gravity"], 20.0);
        assert_eq!(chosen["camera"], json!(id(2)), "the camera is kept");
        assert_eq!(chosen["sensitivity"], 2.0);
        assert_eq!(chosen["enabled"], false);

        // One undo brings the hand-made values back.
        editor.undo();
        assert_eq!(data(&editor), before);

        // Custom keeps the values.
        editor
            .transact("Custom", &[set(&["preset"], json!("custom"))])
            .unwrap();
        assert_eq!(data(&editor)["movement"], before["movement"]);

        // A preset announced as coming soon cannot be chosen, and the refusal
        // leaves the data and the history as they were.
        let depth = editor.undo_depth();
        let kept = data(&editor);
        for soon in ["tactical", "arena", "realistic", "retro"] {
            let refused = editor
                .transact("Preset", &[set(&["preset"], json!(soon))])
                .unwrap_err();
            assert!(refused.contains("coming soon"), "{soon}: {refused}");
        }
        assert_eq!(data(&editor), kept);
        assert_eq!(editor.undo_depth(), depth);

        // A preset that does not exist, and a value out of range, are refused.
        assert!(
            editor
                .transact("Bad", &[set(&["preset"], json!("speedrun"))])
                .is_err()
        );
        assert!(
            editor
                .transact("Bad", &[set(&["collision", "crouchHeight"], json!(5))])
                .is_err()
        );
    }

    /// A scene saved with a preset that is now announced as coming soon still
    /// opens and stays editable; only choosing that preset again is refused.
    #[test]
    fn a_stored_coming_soon_preset_stays_valid() {
        const FPC: &str = "FirstPersonController";
        let set = |path: &[&str], value: Value| SceneCommand::SetProperty {
            id: id(4),
            component: FPC.into(),
            path: path.iter().map(|key| (*key).to_owned()).collect(),
            value,
        };
        let mut editor = crate::SceneEditor::new(scene());
        editor
            .transact(
                "Add",
                &[SceneCommand::AddComponent {
                    id: id(4),
                    component: FPC.into(),
                    value: Some(json!({"preset": "retro", "basedOn": "retro"})),
                }],
            )
            .unwrap();
        let data = |editor: &crate::SceneEditor| {
            editor.scene().object(id(4)).unwrap().components[FPC].clone()
        };
        assert_eq!(data(&editor)["preset"], "retro");
        editor
            .transact("Mouse", &[set(&["sensitivity"], json!(2))])
            .unwrap();
        assert_eq!(data(&editor)["preset"], "retro");
        editor
            .transact("Speed", &[set(&["movement", "walkSpeed"], json!(6))])
            .unwrap();
        assert_eq!(data(&editor)["preset"], "custom");
        assert_eq!(data(&editor)["basedOn"], "retro");
        // Reset to Preset would choose Retro again: refused, Modern is offered.
        assert!(
            editor
                .transact("Reset", &[set(&["preset"], json!("retro"))])
                .is_err()
        );
        editor
            .transact("Modern", &[set(&["preset"], json!("modern"))])
            .unwrap();
        assert_eq!(data(&editor)["movement"]["walkSpeed"], 5.0);
    }

    #[test]
    fn the_controller_brings_its_own_capsule_and_motor() {
        let s = scene();
        let add = |scene: &SceneFile, component: &str| {
            run(
                scene,
                SceneCommand::AddComponent {
                    id: id(4),
                    component: component.into(),
                    value: None,
                },
            )
        };
        let (with_controller, _) = add(&s, "FirstPersonController").unwrap();
        let object = with_controller.object(id(4)).unwrap();
        assert!(!object.has::<ColliderData>(), "no second capsule");
        for other in ["Collider", "CharacterMotor", "PlayerInput", "RigidBody"] {
            let error = add(&with_controller, other).unwrap_err();
            assert!(error.contains("cannot be on the same object"), "{error}");
        }
        // The camera it needs is asked for before the game starts.
        let problems = catalog::broken_references(&with_controller);
        assert_eq!(problems.len(), 1);
        assert!(
            problems[0].contains("First Person Controller"),
            "{problems:?}"
        );
    }
}
