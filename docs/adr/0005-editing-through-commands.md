# ADR 0005 — Editing through commands on a scene document

Date: 2026-11-30. Status: accepted.

## Context

M2 makes the scene editable from Studio. The Studio document asks that Rust be the source of truth, and that every mutation go through a validated command, a transactional history and an atomic save.

## Decision

- **The scene document is the truth, not the ECS world.** The editor session owns a `SceneEditor` (`engine-core`): the scene as it will be written to disk, its history and its "modified" state. The entities are only a display of it.
- **Every change is a command** (`engine-core/src/commands.rs`). A group of commands is applied to a copy, the copy is validated in full, then it replaces the document. A failure leaves nothing half done, and the existing validation refuses cycles and invalid values with no extra code.
- **A command carries only what changes.** Changing the X position sends `["position", "0"]` and a number. The inspector shows rounded values and angles computed from a quaternion: sending back a whole Transform would damage the untouched values. Rotation is changed angle by angle through the `rotationDegrees` property, which the engine applies to the quaternion at full precision.
- **Numbers keep their written form.** `serde_json::to_value` widens an `f32` to `f64`: `0.1` would become `0.10000000149011612` in the file. `components::to_value` goes through text.
- **Undo keeps copies of the scene**, not inverse commands: 200 steps at most, bounded memory budget. Simple and without special cases; to revisit if scenes become large.
- **After every change, the world is rebuilt from the document** (`respawn_scene`), and Studio reads the whole scene again. Measured: 0.6 ms at 9 objects, 60 ms at 1000. Deltas will wait for a measurement that requires them.
- **The editing viewport no longer simulates.** The editor session does not add `SimulationPlugin`: a dynamic body stays where the document puts it. Without this, the world drifted from the document from the first second, and picking and gizmos targeted objects somewhere other than in the file. Physics will come back in Play mode, on a separate world. This decision replaces the "physics runs in the editing viewport" point of ADR 0004.
- **A gizmo drag touches only the entities**; the document receives a single command on release. Escape puts the entities back in place.
- **Home-made picking**, by ray against the bounding box of each mesh. `bevy_picking` is not in the graph; adding it would have changed Bevy's features for a need that forty lines cover. Limit: the box, not the triangles.
- **The component catalog comes from the engine** (`engine-core/src/catalog.rs`, `d2o_catalog_json`): name, category, description, default values, dependencies, and the way to edit each property. The inspector and Add Component are built from it. A new engine component appears in Studio without Swift code.
- **ABI version 3.** `d2o_scene_execute` (a group of commands, one step), `d2o_scene_undo`, `d2o_scene_redo`, `d2o_scene_save`, selection, tools, `d2o_editor_state`. The latter is read after every frame: a few counters that tell Studio what to read again. The result of a command carries the revision and Studio reads again right away, without waiting for a timer.
- **Shortcuts.** ⌘Z in a text field undoes the text, not the scene. Q, W, E, R, F and Delete are handled by the viewport when it has the keyboard, never as menu shortcuts.

## Consequences

- The old egui editor (`crates/engine-editor`) and `bevy_egui` are removed.
- Play mode will have to create its own world from a snapshot of the document: the editing world no longer has a simulation to pause.
- `engine-core` depends on `glam`, at the same version as Bevy, to keep an object's place in the world when it changes parent.
