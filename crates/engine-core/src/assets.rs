//! Asset references (ADR 0007).
//!
//! A reference names an asset of the project's `assets` folder in one of two
//! forms. Version 1 files hold its path, `"models/gem.glb"`. Version 2 files
//! hold its identifier and, as a hint for people and messages, the path it
//! had when the file was saved: `{"asset": "<uuid>", "path": "models/gem.glb"}`.
//! With an identifier the path is never used to find the asset.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};
use uuid::Uuid;

use crate::catalog::{self, FieldKind};
use crate::scene::SceneObject;

/// The folder of a project that holds its assets.
pub const ASSETS_FOLDER: &str = "assets";
/// End of the name of the file that gives an asset its identity:
/// `models/gem.glb` is described by `models/gem.glb.meta.json`. Never a bare
/// `.meta`, which Bevy reads as its own settings.
pub const META_SUFFIX: &str = ".meta.json";
/// Newest sidecar format this build reads and writes.
pub const META_SCHEMA_VERSION: u32 = 1;

/// Where an asset is, as a file stores it. An empty path means none.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AssetRef {
    /// The path under `assets/`, as written by version 1 files.
    Path(String),
    /// The asset's identifier, with the path it had when last saved.
    Id { id: Uuid, hint: String },
}

impl Default for AssetRef {
    fn default() -> Self {
        Self::Path(String::new())
    }
}

impl AssetRef {
    /// Reads either form. An empty text is a reference to nothing.
    pub fn from_json(value: &Value) -> Result<Self, String> {
        match value {
            Value::String(path) => Ok(Self::Path(path.clone())),
            Value::Object(fields) => {
                let id = fields
                    .get("asset")
                    .and_then(Value::as_str)
                    .and_then(|text| Uuid::parse_str(text).ok())
                    .ok_or_else(|| "an asset reference needs an \"asset\" identifier".to_owned())?;
                let hint = match fields.get("path") {
                    None | Some(Value::Null) => String::new(),
                    Some(Value::String(path)) => path.clone(),
                    Some(_) => return Err("the \"path\" of an asset reference is a text".into()),
                };
                if let Some(extra) = fields.keys().find(|key| *key != "asset" && *key != "path") {
                    return Err(format!("an asset reference has no field \"{extra}\""));
                }
                Ok(Self::Id { id, hint })
            }
            other => Err(format!(
                "an asset reference is a path or {{\"asset\": …}}, not {}",
                crate::values::describe(other)
            )),
        }
    }

    pub fn to_json(&self) -> Value {
        match self {
            Self::Path(path) => Value::String(path.clone()),
            Self::Id { id, hint } => {
                let mut fields = Map::new();
                fields.insert("asset".into(), Value::String(id.to_string()));
                fields.insert("path".into(), Value::String(hint.clone()));
                Value::Object(fields)
            }
        }
    }

    /// True for a reference to nothing.
    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Path(path) if path.is_empty())
    }

    /// The path to show a person: the stored path, or the hint.
    pub fn shown_path(&self) -> &str {
        match self {
            Self::Path(path) => path,
            Self::Id { hint, .. } => hint,
        }
    }

    pub fn id(&self) -> Option<Uuid> {
        match self {
            Self::Path(_) => None,
            Self::Id { id, .. } => Some(*id),
        }
    }
}

impl fmt::Display for AssetRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path(path) => f.write_str(path),
            Self::Id { id, hint } if hint.is_empty() => write!(f, "asset {id}"),
            Self::Id { hint, .. } => f.write_str(hint),
        }
    }
}

impl Serialize for AssetRef {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.to_json().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for AssetRef {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        Self::from_json(&value).map_err(serde::de::Error::custom)
    }
}

/// What an asset is, from its file name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AssetKind {
    Model,
    Prefab,
    Texture,
    Audio,
    #[serde(other)]
    Other,
}

