//! Reading and writing project files without ever leaving a half-written file.

use std::fs;
use std::io::Write;
use std::path::Path;

use crate::scene::{SCENE_SCHEMA_VERSION, SceneError, SceneFile};

/// Writes a file by replacing it in one step: the content goes to a temporary
/// file in the same folder, is flushed to disk, then renamed over the target.
/// A crash leaves either the old file or the new one, never a mix.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let folder = path.parent().filter(|p| !p.as_os_str().is_empty());
    let name = path
        .file_name()
        .ok_or_else(|| std::io::Error::other("path has no file name"))?
        .to_string_lossy();
    let temporary = folder
        .unwrap_or(Path::new("."))
        .join(format!(".{name}.{}.tmp", std::process::id()));

    let result = (|| {
        let mut file = fs::File::create(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, path) // replaces the target on macOS and Windows
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

pub fn load_scene(path: &Path) -> Result<SceneFile, Vec<SceneError>> {
    let text = fs::read_to_string(path).map_err(|error| {
        vec![SceneError::Io(format!(
            "cannot read {}: {error}",
            path.display()
        ))]
    })?;
    SceneFile::from_json(&text)
}

/// Validates then saves a scene. Refuses to overwrite a file written by a
/// newer engine: that would destroy data this build cannot understand.
pub fn save_scene(path: &Path, scene: &SceneFile) -> Result<(), Vec<SceneError>> {
    scene.validate()?;
    if let Ok(existing) = fs::read_to_string(path)
        && let Ok(value) = serde_json::from_str::<serde_json::Value>(&existing)
        && let Some(found) = value.get("schemaVersion").and_then(|v| v.as_u64())
        && found > u64::from(SCENE_SCHEMA_VERSION)
    {
        return Err(vec![SceneError::FutureSchema {
            found: u32::try_from(found).unwrap_or(u32::MAX),
            supported: SCENE_SCHEMA_VERSION,
        }]);
    }
    write_atomic(path, scene.to_json().as_bytes()).map_err(|error| {
        vec![SceneError::Io(format!(
            "cannot write {}: {error}",
            path.display()
        ))]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::SceneObject;

    fn scratch(name: &str) -> std::path::PathBuf {
        let folder = std::env::temp_dir().join(format!("d2o-core-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn saves_and_reloads_a_scene_without_leftovers() {
        let folder = scratch("save");
        let path = folder.join("Main.scene.json");
        let mut scene = SceneFile::new("Main");
        scene.objects.push(SceneObject::new("Thing"));

        save_scene(&path, &scene).unwrap();
        scene.objects.push(SceneObject::new("Other"));
        save_scene(&path, &scene).unwrap(); // replaces the existing file

        assert_eq!(load_scene(&path).unwrap(), scene);
        let files: Vec<_> = fs::read_dir(&folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(files, vec![std::ffi::OsString::from("Main.scene.json")]);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn never_overwrites_a_scene_from_a_newer_engine() {
        let folder = scratch("future");
        let path = folder.join("Main.scene.json");
        let future = r#"{"schemaVersion": 99, "payload": "precious"}"#;
        fs::write(&path, future).unwrap();

        let errors = save_scene(&path, &SceneFile::new("Main")).unwrap_err();
        assert!(matches!(
            errors[0],
            SceneError::FutureSchema { found: 99, .. }
        ));
        assert_eq!(fs::read_to_string(&path).unwrap(), future);
        fs::remove_dir_all(folder).unwrap();
    }

    /// A field this build does not know, in the file or in an object, is
    /// written back by Save: another tool or a later build may need it.
    #[test]
    fn unknown_fields_survive_a_save() {
        let folder = scratch("unknown");
        let path = folder.join("Main.scene.json");
        let text = r#"{"schemaVersion": 1, "id": "scene-1", "name": "Main", "notes": {"by": "level tool"},
            "objects": [{"id": "6a1f0c3e-9a41-4f1c-8b55-2d7f0e3a9b10", "name": "Cube",
                         "tags": ["blue", 3], "components": {"FutureThing": {"x": 0.1}}}]}"#;
        let scene = SceneFile::from_json(text).unwrap();
        save_scene(&path, &scene).unwrap();
        let saved: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved["notes"], serde_json::json!({"by": "level tool"}));
        assert_eq!(saved["objects"][0]["tags"], serde_json::json!(["blue", 3]));
        assert_eq!(
            saved["objects"][0]["components"]["FutureThing"],
            serde_json::json!({"x": 0.1})
        );
        assert_eq!(load_scene(&path).unwrap(), scene);
        // Saving again gives the same bytes: the form is canonical.
        let first = fs::read(&path).unwrap();
        save_scene(&path, &load_scene(&path).unwrap()).unwrap();
        assert_eq!(fs::read(&path).unwrap(), first);
        fs::remove_dir_all(folder).unwrap();
    }

    /// Version 1 to 2 (ADR 0007): a version 1 file is read as it is and
    /// written back unchanged by a plain round trip; the editor's save step
    /// writes version 2 with references by identifier; version 3 is refused
    /// and left untouched.
    #[test]
    fn a_version_1_scene_migrates_to_version_2_on_save() {
        use crate::assets::{AssetRegistry, upgrade_references};
        let root = scratch("migrate");
        fs::create_dir_all(root.join("assets/models")).unwrap();
        fs::write(root.join("assets/models/gem.glb"), "glb").unwrap();
        let v1 = r#"{"schemaVersion": 1, "id": "scene-1", "name": "Main", "objects": [
            {"id": "6a1f0c3e-9a41-4f1c-8b55-2d7f0e3a9b10", "name": "Gem", "components": {
              "MeshRenderer": {"mesh": {"model": "models/gem.glb"}, "color": [1, 1, 1, 1]}}}]}"#;
        let mut scene = SceneFile::from_json(v1).unwrap();
        assert_eq!(scene.schema_version, 1);
        let plain = scene.to_json();
        assert!(
            plain.contains("\"schemaVersion\": 1")
                && plain.contains("\"model\": \"models/gem.glb\""),
            "reading changes nothing"
        );

        let mut registry = AssetRegistry::scan(&root);
        upgrade_references(&mut scene.objects, &mut registry).unwrap();
        scene.schema_version = SCENE_SCHEMA_VERSION;
        let path = root.join("Main.scene.json");
        save_scene(&path, &scene).unwrap();
        let saved: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        let id = registry.id_of("models/gem.glb").unwrap();
        assert_eq!(saved["schemaVersion"], 2);
        assert_eq!(
            saved["objects"][0]["components"]["MeshRenderer"]["mesh"]["model"],
            serde_json::json!({"asset": id.to_string(), "path": "models/gem.glb"})
        );
        assert_eq!(load_scene(&path).unwrap(), scene);

        let v3 = r#"{"schemaVersion": 3, "objects": "unknown shape"}"#;
        fs::write(&path, v3).unwrap();
        assert!(load_scene(&path).is_err());
        assert!(save_scene(&path, &scene).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), v3);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn an_invalid_scene_is_not_written() {
        let folder = scratch("invalid");
        let path = folder.join("Main.scene.json");
        let mut scene = SceneFile::new("Main");
        let mut object = SceneObject::new("Loop");
        object.parent = Some(object.id);
        scene.objects.push(object);

        assert!(save_scene(&path, &scene).is_err());
        assert!(!path.exists());
        fs::remove_dir_all(folder).unwrap();
    }

    /// The scenes shipped with the engine are stored exactly as Save writes
    /// them: opening one and saving it must not reorder or reformat anything,
    /// and they are in the current schema, with their assets named by
    /// identity (ADR 0007). `D2O_REWRITE_SCENES=1 cargo test -p engine-core
    /// shipped` rewrites them, giving their assets an identity.
    #[test]
    fn shipped_scenes_are_stored_as_save_writes_them() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for path in [
            "examples/basic-scene/scenes/Main.scene.json",
            "templates/empty-3d/project/scenes/Main.scene.json",
            "templates/first-person/project/scenes/Main.scene.json",
            "templates/third-person/project/scenes/Main.scene.json",
            "templates/top-down/project/scenes/Main.scene.json",
            "benchmarks/cubes-1000/scenes/Main.scene.json",
        ] {
            let path = root.join(path);
            let project = path.parent().and_then(Path::parent).unwrap();
            let text = fs::read_to_string(&path).unwrap();
            let mut scene = SceneFile::from_json(&text).unwrap();
            if std::env::var_os("D2O_REWRITE_SCENES").is_some() {
                let mut registry = crate::assets::AssetRegistry::scan(project);
                let unreached =
                    crate::assets::upgrade_references(&mut scene.objects, &mut registry).unwrap();
                assert_eq!(unreached, Vec::<String>::new(), "{}", path.display());
                scene.schema_version = crate::scene::SCENE_SCHEMA_VERSION;
                fs::write(&path, scene.to_json()).unwrap();
                continue;
            }
            assert!(
                text == scene.to_json(),
                "{} is not in the form Save writes; see the comment of this test",
                path.display()
            );
            assert_eq!(
                scene.schema_version,
                crate::scene::SCENE_SCHEMA_VERSION,
                "{}",
                path.display()
            );
            // Every asset is reached by its identity: a sidecar left out of
            // the repository would break the shipped project.
            let registry = crate::assets::AssetRegistry::scan(project);
            assert_eq!(registry.problems(), [], "{}", path.display());
            for slot in crate::assets::asset_slots(&scene.objects) {
                let reference = slot.reference.unwrap();
                assert!(
                    reference.is_empty() || registry.resolve(&reference).is_ok(),
                    "{}: {} of “{}” does not reach {reference}",
                    path.display(),
                    slot.label,
                    slot.object_name
                );
                assert!(
                    reference.is_empty() || reference.id().is_some(),
                    "{}: {} of “{}” names {reference} by path",
                    path.display(),
                    slot.label,
                    slot.object_name
                );
            }
        }
    }
}
