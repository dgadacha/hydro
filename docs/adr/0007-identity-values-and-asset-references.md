# ADR 0007 — Identity, value types and asset references

Date: 2026-12-04. Status: accepted.

## Context

Lot L2 of the HRGB roadmap: assets keep their references through a rename, one set of value types serves every catalog field, the exported game ships only what it uses, and file migrations are tested. The specifications ask for stable identifiers independent of names and paths (HYDRO_LOGIC §4, HYDRO_PREFAB_SYSTEM §2 and §9, HYDRO_PACKAGE_SYSTEM §6). They also say a missing asset is never replaced by another one with the same name (HYDRO_PACKAGE_SYSTEM §6).

What exists:

- Objects have UUIDs. Scenes and prefabs keep components they do not know. Saving is atomic, refuses to overwrite a file from a newer engine, and writes a canonical form that the shipped scenes are checked against.
- Assets are paths relative to `assets/`: `MeshRenderer.mesh` is `{"model": "models/gem.glb"}` and `Spawner.prefab` is `"prefabs/Coin.prefab.json"`. Renaming a file breaks every reference to it.
- Link parameters are checked as numbers only. Catalog fields describe how a value is edited, not what type it has.
- Studio reads scene values as `JSONValue`, where every number is a `Double`.
- The exporter copies the whole project folder.

## Decision

### Values are typed by their declaration

- A value on disk carries no type tag. Its type comes from what declares it: the catalog field, the action parameter, and later the Logic variable or the prefab parameter.
  - The files already work this way. A self-describing envelope (`{"type": "int", "value": 3}`) would rewrite every file and duplicate what the declaration says.
- One set of types, in `engine-core/src/values.rs`, with no Bevy dependency:

| Type | Written as | Accepted on read |
| --- | --- | --- |
| `bool` | `true` / `false` | the same |
| `int` | a JSON integer | an integer between −(2^53 − 1) and 2^53 − 1. `3.0`, `"3"` and larger integers are refused |
| `float` | a JSON number, in its shortest form | any finite number, integers included (`1` is `1.0`). NaN and infinity are refused |
| `text` | a JSON string | a string |
| `vector3` | `[x, y, z]` | three finite numbers |
| `color` | `[r, g, b]` or `[r, g, b, a]` | finite numbers from 0 to 1 |
| `choice` | a JSON string | one of the declared values |
| `object` | an object UUID or `null` | the same |
| `asset` | an asset reference (below) | the same |

- `int` stops at 2^53 − 1 because Studio carries numbers as `Double`; a larger integer would change on its way through the inspector. The limit holds in every JSON tool.
- A wrong type is refused with a message naming the value, the expected type and what was found. There is no silent coercion (HYDRO_PREFAB_SYSTEM §5).
- A value whose declaration is unknown (an action this build does not know, a component it does not know) is kept as it is, never dropped and never checked.
- Every catalog field kind maps to one of these types (`FieldKind::value_type`). Action parameters declare a type instead of the old `"number"` kind. Existing links such as `{"amount": 1}` are `float` parameters and load unchanged.

### Asset identity: a sidecar next to each file

- An asset's identity is a UUID stored next to the file in `<file>.meta.json`, for example `assets/models/gem.glb.meta.json`:

```json
{
  "schemaVersion": 1,
  "id": "0b6e1f0e-8a52-4c0f-9a43-5d1d7f3f2c11",
  "kind": "model"
}
```

- A sidecar, not a central index, because moving a folder in the Finder moves the sidecars with the files, and two people adding assets do not edit the same file.
- The suffix is `.meta.json`, never a bare `.meta`: Bevy reads `<file>.meta` as its own asset settings.
- Kinds: `model`, `prefab`, `texture`, `audio`, `other`. The kind comes from the file name, as in `AssetLibrary`.
- The registry (`AssetRegistry::scan`) reads every sidecar under `assets/`. It reports, and never repairs:
  - **a sidecar whose file is gone:** the ID resolves to nothing;
  - **two files with the same ID** (a copy made in the Finder with its sidecar): the ID is ambiguous and resolves to neither. Both paths are named. The user gives one of them a new ID (Studio has no command for it yet). Picking one by path order would be an arbitrary choice;
  - **a file without a sidecar:** it has no ID yet, and references by path still reach it.