impl AssetKind {
    pub fn of_path(path: &str) -> Self {
        let lower = path.to_lowercase();
        if lower.ends_with(crate::prefab::PREFAB_SUFFIX) {
            return Self::Prefab;
        }
        match lower.rsplit_once('.').map(|(_, ext)| ext) {
            Some("glb" | "gltf") => Self::Model,
            Some("png" | "jpg" | "jpeg" | "ktx2" | "hdr" | "exr") => Self::Texture,
            Some("wav" | "ogg" | "mp3" | "flac") => Self::Audio,
            _ => Self::Other,
        }
    }
}

/// The content of a sidecar, `<file>.meta.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetMeta {
    pub schema_version: u32,
    pub id: Uuid,
    pub kind: AssetKind,
    /// Fields this build does not know, kept.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl AssetMeta {
    pub fn to_json(&self) -> String {
        let mut text = serde_json::to_string_pretty(self).expect("a sidecar serializes");
        text.push('\n');
        text
    }
}

/// Something wrong with the identities of the assets, in words for the
/// user. Nothing is repaired on its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetProblem {
    /// Two files carry the same identifier, usually a copy made in the
    /// Finder with its sidecar. The identifier then reaches neither.
    Duplicate { id: Uuid, paths: Vec<String> },
    /// A sidecar whose file is not there.
    Orphan { sidecar: String },
    /// A sidecar that cannot be read.
    Unreadable { sidecar: String, message: String },
}

impl fmt::Display for AssetProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Duplicate { paths, .. } => write!(
                f,
                "{} share one identity: a copy kept its original's {META_SUFFIX} file. Give the copy a new identity.",
                paths.join(" and ")
            ),
            Self::Orphan { sidecar } => write!(
                f,
                "{sidecar} describes a file that is not there: was it renamed or moved outside Hydro?"
            ),
            Self::Unreadable { sidecar, message } => {
                write!(f, "{sidecar} cannot be read: {message}")
            }
        }
    }
}

/// Why a reference reaches no file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unresolved {
    /// No asset chosen.
    Empty,
    /// A path, or an identifier's file, that is not there.
    Missing { shown: String },
    /// An identifier no asset of the project carries.
    UnknownId { id: Uuid, shown: String },
    /// An identifier two files carry.
    Ambiguous { id: Uuid, paths: Vec<String> },
}

impl fmt::Display for Unresolved {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("no asset chosen"),
            Self::Missing { shown } => write!(f, "{shown} is missing"),
            Self::UnknownId { id, shown } if shown.is_empty() => {
                write!(f, "the asset {id} is missing")
            }
            Self::UnknownId { shown, .. } => write!(f, "{shown} is missing"),
            Self::Ambiguous { paths, .. } => {
                write!(f, "{} share one identity", paths.join(" and "))
            }
        }
    }
}

/// The identities of the assets of a project, read from their sidecars.
/// The runtime and the exported game only read it; the editor adds the
/// identities a save needs.
#[derive(Debug, Clone, Default)]
pub struct AssetRegistry {
    /// The project's `assets` folder.
    root: PathBuf,
    /// Identifier to the files that carry it, sorted. More than one is a problem.
    ids: BTreeMap<Uuid, Vec<String>>,
    /// File to its identifier.
    by_path: BTreeMap<String, Uuid>,
    problems: Vec<AssetProblem>,
}

