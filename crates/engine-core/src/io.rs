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
    /// them: opening one and saving it must not reorder or reformat anything.
    /// `D2O_REWRITE_SCENES=1 cargo test -p engine-core shipped` rewrites them.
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
            let text = fs::read_to_string(&path).unwrap();
            let canonical = SceneFile::from_json(&text).unwrap().to_json();
            if std::env::var_os("D2O_REWRITE_SCENES").is_some() {
                fs::write(&path, &canonical).unwrap();
            } else {
                assert!(
                    text == canonical,
                    "{} is not in the form Save writes; see the comment of this test",
                    path.display()
                );
            }
        }
    }
}
