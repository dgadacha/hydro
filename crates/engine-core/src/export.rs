//! What an exported game needs from its project: the closure (ADR 0007).
//!
//! The editor's exporter copies these files and nothing else, and refuses
//! to export while a problem is listed. There is one resolver, here.

use std::collections::{BTreeSet, VecDeque};
use std::path::Path;

use serde::Serialize;

#[cfg(test)]
use crate::assets::AssetRef;
use crate::assets::{ASSETS_FOLDER, AssetRegistry, META_SUFFIX, asset_slots};
use crate::catalog;
use crate::prefab::{PREFAB_SUFFIX, PrefabFile};
use crate::project::{PROJECT_FILE, ProjectFile};
use crate::scene::SceneObject;

/// Folder of a project that holds the licenses of what it ships. It is
/// always exported whole.
pub const LICENSES_FOLDER: &str = "LICENSES";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Closure {
    /// Files to ship, relative to the project folder, sorted.
    pub files: Vec<String>,
    /// What blocks the export, in words for the user. Empty: the game can
    /// be exported.
    pub problems: Vec<String>,
}

/// The files the game of `project_root` needs, from its main scene down
/// through the prefabs it uses, and what cannot be reached.
pub fn closure(project_root: &Path) -> Closure {
    let mut files = BTreeSet::new();
    let mut problems = Vec::new();
    let project = match ProjectFile::load(project_root) {
        Ok(project) => project,
        Err(error) => {
            return Closure {
                files: Vec::new(),
                problems: vec![error],
            };
        }
    };
    files.insert(PROJECT_FILE.to_owned());
    let scene = match crate::io::load_scene(&project.main_scene_path(project_root)) {
        Ok(scene) => scene,
        Err(errors) => {
            problems.push(format!(
                "the main scene {} cannot be read: {}",
                project.main_scene,
                crate::scene::describe(&errors)
            ));
            return Closure {
                files: files.into_iter().collect(),
                problems,
            };
        }
    };
    files.insert(project.main_scene.clone());
    collect_licenses(project_root, &mut files);

    let registry = AssetRegistry::scan(project_root);
    let mut seen_prefabs = BTreeSet::new();
    // Objects to look through, with where they come from for messages.
    let mut pending: VecDeque<(Option<String>, Vec<SceneObject>)> =
        VecDeque::from([(None, scene.objects)]);
    while let Some((source, objects)) = pending.pop_front() {
        for slot in asset_slots(&objects) {
            let title = catalog::component(&slot.component)
                .map_or(slot.component.as_str(), |info| info.title);
            let within = source
                .as_ref()
                .map_or(String::new(), |prefab| format!("In {prefab}, "));
            let asker = format!(
                "{within}{title} of “{}”: its {}",
                slot.object_name, slot.label
            );
            let reference = match slot.reference {
                Ok(reference) => reference,
                Err(error) => {
                    problems.push(format!("{asker} cannot be read: {error}."));
                    continue;
                }
            };
            if reference.is_empty() {
                if slot.required {
                    problems.push(format!("{asker} is not chosen."));
                }
                continue;
            }
            let path = match registry.resolve(&reference) {
                Ok(path) => path,
                Err(why) => {
                    problems.push(format!("{asker} {why}."));
                    continue;
                }
            };
            add_asset(project_root, &path, &mut files);
            if path.ends_with(PREFAB_SUFFIX) && seen_prefabs.insert(path.clone()) {
                let file = project_root.join(ASSETS_FOLDER).join(&path);
                match std::fs::read_to_string(&file)
                    .map_err(|error| error.to_string())
                    .and_then(|text| PrefabFile::from_json(&text))
                {
                    Ok(prefab) => {
                        pending.push_back((Some(format!("{ASSETS_FOLDER}/{path}")), prefab.objects))
                    }
                    Err(error) => problems.push(format!("{asker} {path} cannot be read: {error}.")),
                }
            }
        }
    }
    Closure {
        files: files.into_iter().collect(),
        problems,
    }
}