impl AssetRegistry {
    /// Reads every sidecar under `<project>/assets`. A project without that
    /// folder has no assets.
    pub fn scan(project_root: &Path) -> Self {
        let root = project_root.join(ASSETS_FOLDER);
        let mut registry = Self {
            root: root.clone(),
            ..Self::default()
        };
        let mut sidecars = Vec::new();
        let mut pending = vec![root.clone()];
        while let Some(folder) = pending.pop() {
            for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
                let path = entry.path();
                let hidden = entry.file_name().to_string_lossy().starts_with('.');
                if hidden {
                    continue;
                }
                if path.is_dir() {
                    pending.push(path);
                } else if let Some(relative) = relative_path(&root, &path)
                    && relative.ends_with(META_SUFFIX)
                {
                    sidecars.push(relative);
                }
            }
        }
        sidecars.sort();
        for sidecar in sidecars {
            let file = sidecar.trim_end_matches(META_SUFFIX).to_owned();
            if !root.join(&file).is_file() {
                registry.problems.push(AssetProblem::Orphan { sidecar });
                continue;
            }
            match read_meta(&root.join(&sidecar)) {
                Ok(meta) => {
                    registry.ids.entry(meta.id).or_default().push(file.clone());
                    registry.by_path.insert(file, meta.id);
                }
                Err(message) => registry
                    .problems
                    .push(AssetProblem::Unreadable { sidecar, message }),
            }
        }
        for (id, paths) in &registry.ids {
            if paths.len() > 1 {
                registry.problems.push(AssetProblem::Duplicate {
                    id: *id,
                    paths: paths.clone(),
                });
            }
        }
        registry
    }

    pub fn problems(&self) -> &[AssetProblem] {
        &self.problems
    }

    pub fn id_of(&self, path: &str) -> Option<Uuid> {
        self.by_path.get(path).copied()
    }

    /// The file a reference reaches, as a path under `assets`. With an
    /// identifier only the identifier counts: the stored path is a hint.
    pub fn resolve(&self, reference: &AssetRef) -> Result<String, Unresolved> {
        match reference {
            AssetRef::Path(path) if path.is_empty() => Err(Unresolved::Empty),
            AssetRef::Path(path) => {
                if self.root.join(path).is_file() {
                    Ok(path.clone())
                } else {
                    Err(Unresolved::Missing {
                        shown: path.clone(),
                    })
                }
            }
            AssetRef::Id { id, hint } => match self.ids.get(id).map(Vec::as_slice) {
                None | Some([]) => Err(Unresolved::UnknownId {
                    id: *id,
                    shown: hint.clone(),
                }),
                Some([path]) if self.root.join(path).is_file() => Ok(path.clone()),
                Some([_]) => Err(Unresolved::Missing {
                    shown: hint.clone(),
                }),
                Some(paths) => Err(Unresolved::Ambiguous {
                    id: *id,
                    paths: paths.to_vec(),
                }),
            },
        }
    }

    /// The identifier of the file at `path` under `assets`, writing its
    /// sidecar when it has none. For the editor only.
    pub fn ensure_id(&mut self, path: &str) -> Result<Uuid, String> {
        if let Some(id) = self.id_of(path) {
            return Ok(id);
        }
        crate::paths::validate_relative(path)?;
        let file = self.root.join(path);
        if !file.is_file() {
            return Err(format!("{path} is missing"));
        }
        let meta = AssetMeta {
            schema_version: META_SCHEMA_VERSION,
            id: Uuid::new_v4(),
            kind: AssetKind::of_path(path),
            extra: BTreeMap::new(),
        };
        let sidecar = self.root.join(format!("{path}{META_SUFFIX}"));
        crate::io::write_atomic(&sidecar, meta.to_json().as_bytes())
            .map_err(|error| format!("cannot write {}: {error}", sidecar.display()))?;
        self.ids.entry(meta.id).or_default().push(path.to_owned());
        self.by_path.insert(path.to_owned(), meta.id);
        Ok(meta.id)
    }

    /// Every prefab file under `assets`, as paths there, sorted.
    pub fn prefab_paths(&self) -> Vec<String> {
        let mut found = Vec::new();
        let mut pending = vec![self.root.clone()];
        while let Some(folder) = pending.pop() {
            for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
                let path = entry.path();
                if entry.file_name().to_string_lossy().starts_with('.') {
                    continue;
                }
                if path.is_dir() {
                    pending.push(path);
                } else if let Some(relative) = relative_path(&self.root, &path)
                    && relative.ends_with(crate::prefab::PREFAB_SUFFIX)
                {
                    found.push(relative);
                }
            }
        }
        found.sort();
        found
    }

    /// The project's `assets` folder.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Moves an asset and its sidecar to `to` (both under `assets`). The
    /// identity goes with the file, so references by identifier still reach
    /// it. For the editor only.
    pub fn rename(&mut self, from: &str, to: &str) -> Result<(), String> {
        crate::paths::validate_relative(from)?;
        crate::paths::validate_relative(to)?;
        let (source, target) = (self.root.join(from), self.root.join(to));
        if !source.is_file() {
            return Err(format!("{from} is missing"));
        }
        if target.exists() || self.root.join(format!("{to}{META_SUFFIX}")).exists() {
            return Err(format!("{to} exists already"));
        }
        if AssetKind::of_path(from) != AssetKind::of_path(to) {
            return Err(format!("{to} is not the same kind of file as {from}"));
        }
        let id = self.ensure_id(from)?;
        if let Some(folder) = target.parent() {
            std::fs::create_dir_all(folder)
                .map_err(|error| format!("cannot create {}: {error}", folder.display()))?;
        }
        std::fs::rename(&source, &target)
            .map_err(|error| format!("cannot move {from}: {error}"))?;
        let (old_meta, new_meta) = (
            self.root.join(format!("{from}{META_SUFFIX}")),
            self.root.join(format!("{to}{META_SUFFIX}")),
        );
        if let Err(error) = std::fs::rename(&old_meta, &new_meta) {
            // Put the file back: a file without its sidecar loses its identity.
            let _ = std::fs::rename(&target, &source);
            return Err(format!("cannot move {from}{META_SUFFIX}: {error}"));
        }
        self.by_path.remove(from);
        self.by_path.insert(to.to_owned(), id);
        if let Some(paths) = self.ids.get_mut(&id) {
            for path in paths.iter_mut().filter(|path| *path == from) {
                *path = to.to_owned();
            }
            paths.sort();
        }
        Ok(())
    }
}

