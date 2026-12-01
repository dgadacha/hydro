# ADR 0002 — Initial crate split

Date: 2026-11-30. Status: accepted.

## Context

The specification describes eight crates and asks not to create empty crates just to satisfy the directory tree. It requires a runtime independent of the editor.

## Decision

Milestone M0 creates four crates, each with real code:

| Crate | Content | Depends on |
| --- | --- | --- |
| `engine-scripting` | QuickJS VM, time budget, memory limit. No dependency on Bevy. | rquickjs |
| `engine-runtime` | fixed 60 Hz loop, Rapier, script host, command line, spike scene | bevy, bevy_rapier3d, engine-scripting |
| `engine-editor` | editor binary (egui) | bevy, bevy_egui, engine-runtime |
| `player` | runtime binary without the editor | bevy, engine-runtime |

The other crates are created when their first code arrives:

- `engine-core` at the start of M1 (IDs, scene schemas, commands, events);
- `engine-assets` at M1/M2 (catalog, import, cache);
- `engine-export` at M1 (minimal runtime export);
- `engine-render` at M2 (toon material).

## Rules

- No crate depends on `engine-editor`.
- `player` must have neither `bevy_egui` nor `egui` in its graph. CI checks this with `cargo tree -p player`.
- Rapier is added only once, by `SimulationPlugin`.
- The `engine_runtime::spike` module is temporary. It contains the hard-coded scene of the M0 spike and goes away at M1, when scenes are read from the project.

## Update of 2026-11-30

- `engine-core` exists: scene schema, typed components, validation, atomic write, project file.
- The `spike` module is removed. The runtime loads the project's main scene.
- Two crates added for Studio (ADR 0004): `engine-editor-api` (editor session, no unsafe outside the view handle) and `engine-ffi` (C ABI).
- `bevy_winit` is no longer a shared feature: only `player` and `engine-editor` enable it.
- `engine-editor` (egui) is frozen and will be removed at the end of M2.
- `engine-platform`, mentioned by the Studio document, is not created: it would have no code today.