fn add_asset(project_root: &Path, path: &str, files: &mut BTreeSet<String>) {
    files.insert(format!("{ASSETS_FOLDER}/{path}"));
    let sidecar = format!("{ASSETS_FOLDER}/{path}{META_SUFFIX}");
    if project_root.join(&sidecar).is_file() {
        files.insert(sidecar);
    }
}

fn collect_licenses(project_root: &Path, files: &mut BTreeSet<String>) {
    let mut pending = vec![project_root.join(LICENSES_FOLDER)];
    while let Some(folder) = pending.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else if let Ok(relative) = path.strip_prefix(project_root) {
                let parts: Vec<_> = relative
                    .components()
                    .map(|part| part.as_os_str().to_string_lossy())
                    .collect();
                files.insert(parts.join("/"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::{MeshRendererData, MeshSource, SpawnerData};
    use crate::scene::SceneFile;

    fn path_reference(path: &str) -> AssetRef {
        AssetRef::Path(path.to_owned())
    }

    fn write(root: &Path, path: &str, text: &str) {
        let file = root.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }

    fn model(name: &str, path: &str) -> SceneObject {
        let mut object = SceneObject::new(name);
        object.set_component(&MeshRendererData {
            mesh: MeshSource::Model(path_reference(path)),
            color: [1.0; 4],
        });
        object
    }

    fn spawner(name: &str, path: &str) -> SceneObject {
        let mut object = SceneObject::new(name);
        object.set_component(&SpawnerData {
            prefab: path_reference(path),
            radius: 1.0,
        });
        object
    }

    /// A project whose main scene holds `objects`, with a used model, an
    /// unused one, a prefab that uses a third model, and a license.
    fn project(name: &str, objects: Vec<SceneObject>) -> std::path::PathBuf {
        let root =
            std::env::temp_dir().join(format!("hydro-closure-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        write(
            &root,
            "project.json",
            r#"{"schemaVersion": 1, "name": "Game", "mainScene": "scenes/Main.scene.json"}"#,
        );
        let mut scene = SceneFile::new("Main");
        scene.objects = objects;
        write(&root, "scenes/Main.scene.json", &scene.to_json());
        write(
            &root,
            "scenes/Unused.scene.json",
            &SceneFile::new("Unused").to_json(),
        );
        write(&root, "assets/models/gem.glb", "glb");
        write(&root, "assets/models/unused.glb", "glb");
        write(&root, "assets/models/coin.glb", "glb");
        let mut prefab_scene = SceneFile::new("Prefab");
        let coin_object = model("Coin", "models/coin.glb");
        let id = coin_object.id;
        prefab_scene.objects.push(coin_object);
        let (prefab, _) = PrefabFile::from_scene(&prefab_scene, id).unwrap();
        write(&root, "assets/prefabs/Coin.prefab.json", &prefab.to_json());
        write(&root, "LICENSES/MIT.txt", "MIT");
        write(&root, "notes/todo.txt", "private");
        root
    }

    #[test]
    fn the_closure_holds_what_the_game_uses_and_nothing_else() {
        let root = project(
            "used",
            vec![
                model("Gem", "models/gem.glb"),
                spawner("Gate", "prefabs/Coin.prefab.json"),
            ],
        );
        let closure = closure(&root);
        assert_eq!(closure.problems, Vec::<String>::new());
        assert_eq!(
            closure.files,
            [
                "LICENSES/MIT.txt",
                "assets/models/coin.glb",
                "assets/models/gem.glb",
                "assets/prefabs/Coin.prefab.json",
                "project.json",
                "scenes/Main.scene.json",
            ]
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_missing_asset_blocks_the_export_with_its_name() {
        let root = project(
            "missing",
            vec![model("Rock", "models/rock.glb"), spawner("Gate", "")],
        );
        std::fs::remove_file(root.join("assets/models/coin.glb")).unwrap();
        let mut with_prefab = closure(&root).problems;
        assert_eq!(
            with_prefab,
            [
                "Mesh Renderer of “Rock”: its Model models/rock.glb is missing.",
                "Spawner of “Gate”: its Prefab is not chosen."
            ]
        );
        // A model missing inside a prefab names the prefab too.
        let mut scene = SceneFile::new("Main");
        scene.objects = vec![spawner("Gate", "prefabs/Coin.prefab.json")];
        write(&root, "scenes/Main.scene.json", &scene.to_json());
        with_prefab = closure(&root).problems;
        assert_eq!(
            with_prefab,
            [
                "In assets/prefabs/Coin.prefab.json, Mesh Renderer of “Coin”: its Model models/coin.glb is missing."
            ]
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn identities_ship_with_their_files() {
        let root = project("ids", vec![model("Gem", "models/gem.glb")]);
        let mut registry = AssetRegistry::scan(&root);
        let mut scene = crate::io::load_scene(&root.join("scenes/Main.scene.json")).unwrap();
        crate::assets::upgrade_references(&mut scene.objects, &mut registry).unwrap();
        write(&root, "scenes/Main.scene.json", &scene.to_json());
        // Renamed after the save: the identity still reaches it.
        registry
            .rename("models/gem.glb", "models/ruby.glb")
            .unwrap();
        let closure = closure(&root);
        assert_eq!(closure.problems, Vec::<String>::new());
        assert!(closure.files.contains(&"assets/models/ruby.glb".to_owned()));
        assert!(
            closure
                .files
                .contains(&"assets/models/ruby.glb.meta.json".to_owned())
        );
        assert!(!closure.files.iter().any(|f| f.contains("gem.glb")));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_rename_rewrites_the_files_that_name_it_even_without_a_save() {
        let root = project(
            "rename",
            vec![
                model("Gem", "models/coin.glb"),
                spawner("Gate", "prefabs/Coin.prefab.json"),
            ],
        );
        // Files saved before identities existed: version 1, paths only.
        for file in ["scenes/Main.scene.json", "assets/prefabs/Coin.prefab.json"] {
            let text = std::fs::read_to_string(root.join(file)).unwrap();
            write(
                &root,
                file,
                &text.replacen("\"schemaVersion\": 2", "\"schemaVersion\": 1", 1),
            );
        }
        let mut registry = AssetRegistry::scan(&root);
        registry
            .rename("models/coin.glb", "props/token.glb")
            .unwrap();
        let id = registry.id_of("props/token.glb").unwrap();
        let rewritten = crate::assets::follow_rename_in_files(
            &root,
            &registry,
            "models/coin.glb",
            "props/token.glb",
            id,
        )
        .unwrap();
        assert_eq!(
            rewritten,
            ["assets/prefabs/Coin.prefab.json", "scenes/Main.scene.json"]
        );
        // Both are in the current schema, with the identity, and the game
        // can be exported without the open scene ever being saved.
        let scene = crate::io::load_scene(&root.join("scenes/Main.scene.json")).unwrap();
        assert_eq!(scene.schema_version, crate::scene::SCENE_SCHEMA_VERSION);
        let text = std::fs::read_to_string(root.join("assets/prefabs/Coin.prefab.json")).unwrap();
        let prefab = PrefabFile::from_json(&text).unwrap();
        assert_eq!(prefab.schema_version, crate::prefab::PREFAB_SCHEMA_VERSION);
        let expected = serde_json::json!({"asset": id.to_string(), "path": "props/token.glb"});
        assert_eq!(
            prefab.objects[0].components["MeshRenderer"]["mesh"]["model"],
            expected
        );
        assert_eq!(
            scene.objects[0].components["MeshRenderer"]["mesh"]["model"],
            expected
        );
        // The scene that names nothing renamed is not touched.
        assert!(
            std::fs::read_to_string(root.join("scenes/Unused.scene.json"))
                .unwrap()
                .contains("\"schemaVersion\": 2")
        );
        assert_eq!(closure(&root).problems, Vec::<String>::new());
        std::fs::remove_dir_all(root).unwrap();
    }
}