fn relative_path(root: &Path, path: &Path) -> Option<String> {
    let relative = path.strip_prefix(root).ok()?;
    let parts: Vec<_> = relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect();
    Some(parts.join("/"))
}

fn read_meta(path: &Path) -> Result<AssetMeta, String> {
    let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
    let value: Value = serde_json::from_str(&text).map_err(|error| error.to_string())?;
    if let Some(found) = value.get("schemaVersion").and_then(Value::as_u64)
        && found > u64::from(META_SCHEMA_VERSION)
    {
        return Err(format!(
            "written by a newer Hydro (format {found}, this one reads {META_SCHEMA_VERSION})"
        ));
    }
    serde_json::from_value(value).map_err(|error| error.to_string())
}

/// One place of an object that names an asset.
#[derive(Debug, Clone, PartialEq)]
pub struct AssetSlot {
    pub object: Uuid,
    pub object_name: String,
    pub component: String,
    /// Path of the value inside the component data.
    pub path: Vec<String>,
    /// What the user calls the property: `Model`, `Prefab`.
    pub label: &'static str,
    pub reference: Result<AssetRef, String>,
    /// The value is required for the game to start.
    pub required: bool,
}

/// Where the catalog says an asset is stored in the data of a component:
/// an `asset` field, or the `model` of a mesh.
fn slot_paths(component: &str) -> Vec<(Vec<String>, &'static str, bool)> {
    let Some(info) = catalog::component(component) else {
        return Vec::new();
    };
    let mut paths = Vec::new();
    for field in &info.fields {
        let mut path: Vec<String> = field.path.iter().map(|key| (*key).to_owned()).collect();
        match field.kind {
            FieldKind::Asset { required, .. } => paths.push((path, field.label, required)),
            FieldKind::Mesh { .. } => {
                path.push("model".into());
                paths.push((path, "Model", false));
            }
            _ => {}
        }
    }
    paths
}

/// Every asset the objects name, in file order. Empty values are listed:
/// a required one must be chosen.
pub fn asset_slots(objects: &[SceneObject]) -> Vec<AssetSlot> {
    let mut slots = Vec::new();
    for object in objects {
        for (component, data) in &object.components {
            for (path, label, required) in slot_paths(component) {
                let Some(value) = path.iter().try_fold(data, |value, key| value.get(key)) else {
                    continue;
                };
                slots.push(AssetSlot {
                    object: object.id,
                    object_name: object.name.clone(),
                    component: component.clone(),
                    path,
                    label,
                    reference: AssetRef::from_json(value),
                    required,
                });
            }
        }
    }
    slots
}

