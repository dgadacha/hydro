//! Asset files: what happens with a broken one, how a project keeps track
//! of its assets, and what an exported game takes with it (ADR 0007).

use std::path::{Path, PathBuf};

use engine_core::assets::{
    AssetRef, AssetRegistry, asset_slots, follow_rename, upgrade_references,
};
use engine_core::{PrefabFile, SceneObject, export, io};

use crate::model::{Ctx, Stop, TestDef};

pub fn tests() -> Vec<TestDef> {
    vec![
        TestDef {
            id: "HECT-AST-002",
            suite: "assets",
            title: "The model reader reports a broken or truncated model file as an error, without crashing",
            timeout_s: 30,
            control: false,
            run: broken_models_are_reported,
        },
        TestDef {
            id: "HECT-AST-010",
            suite: "assets",
            title: "A renamed asset keeps the objects and prefabs that use it",
            timeout_s: 30,
            control: false,
            run: renamed_asset_keeps_its_users,
        },
        TestDef {
            id: "HECT-AST-011",
            suite: "assets",
            title: "A missing asset blocks the export and is named with what uses it",
            timeout_s: 30,
            control: false,
            run: missing_asset_blocks_export,
        },
        TestDef {
            id: "HECT-AST-012",
            suite: "assets",
            title: "The exported game holds the files its scene and prefabs use, and nothing else",
            timeout_s: 30,
            control: false,
            run: closure_holds_what_is_used,
        },
    ]
}

fn broken_models_are_reported(ctx: &mut Ctx) -> Result<(), Stop> {
    let folder = ctx.fixture("broken-models")?;
    for file in ["garbage.glb", "truncated.glb"] {
        let path = folder.join(file);
        let bytes = std::fs::read(&path)
            .map_err(|error| Stop::Error(format!("{}: {error}", path.display())))?;
        let result = engine_core::model::animation_names(&bytes);
        let reported = matches!(&result, Err(message) if !message.is_empty());
        ctx.check(
            &format!("{file} is reported as an error"),
            reported,
            "Err(message)",
            format!("{result:?}"),
        );
    }
    Ok(())
}

fn error(what: impl std::fmt::Display) -> Stop {
    Stop::Error(what.to_string())
}

/// A scratch copy of the `asset-library` fixture: these tests move and
/// delete files, and the fixture must stay as it is.
fn scratch_project(ctx: &Ctx) -> Result<PathBuf, Stop> {
    let source = ctx.fixture("asset-library")?;
    let target = ctx.evidence_dir.join(format!("{}-project", ctx.id));
    let _ = std::fs::remove_dir_all(&target);
    copy_folder(&source, &target).map_err(|e| error(format!("cannot copy the fixture: {e}")))?;
    Ok(target)
}