- Only the editor's Rust side writes sidecars: when a save needs an ID for a file that has none (below), when a prefab is saved, and when an asset is renamed. An import only copies the file; its sidecar comes with the first save that uses it. The runtime and the exported game never write one.
- Studio shows the registry's problems at the top of the Assets panel. It reads the folder again each time the panel's list is refreshed.

### Asset references

- A reference is written `{"asset": "<uuid>", "path": "models/gem.glb"}`.
- `path` is a hint for people and messages, never a fallback:
  - with an `asset` ID, resolution is by ID only;
  - when the ID is missing or ambiguous, the reference is missing, and the hint gives the message its name ("the model models/gem.glb is missing") and Studio its relink action;
  - an asset with the same path but another ID is not used.
- A plain path string, the form of version 1 files, still resolves by path. Reading accepts both forms in every place that takes an asset.
- Covered: `MeshRenderer.mesh.model` and every catalog field of kind `asset` (today `Spawner.prefab`).
- Not covered: `project.json`'s `mainScene` (a scene is not an asset of `assets/`) and scene IDs. They stay paths and text until scenes become assets.

### Migration: version 2 of scenes and prefabs

- A version 1 reader cannot read the object form, so scenes and prefabs move to `schemaVersion` 2. A newer version is still refused on open and on save.
- Reading never changes the form. `from_json` then `to_json` gives back the bytes it read, path strings included. That keeps the shipped-scene check meaningful and keeps opening a project from rewriting it.
- The upgrade is a step of the editor's save, with the project's registry:
  1. each path reference to an existing file gets the file's ID, creating its sidecar if it has none;
  2. it is written in the object form, and every hint is refreshed to the current path;
  3. a path to a file that does not exist stays a path, and is reported.
- The document in memory takes the saved form. The undo history keeps its earlier copies (ADR 0005), whose path references stay valid.
- Save always writes version 2. The shipped scenes, templates and examples are regenerated in that form, with sidecars for their assets: `tools/gen_templates.py` for the templates, then `D2O_REWRITE_SCENES=1 cargo test -p engine-core shipped`, which a test then holds them to. Templates that need version 2 say so in `requires.sceneSchemaVersion`.
- Tests load a version 1 file, save it and read version 2 back, and check that a version 3 file is refused without being touched.

### Export ships the closure

- Rust computes the closure, and Studio's exporter consumes it. There is no second resolver in Swift.
- The closure is:
  - `project.json`;
  - the main scene;
  - each asset its objects reference, followed through prefabs (a prefab's models and spawners);
  - each of those files' sidecars.
- A missing, ambiguous or unresolved required reference blocks the export, with the object and the hint named.
- The exported game resolves IDs the way the editor does, by scanning the sidecars it ships. There is one resolver, and no index baked at export.

### Instance identity

- Objects of a prefab copy get IDs derived from the copy, not drawn at random: `UUIDv5(namespace = the copy's root ID, name = the prefab object's ID as lowercase hyphenated text)`. The root of the copy keeps a new random ID: it is the copy's identity.
- The same prefab placed twice gets different IDs. The same copy loaded twice gets the same ones. A reference inside the prefab is remapped through the same function.

## Consequences

- `engine-core` gains `values.rs` and `assets.rs`. `uuid` needs its `v5` feature.
- `MeshSource::Model` and `SpawnerData.prefab` hold an asset reference instead of a string. The runtime resolves them through the registry, built when a project folder is loaded.
- Studio reads both forms wherever it reads a model or a prefab (`ProjectVerifier`, `ComponentPresentation`, the inspector, the self-test). It writes paths, and Rust upgrades them on save.
- Asset rename and move go through Rust, which moves the file and its sidecar together. It then rewrites, in version 2, every scene and prefab file of the project that names the asset, and the open scene with its undo history. The files on disk stay right even if the open scene is never saved. A rename in the Finder that leaves the sidecar behind is reported as a missing asset with its hint.
- New HECT tests take free IDs: HECT-ID-001 to 003 and HECT-AST-010 to 012 (`docs/hrgb/primitives.json`). The frozen `core-3d` 1.0.0 profile does not change; the requirements go into the `fps-modern` draft.