/// After the asset `from` became `to` with the identity `id`: every
/// reference to it, by path or by identity, now names it by identity with
/// its new path. Returns whether anything changed.
pub fn follow_rename(objects: &mut [SceneObject], from: &str, to: &str, id: Uuid) -> bool {
    let mut changed = false;
    for object in objects.iter_mut() {
        for (component, data) in object.components.iter_mut() {
            for (path, _, _) in slot_paths(component) {
                let Some(value) = path
                    .iter()
                    .try_fold(&mut *data, |value, key| value.get_mut(key))
                else {
                    continue;
                };
                let follows = match AssetRef::from_json(value) {
                    Ok(AssetRef::Path(path)) => path == from,
                    Ok(AssetRef::Id { id: other, hint }) => other == id && hint != to,
                    Err(_) => false,
                };
                if follows {
                    *value = AssetRef::Id {
                        id,
                        hint: to.to_owned(),
                    }
                    .to_json();
                    changed = true;
                }
            }
        }
    }
    changed
}

/// After `from` was renamed to `to` (its identity `id`), rewrites every
/// scene and prefab file of the project that names it, so the files on disk
/// stay right even if the open scene is never saved. A rewritten file is in
/// the current schema. Returns the files rewritten, relative to the project.
pub fn follow_rename_in_files(
    project_root: &Path,
    registry: &AssetRegistry,
    from: &str,
    to: &str,
    id: Uuid,
) -> Result<Vec<String>, String> {
    use crate::prefab::{PREFAB_SCHEMA_VERSION, PrefabFile};
    let mut rewritten = Vec::new();
    for path in registry.prefab_paths() {
        let file = registry.root().join(&path);
        let Ok(mut prefab) = std::fs::read_to_string(&file)
            .map_err(|error| error.to_string())
            .and_then(|text| PrefabFile::from_json(&text))
        else {
            continue;
        };
        if follow_rename(&mut prefab.objects, from, to, id) {
            prefab.schema_version = PREFAB_SCHEMA_VERSION;
            crate::io::write_atomic(&file, prefab.to_json().as_bytes())
                .map_err(|error| format!("cannot write {}: {error}", file.display()))?;
            rewritten.push(format!("{ASSETS_FOLDER}/{path}"));
        }
    }
    for file in scene_files(project_root) {
        // A scene this build cannot read is left as it is.
        let Ok(mut scene) = crate::io::load_scene(&file) else {
            continue;
        };
        if follow_rename(&mut scene.objects, from, to, id) {
            scene.schema_version = crate::scene::SCENE_SCHEMA_VERSION;
            crate::io::save_scene(&file, &scene).map_err(|errors| {
                format!(
                    "cannot write {}: {}",
                    file.display(),
                    crate::scene::describe(&errors)
                )
            })?;
            rewritten.extend(relative_path(project_root, &file));
        }
    }
    rewritten.sort();
    Ok(rewritten)
}