fn copy_folder(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_folder(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn main_scene(root: &Path) -> PathBuf {
    root.join("scenes/Main.scene.json")
}

fn prefab_file(root: &Path) -> PathBuf {
    root.join("assets/prefabs/Coin.prefab.json")
}

fn read_prefab(root: &Path) -> Result<PrefabFile, Stop> {
    let text = std::fs::read_to_string(prefab_file(root)).map_err(error)?;
    PrefabFile::from_json(&text).map_err(error)
}

/// Where each asset reference of `objects` leads, as `Object: path` or
/// `Object: why not`.
fn resolved(registry: &AssetRegistry, objects: &[SceneObject]) -> Vec<String> {
    asset_slots(objects)
        .into_iter()
        .map(|slot| {
            let place = match slot.reference {
                Ok(reference) => match registry.resolve(&reference) {
                    Ok(path) => path,
                    Err(why) => why.to_string(),
                },
                Err(why) => why,
            };
            format!("{}: {place}", slot.object_name)
        })
        .collect()
}

/// The save step of the editor: every reference to an existing asset is
/// written by identity.
fn save_with_identities(root: &Path) -> Result<(), Stop> {
    let mut registry = AssetRegistry::scan(root);
    let mut scene = io::load_scene(&main_scene(root))
        .map_err(|errors| error(engine_core::scene::describe(&errors)))?;
    let unreached = upgrade_references(&mut scene.objects, &mut registry).map_err(error)?;
    if !unreached.is_empty() {
        return Err(error(format!("not reached at save: {unreached:?}")));
    }
    scene.schema_version = engine_core::scene::SCENE_SCHEMA_VERSION;
    io::save_scene(&main_scene(root), &scene)
        .map_err(|errors| error(engine_core::scene::describe(&errors)))
}

fn renamed_asset_keeps_its_users(ctx: &mut Ctx) -> Result<(), Stop> {
    let root = scratch_project(ctx)?;
    save_with_identities(&root)?;
    let saved =
        io::load_scene(&main_scene(&root)).map_err(|e| error(engine_core::scene::describe(&e)))?;
    let by_identity = asset_slots(&saved.objects)
        .iter()
        .all(|slot| matches!(&slot.reference, Ok(AssetRef::Id { .. })));
    ctx.check(
        "the saved scene names its assets by identity",
        by_identity,
        "every reference by ID",
        format!(
            "{:?}",
            resolved(&AssetRegistry::scan(&root), &saved.objects)
        ),
    );

    // Rename both models. The scene names gem.glb by identity; the prefab
    // still names coin.glb by path, and is rewritten as the editor does.
    let mut registry = AssetRegistry::scan(&root);
    for (from, to) in [
        ("models/gem.glb", "treasure/ruby.glb"),
        ("models/coin.glb", "models/token.glb"),
    ] {
        registry
            .rename(from, to)
            .map_err(|e| error(format!("rename {from}: {e}")))?;
    }
    let coin_id = registry
        .id_of("models/token.glb")
        .ok_or_else(|| error("token.glb has no identity"))?;
    let mut prefab = read_prefab(&root)?;
    let rewritten = follow_rename(
        &mut prefab.objects,
        "models/coin.glb",
        "models/token.glb",
        coin_id,
    );
    io::write_atomic(&prefab_file(&root), prefab.to_json().as_bytes()).map_err(error)?;
    ctx.check(
        "the prefab that named the old path is rewritten",
        rewritten,
        true,
        rewritten,
    );

    // A new file at the old path is someone else: the identity is not
    // taken over by a name.
    std::fs::write(root.join("assets/models/gem.glb"), "another model").map_err(error)?;

    let registry = AssetRegistry::scan(&root);
    let scene = resolved(&registry, &saved.objects);
    ctx.check(
        "the scene reaches the renamed model, not the new file at its old path",
        scene == ["Gem: treasure/ruby.glb", "Gate: prefabs/Coin.prefab.json"],
        "[Gem: treasure/ruby.glb, Gate: prefabs/Coin.prefab.json]",
        format!("{scene:?}"),
    );
    let in_prefab = resolved(&registry, &read_prefab(&root)?.objects);
    ctx.check(
        "the prefab reaches the renamed model",
        in_prefab == ["Coin: models/token.glb"],
        "[Coin: models/token.glb]",
        format!("{in_prefab:?}"),
    );
    let sidecars = [
        "assets/treasure/ruby.glb.meta.json",
        "assets/models/token.glb.meta.json",
    ]
    .iter()
    .all(|file| root.join(file).is_file())
        && !root.join("assets/models/coin.glb.meta.json").exists();
    ctx.check(
        "each identity moved with its file",
        sidecars,
        "sidecars next to the new names",
        sidecars,
    );
    let problems = export::closure(&root).problems;
    ctx.check(
        "the game can still be exported",
        problems.is_empty(),
        "no problem",
        format!("{problems:?}"),
    );
    Ok(())
}

fn missing_asset_blocks_export(ctx: &mut Ctx) -> Result<(), Stop> {
    let root = scratch_project(ctx)?;
    let before = export::closure(&root).problems;
    ctx.check(
        "the fixture exports before anything is removed",
        before.is_empty(),
        "no problem",
        format!("{before:?}"),
    );

    std::fs::remove_file(root.join("assets/models/gem.glb")).map_err(error)?;
    let problems = export::closure(&root).problems;
    let named = problems.len() == 1
        && problems[0].contains("“Gem”")
        && problems[0].contains("models/gem.glb");
    ctx.check(
        "a missing model in the scene is named with its object",
        named,
        "one problem naming Gem and models/gem.glb",
        format!("{problems:?}"),
    );

    // The same, one level down: a model missing inside a prefab names the
    // prefab too.
    std::fs::write(root.join("assets/models/gem.glb"), "back").map_err(error)?;
    std::fs::remove_file(root.join("assets/models/coin.glb")).map_err(error)?;
    let problems = export::closure(&root).problems;
    let named = problems.len() == 1
        && problems[0].contains("Coin.prefab.json")
        && problems[0].contains("“Coin”")
        && problems[0].contains("models/coin.glb");
    ctx.check(
        "a missing model in a prefab names the prefab and its object",
        named,
        "one problem naming the prefab, Coin and models/coin.glb",
        format!("{problems:?}"),
    );

    // By identity: the file and its sidecar are gone, a hint is no fallback.
    std::fs::write(root.join("assets/models/coin.glb"), "back").map_err(error)?;
    save_with_identities(&root)?;
    std::fs::remove_file(root.join("assets/models/gem.glb")).map_err(error)?;
    std::fs::remove_file(root.join("assets/models/gem.glb.meta.json")).map_err(error)?;
    std::fs::write(
        root.join("assets/models/gem.glb"),
        "a stranger with the same name",
    )
    .map_err(error)?;
    let problems = export::closure(&root).problems;
    let named =
        problems.len() == 1 && problems[0].contains("“Gem”") && problems[0].contains("gem.glb");
    ctx.check(
        "a lost identity is not replaced by a file of the same name",
        named,
        "one problem naming Gem",
        format!("{problems:?}"),
    );
    Ok(())
}

fn closure_holds_what_is_used(ctx: &mut Ctx) -> Result<(), Stop> {
    let root = scratch_project(ctx)?;
    let expected = [
        "LICENSES/README.txt",
        "assets/models/coin.glb",
        "assets/models/gem.glb",
        "assets/prefabs/Coin.prefab.json",
        "project.json",
        "scenes/Main.scene.json",
    ];
    let closure = export::closure(&root);
    ctx.check(
        "nothing blocks the export",
        closure.problems.is_empty(),
        "no problem",
        format!("{:?}", closure.problems),
    );
    ctx.check(
        "the closure by path",
        closure.files == expected,
        format!("{expected:?}"),
        format!("{:?}", closure.files),
    );

    // After a save the identities ship with their files.
    save_with_identities(&root)?;
    let closure = export::closure(&root);
    let mut with_ids: Vec<&str> = expected.to_vec();
    with_ids.extend([
        "assets/models/gem.glb.meta.json",
        "assets/prefabs/Coin.prefab.json.meta.json",
    ]);
    with_ids.sort_unstable();
    ctx.check(
        "the closure by identity adds the identities it uses",
        closure.files == with_ids,
        format!("{with_ids:?}"),
        format!("{:?}", closure.files),
    );
    Ok(())
}