/// Every `.scene.json` file of a project, outside `assets` and hidden
/// folders.
fn scene_files(project_root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![project_root.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = entry.path();
            if name.starts_with('.') || (folder == project_root && name == ASSETS_FOLDER) {
                continue;
            }
            if path.is_dir() {
                pending.push(path);
            } else if name.ends_with(".scene.json") {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// The save step of ADR 0007: every reference to an existing file is
/// written by identifier, giving the file one when it has none, with its
/// current path as the hint. Returns what could not be reached, in words.
pub fn upgrade_references(
    objects: &mut [SceneObject],
    registry: &mut AssetRegistry,
) -> Result<Vec<String>, String> {
    let mut unreached = Vec::new();
    for object in objects.iter_mut() {
        let name = object.name.clone();
        for (component, data) in object.components.iter_mut() {
            for (path, label, _) in slot_paths(component) {
                let Some(value) = path
                    .iter()
                    .try_fold(&mut *data, |value, key| value.get_mut(key))
                else {
                    continue;
                };
                let Ok(reference) = AssetRef::from_json(value) else {
                    continue;
                };
                if reference.is_empty() {
                    continue;
                }
                match registry.resolve(&reference) {
                    Ok(found) => {
                        let id = registry.ensure_id(&found)?;
                        *value = AssetRef::Id { id, hint: found }.to_json();
                    }
                    Err(why) => unreached.push(format!("{label} of “{name}”: {why}")),
                }
            }
        }
    }
    Ok(unreached)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_and_writes_both_forms_unchanged() {
        let id = Uuid::parse_str("0b6e1f0e-8a52-4c0f-9a43-5d1d7f3f2c11").unwrap();
        for (text, expected) in [
            (
                json!("models/gem.glb"),
                AssetRef::Path("models/gem.glb".into()),
            ),
            (json!(""), AssetRef::Path(String::new())),
            (
                json!({"asset": id.to_string(), "path": "models/gem.glb"}),
                AssetRef::Id {
                    id,
                    hint: "models/gem.glb".into(),
                },
            ),
        ] {
            let read = AssetRef::from_json(&text).unwrap();
            assert_eq!(read, expected);
            assert_eq!(read.to_json(), text, "written back in the form it was read");
        }
        let without_hint = AssetRef::from_json(&json!({"asset": id.to_string()})).unwrap();
        assert_eq!(
            without_hint,
            AssetRef::Id {
                id,
                hint: String::new()
            }
        );
        assert!(AssetRef::default().is_empty());
    }

    #[test]
    fn refuses_what_is_not_a_reference() {
        for bad in [
            json!(3),
            json!(null),
            json!({"path": "models/gem.glb"}),
            json!({"asset": "not-a-uuid"}),
            json!({"asset": "0b6e1f0e-8a52-4c0f-9a43-5d1d7f3f2c11", "path": 4}),
            json!({"asset": "0b6e1f0e-8a52-4c0f-9a43-5d1d7f3f2c11", "size": 4}),
        ] {
            assert!(AssetRef::from_json(&bad).is_err(), "{bad}");
        }
    }

    /// A project folder in the temporary directory, with these files under
    /// `assets` (path, content).
    fn project(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let root = std::env::temp_dir().join(format!("hydro-assets-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (path, content) in files {
            let file = root.join(ASSETS_FOLDER).join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, content).unwrap();
        }
        root
    }

    fn sidecar(id: &str, kind: &str) -> String {
        format!(r#"{{"schemaVersion": 1, "id": "{id}", "kind": "{kind}"}}"#)
    }

    const GEM: &str = "0b6e1f0e-8a52-4c0f-9a43-5d1d7f3f2c11";

    #[test]
    fn an_identifier_reaches_its_file_and_follows_a_rename() {
        let root = project(
            "rename",
            &[
                ("models/gem.glb", "glb"),
                ("models/gem.glb.meta.json", &sidecar(GEM, "model")),
            ],
        );
        let mut registry = AssetRegistry::scan(&root);
        assert_eq!(registry.problems(), []);
        let id = Uuid::parse_str(GEM).unwrap();
        let reference = AssetRef::Id {
            id,
            hint: "models/gem.glb".into(),
        };
        assert_eq!(registry.resolve(&reference), Ok("models/gem.glb".into()));

        registry
            .rename("models/gem.glb", "props/shiny gem.glb")
            .unwrap();
        assert_eq!(
            registry.resolve(&reference),
            Ok("props/shiny gem.glb".into()),
            "the old hint does not matter"
        );
        assert!(
            root.join("assets/props/shiny gem.glb.meta.json").is_file(),
            "the sidecar moved with its file"
        );
        assert!(!root.join("assets/models/gem.glb.meta.json").exists());
        // Read again from disk: the same identity.
        let again = AssetRegistry::scan(&root);
        assert_eq!(again.resolve(&reference), Ok("props/shiny gem.glb".into()));
        // The old path no longer reaches anything.
        let path = AssetRef::Path("models/gem.glb".into());
        assert_eq!(
            again.resolve(&path),
            Err(Unresolved::Missing {
                shown: "models/gem.glb".into()
            })
        );
        // A rename never replaces a file or changes a kind.
        std::fs::write(root.join("assets/props/other.glb"), "x").unwrap();
        let mut registry = again;
        assert!(
            registry
                .rename("props/shiny gem.glb", "props/other.glb")
                .is_err()
        );
        assert!(
            registry
                .rename("props/shiny gem.glb", "props/gem.png")
                .is_err()
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_missing_identifier_is_never_replaced_by_a_file_of_the_same_name() {
        // The hint names a file that exists, but with another identity.
        let root = project("same-name", &[("models/gem.glb", "glb")]);
        let registry = AssetRegistry::scan(&root);
        let lost = AssetRef::Id {
            id: Uuid::parse_str(GEM).unwrap(),
            hint: "models/gem.glb".into(),
        };
        let why = registry.resolve(&lost).unwrap_err();
        assert!(matches!(why, Unresolved::UnknownId { .. }));
        assert_eq!(why.to_string(), "models/gem.glb is missing");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn problems_are_reported_and_never_repaired() {
        let root = project(
            "problems",
            &[
                ("models/gem.glb", "glb"),
                ("models/gem.glb.meta.json", &sidecar(GEM, "model")),
                ("models/gem copy.glb", "glb"),
                ("models/gem copy.glb.meta.json", &sidecar(GEM, "model")),
                (
                    "models/gone.glb.meta.json",
                    &sidecar("6a1f0c3e-9a41-4f1c-8b55-2d7f0e3a9b10", "model"),
                ),
                ("models/bad.glb", "glb"),
                ("models/bad.glb.meta.json", "{ not json"),
                ("models/future.glb", "glb"),
                (
                    "models/future.glb.meta.json",
                    r#"{"schemaVersion": 9, "id": "x"}"#,
                ),
                ("models/.hidden.glb.meta.json", "ignored"),
            ],
        );
        let before: Vec<_> = std::fs::read_dir(root.join("assets/models"))
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .collect();
        let registry = AssetRegistry::scan(&root);
        let words: Vec<String> = registry
            .problems()
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(words.len(), 4, "{words:?}");
        assert!(words.iter().any(|w| w.starts_with("models/gem copy.glb and models/gem.glb share one identity")), "{words:?}");
        assert!(words.iter().any(|w| {
            w.starts_with("models/gone.glb.meta.json describes a file that is not there")
        }));
        assert!(
            words
                .iter()
                .any(|w| w.starts_with("models/bad.glb.meta.json cannot be read"))
        );
        assert!(
            words
                .iter()
                .any(|w| w.contains("written by a newer Hydro (format 9"))
        );
        // The shared identity reaches neither file.
        let shared = AssetRef::Id {
            id: Uuid::parse_str(GEM).unwrap(),
            hint: "models/gem.glb".into(),
        };
        assert!(matches!(
            registry.resolve(&shared),
            Err(Unresolved::Ambiguous { .. })
        ));
        let after: Vec<_> = std::fs::read_dir(root.join("assets/models"))
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .collect();
        assert_eq!(before.len(), after.len(), "reading writes nothing");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn saving_writes_references_by_identifier_and_gives_files_one() {
        use crate::components::{MeshRendererData, MeshSource, SpawnerData};
        let root = project(
            "upgrade",
            &[
                ("models/gem.glb", "glb"),
                ("prefabs/Coin.prefab.json", "{}"),
            ],
        );
        let mut registry = AssetRegistry::scan(&root);
        let mut gem = SceneObject::new("Gem");
        gem.set_component(&MeshRendererData {
            mesh: MeshSource::Model(AssetRef::Path("models/gem.glb".into())),
            color: [1.0; 4],
        });
        let mut spawner = SceneObject::new("Gate");
        spawner.set_component(&SpawnerData {
            prefab: AssetRef::Path("prefabs/Coin.prefab.json".into()),
            radius: 1.0,
        });
        let mut lost = SceneObject::new("Lost");
        lost.set_component(&MeshRendererData {
            mesh: MeshSource::Model(AssetRef::Path("models/none.glb".into())),
            color: [1.0; 4],
        });
        let mut objects = vec![gem, spawner, lost];

        let unreached = upgrade_references(&mut objects, &mut registry).unwrap();
        assert_eq!(unreached, ["Model of “Lost”: models/none.glb is missing"]);
        let gem_id = registry
            .id_of("models/gem.glb")
            .expect("the model got an identity");
        let meta: AssetMeta = serde_json::from_str(
            &std::fs::read_to_string(root.join("assets/models/gem.glb.meta.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(
            (meta.id, meta.kind, meta.schema_version),
            (gem_id, AssetKind::Model, 1)
        );
        assert_eq!(
            objects[0].components["MeshRenderer"]["mesh"]["model"],
            serde_json::json!({"asset": gem_id.to_string(), "path": "models/gem.glb"})
        );
        let coin = registry.id_of("prefabs/Coin.prefab.json").unwrap();
        assert_eq!(
            objects[1].components["Spawner"]["prefab"]["asset"],
            coin.to_string()
        );
        assert_eq!(
            objects[2].components["MeshRenderer"]["mesh"]["model"], "models/none.glb",
            "kept as it was"
        );

        // After a rename, the next save refreshes the hint; the identity stays.
        registry
            .rename("models/gem.glb", "models/ruby.glb")
            .unwrap();
        upgrade_references(&mut objects, &mut registry).unwrap();
        assert_eq!(
            objects[0].components["MeshRenderer"]["mesh"]["model"],
            serde_json::json!({"asset": gem_id.to_string(), "path": "models/ruby.glb"})
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn kinds_come_from_file_names() {
        for (path, kind) in [
            ("models/a.GLB", AssetKind::Model),
            ("models/a.gltf", AssetKind::Model),
            ("prefabs/Coin.prefab.json", AssetKind::Prefab),
            ("ui/icon.png", AssetKind::Texture),
            ("sounds/step.ogg", AssetKind::Audio),
            ("notes.txt", AssetKind::Other),
        ] {
            assert_eq!(AssetKind::of_path(path), kind, "{path}");
        }
        let future: AssetMeta = serde_json::from_str(&sidecar(GEM, "video")).unwrap();
        assert_eq!(
            future.kind,
            AssetKind::Other,
            "an unknown kind does not make the sidecar unreadable"
        );
    }

    #[test]
    fn references_follow_a_rename_by_path_or_by_identity() {
        use crate::components::{MeshRendererData, MeshSource};
        let id = Uuid::parse_str(GEM).unwrap();
        let with = |reference: AssetRef| {
            let mut object = SceneObject::new("Gem");
            object.set_component(&MeshRendererData {
                mesh: MeshSource::Model(reference),
                color: [1.0; 4],
            });
            object
        };
        let mut objects = vec![
            with(AssetRef::Path("models/gem.glb".into())),
            with(AssetRef::Id {
                id,
                hint: "models/old name.glb".into(),
            }),
            with(AssetRef::Path("models/other.glb".into())),
        ];
        assert!(follow_rename(
            &mut objects,
            "models/gem.glb",
            "props/ruby.glb",
            id
        ));
        let expected = serde_json::json!({"asset": GEM, "path": "props/ruby.glb"});
        assert_eq!(
            objects[0].components["MeshRenderer"]["mesh"]["model"],
            expected
        );
        assert_eq!(
            objects[1].components["MeshRenderer"]["mesh"]["model"],
            expected
        );
        assert_eq!(
            objects[2].components["MeshRenderer"]["mesh"]["model"],
            "models/other.glb"
        );
        assert!(
            !follow_rename(&mut objects, "models/gem.glb", "props/ruby.glb", id),
            "nothing left to change"
        );
    }
}
