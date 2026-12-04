# Implementation plan — Hydro Engine and Hydro Studio

References, from highest to lowest priority: the strategy below, `docs/NATIVE_BEHAVIORS.md` (native behaviors), `docs/STUDIO_NATIVE_TEMPLATES.md` (templates and showcase games), `docs/STUDIO_MAC_FIRST_UI_UX.md` (editor, UI/UX, platforms), `docs/REQUIREMENTS.md` (engine; its game "Project Island" is out of scope). Decisions in `docs/adr/`, checks actually run in `docs/STATUS.md`.

Rules of conduct:

- macOS ARM64 first (ADR 0003). Windows is compiled and tested by CI, without blocking;
- a milestone ends on a real, reproducible result, with green tests;
- a box is checked only if the check appears in `docs/STATUS.md`;
- no fake screen, no empty API;
- a game is built in Hydro Studio. A Studio limitation is never worked around by editing the game's files by hand: it becomes a need, then a generic improvement, proposed and accepted before it is made;
- every feature is generic, modular, reusable and independent of the templates. No code specific to a demo game in the engine, no template name in its code;
- each template benefits from what the previous ones brought;
- quality, stability, ergonomics and performance come before the number of features.

## Since 2026-12-03: Studio-first reset and HRGB roadmap

The reset (`docs/STUDIO_FIRST_RESET.md`) removed the components of the old demo; LAST STAND is abandoned. The order of work is now the dependency-ordered roadmap in `docs/hrgb/ROADMAP.md`: HECT first, then shared identity and assets, Hydro Logic, the Logic editor, linked prefabs, then vertical slices (laboratory, combat, packages, narrative, fidelity, campaign, multiplayer). Doom 3 (2004) is the functional reference; Hydro's real state is in `docs/hrgb/HYDRO_CAPABILITY_MATRIX.md`. The sections below are kept as history where they disagree.

L1 is done on 2026-12-04: the HECT runner (`hect/`), the Core 3D profile 1.0.0 and a draft FPS Modern profile. Every capability whose runtime is proven has HECT tests. Core 3D has code for 14 of its 29 mandatory tests; the 15 others are listed with what they need.

L2 is done on 2026-12-04 (ADR 0007): one set of value types for fields and link parameters, asset identities in `.meta.json` sidecars, references that follow a rename, scene and prefab schema 2, an export that ships only what the game uses and refuses a missing asset, and prefab copies whose IDs are derived from the copy. HECT tests ID-001 to 003 and AST-010 to 012 in the FPS Modern draft. Next: L3.

L3 has started on 2026-12-04 with its first slice, the format of logic sheets (ADR 0008): a `Logic` component holds typed variables and rules (event, condition, actions), checked against one registry of operations; what this version does not know is kept and reported; links convert into rules and back. HECT tests LOG-002 to 004 in the FPS Modern draft.

The second slice of L3 (ADR 0009) runs the rules in Play (the exported game uses the same runtime, not yet tried with rules): a stable order, Wait in game time cancelled with its owner, custom events without payload, a per-frame limit that cuts loops, and run-time errors that stop only their rule. Studio does not show rules yet (L4). HECT tests LOG-010, 012 and 013.

The third slice of L3 (ADR 0010) adds the first adapters: On Start, Trigger Enter and Exit (once each per crossing), and operations marked unavailable, reported and skipped (Play Sound, no audio yet). HECT tests LOG-021 and 022.

The fourth slice of L3 (ADR 0011) adds tags: a `Tags` component, and rule actions on a tag that reach every object of the tag when they run, hidden objects and Spawner copies included. HECT test TAG-001.

The fifth slice of L3 (ADR 0012) adds game time: Pause Game, Resume Game and Set Time Scale on Game Flow, and real-time timers that go on while the game is paused. HECT tests TIM-003 and 004. The sixth slice (ADR 0013) adds Key Pressed and Key Released to rules, on named actions, with a new Pause action on P: one key pauses the game and resumes it. HECT test LOG-023. The seventh slice (ADR 0014) lets a Wait count real time, so a rule can pause the game a moment and resume it. HECT test TIM-005. The eighth slice (ADR 0015) filters Trigger Enter and Exit by layer and by tag, and lets a rule run once. HECT test LOG-024. Next in L3: the rest of the adapters (property set, solid collisions) and the rest of the tags.

## Strategy since 2026-12-01: one template at a time

Templates are no longer developed in parallel. Each one is validated by creating a real game in Hydro Studio before moving on to the next. No work on the next template starts without explicit validation of the previous one.

Order:

1. **Empty 3D**: the shared foundation of the engine and the editor.
2. **First Person**: INFERNO, a small FPS inspired by DOOM (1993).
3. **Third Person**: STARHOP.
4. **Top Down**: ZOMBLAST.
5. **Platformer and Isometric**: later.

Priorities while First Person is not validated: engine stability; Studio quality and ergonomics; shared features; the First Person Controller and its presets; the native behaviors needed for a complete FPS; saving, Play mode and standalone export; performance.

### Method, for each template

1. Develop the template and the native features it needs.
2. Test them in Hydro Studio.
3. Create a real game with this template. The user builds it themselves in Studio, guided step by step, with only the features that are actually available.
4. Record the limitations, bugs and ergonomic problems encountered.
5. Improve the engine and the editor accordingly, through generic functions, each one after agreement.
6. Resume creating the game.
7. Test performance, stability, saving and standalone export.
8. Document the features: the user-facing sheet (`docs/behaviors/`) and the manual for learning to use Hydro (`docs/wiki/`, bilingual: English `name.md`, French `name.fr.md`), in the same commit as the code.
9. Wait for the user's validation before the next template.

### Step 0 — Refocus (2026-12-01)

- [x] Third Person and Top Down set back to "Coming Soon": visible, not selectable. Their projects, previews, behaviors and generator (`tools/gen_templates.py`) stay in the repository.
- [x] Studio self-test: the 13 Third Person and Top Down checks are turned off by a switch (`setAsideTemplateChecks` in `studio/macos/App/SelfTest.swift`). The weapon check, which is generic, moves from Top Down to Empty 3D. The list of available templates is checked exactly, in the self-test and in the Swift tests.
- [x] Engine tests kept in full, including those of Third Person Camera, Top Down Camera and Aim Controller: this code stays compiled and embedded in exported games. The format test of the shipped scenes keeps the Third Person and Top Down scenes, so that they stay readable.
- [x] Active suite passed: format, clippy, 215 Rust tests, 85 Swift tests, release build, self-test 134 out of 134. Results in `docs/STATUS.md`.

### Phase 1 — Empty 3D, the foundation

Empty 3D has no associated game. Validation criterion: from Empty 3D, the user builds a lit room (floor, walls, a `.glb` model, a camera), presses Play, saves, reopens the project, exports the game and launches it.

Limitations already noted in the code, to confirm during this build: only one kind of light (directional), with no ambient light setting; no grid snapping; no copy-paste; one color per primitive, no texture; only `.glb` import.

- [x] Building the room, guided step by step (2026-12-01)
- [x] Generic improvements chosen, one by one: no friction reported by the user. Fixed at their request: the Color field of a Mesh Renderer is grayed out for a model, with its explanation, by a generic catalog rule (`present`, catalog version 7). Findings kept in the kanban: renaming through the menu only; no ambience or sky setting; no lamp
- [x] Saving, reopening and standalone export checked by hand, exported game launched from the Finder; active suite green (step 0)
- [x] Documentation: `docs/STATUS.md`
- [x] Validation by the user (2026-12-01). Empty 3D is validated; phase 2 begins.

### Phase 2 — First Person and LAST STAND

On 2026-12-02 the user replaced INFERNO with **LAST STAND** as the first official FPS demonstration: a solo wave survival game in a bunker (BUNKER 01), and the base of a future commercial Zombie Survival Kit. The engine and every native behavior stay free and MIT; the game is a separate project; the kit (prefabs, tuned settings, licensed assets, documentation) will be a separate, later product with no engine code of its own. The user builds the game in Studio; each blocker becomes a generic improvement, agreed before it is coded. One phase at a time; phase 4 is the first playable delivery.

| Phase | Work | Validation |
| --- | --- | --- |
| 1 | Greybox of a room, Modern FPS, collisions | Map made by the user in Studio, saved, played |
| 2 | Pistol, target, Health, shooting, reloading (ammo reserve to add) | Damage and ammo correct |
| 3 | Walker: chase and contact attack | A zombie can reach and kill the player |
| 4 | Prefabs (agreed on 2026-12-02: `assets/prefabs/<name>.prefab.json`, copies not linked, references outside emptied), Spawner, Wave Director, three waves, score, Game Over | Minimal loop, restart, first export |
| 5 | Points, purchases, paid door, second room, navigation | Transaction and navigation after opening |
| 6 | Barricade with five planks | Destruction and repair, collision and navigation |
| 7 | Max Ammo, Double Points | Pickup, expiry, restart without leftovers |
| 8 | Full map, four weapons, three zombies, ten waves, six power-ups | Complete, balanced game and victory |
| 9 | Assets, animation, audio, HUD, menus, optimization | Standalone demo, outside test |
| 10 | Kit extraction and packaging | Import into an empty project, a second map without engine changes |

The INFERNO plan below is kept as a record; its blockers (game interface, game flow) serve LAST STAND.

#### INFERNO (abandoned on 2026-12-02)

Already there: First Person Controller with the Modern preset (Tactical, Arena, Realistic and Retro in "Coming Soon" since 2026-12-01), hitscan Weapon, Health, Death Action, Follow Target, Contact Damage, Collectible, Interactable, Kill Zone, Checkpoint, Score, Timer, event → action links, duplication with reference remapping, standalone export.

INFERNO scope: a map of three or four rooms, one hitscan weapon, 10 to 20 melee enemies placed by hand, health pickups, a door, an exit, health and ammo on screen, victory, defeat and Restart. Original assets.

Blockers for a complete play session, to develop before the creation, each one after agreement:

- [x] Minimal game interface: health and ammo on screen, crosshair, end message. Coded on 2026-12-01 (P2a): UI Text, which shows a text or a game value, and Crosshair (`docs/behaviors/ui-text.md`, `docs/behaviors/crosshair.md`). Tried by the user the same day. Limitations: ASCII font without accents, no font license notice (OFL) yet in exported games.
- [x] End of game and restart: no action restarts the scene. Done on 2026-12-01 (P2b): Game Flow, End Game and Restart actions (`docs/behaviors/game-flow.md`), tried by the user.

To confirm during the creation: sound (`bevy_audio` is not compiled); an ammo reserve and ammo pickups; an action to enable or disable an object (a door goes through Death Action today); a visible weapon, placed as a child of the camera; a ranged attack for enemies; the cost of 20 to 30 enemies, to be measured.

- [ ] Blockers developed and tested in Studio
- [ ] Creation of INFERNO, guided, with its generic improvements
- [ ] Performance, stability, saving, standalone export
- [ ] Documentation
- [ ] Validation of the First Person template by the user

### Meshy integration in Hydro Studio — plan validated on 2026-12-01

Generate 3D models with Meshy from Studio, with the user's own key and credits (bring your own key). Studio only: the engine, the player and exported games have no dependency on Meshy. Order: after the two Phase 2 blockers, before the creation of INFERNO.

- [x] Free trial: a GLB with a JPEG texture, given to the player, is not drawn at all and nothing tells the user (log only: `feature "jpeg" is not enabled`). A GLB must be checked before import.
- [x] Increment 1: Settings › Integrations › Meshy (key in the Keychain, show or hide, Test Connection through the free balance request, Replace, Remove), File › Generate 3D Asset… and Generate… in the Assets drawer, Text to 3D (preview then textures, meshy-6-lite), followed without blocking Studio, GLB downloaded and inspected (triangles, size, texture formats, extensions Hydro cannot read), Import to Assets through the existing import. Manual page `docs/wiki/scene/generate-3d-models.md`.
- [ ] The user runs one real generation (15 credits with textures); the real file decides whether the engine needs JPEG or WebP decoding (separate agreement, sizes measured).
- [ ] Increment 2: complete window (Image to 3D, real Meshy settings, tasks resumed after a relaunch, every documented error).
- [ ] Increment 3: preview, rename, provenance file (excluded from export), collider on Add to Scene.
- [ ] Increment 4, generic: drag and drop from the Assets drawer into the scene (separate agreement).

### Suspended

- Third Person, Top Down, Platformer and Isometric templates.
- Tactical, Arena, Realistic and Retro presets of the First Person Controller: visible as "Coming Soon", not selectable, engine values and tests kept. Only Modern is developed and fully supported.
- Third Person Camera, Top Down Camera and Aim Controller: still in Add Component and tested, with no new development.
- B5b (prefabs, Spawner, projectiles) and B7 (TypeScript API): resumed only if creating a game shows the need.
- Moving Platform.
- Horde optimization: first measure with the actual number of enemies in INFERNO.
- Windows campaign.

### Reactivating a set-aside template

1. `"availability": "available"` in its `template.json`.
2. For Third Person and Top Down, `setAsideTemplateChecks = true` in `studio/macos/App/SelfTest.swift`.
3. The expected lists in `testShippedTemplatesAreAllValid` (`studio/macos/Tests/StudioKitTests/StudioKitTests.swift`) and in the self-test's check of the embedded templates.

## Engine base already in place

- [x] Workspace, pinned toolchain, dependency matrix (ADR 0001)
- [x] JavaScript VM with time budget and memory limit
- [x] Fixed 60 Hz loop, bounded catch-up, Rapier once per tick
- [x] `engine-core`: versioned JSON scene, UUID, validation, unknown components preserved, atomic write
- [x] Main scene loaded in the runtime, hierarchy, inherited disabling
- [x] `player` with no dependency on the editor, built-in smoke test

## M0 — Native spike

- [x] `engine-ffi`: versioned C ABI, tested header, no panic crosses it
- [x] `engine-editor-api`: session driven by the host, without winit
- [x] `NSView` + `CAMetalLayer` viewport in a SwiftUI window, lit and animated scene
- [x] One-off and continuous resize, Retina
- [x] Mouse input via AppKit: orbit, zoom
- [x] Minimize, full screen
- [x] 20 detach/attach cycles, closing and reopening a project, without leaks
- [x] Per-frame cost on the main thread measured
- [x] ADR 0004
- [ ] Manual checks: on-screen rendering, trackpad, second display (list in STATUS)
- [ ] Repeated Play/Stop (depends on M3)
- [ ] Memory footprint brought down toward the budget, or budget revised

## M1 — Studio shell

- [x] Memory footprint measured by category and reduced (editor shadows at 1024): 395 → 345 MB; MSAA and render scale trials inconclusive
- [ ] Footprint under 300 MB, or budget revised: 195 MB of graphics memory of unidentified origin
- [x] Project opening measured: 40 to 50 ms, no thread needed; first frame 120 to 135 ms
- [x] Main thread: presentation without waiting for the display, `tick` p95 from 7 ms to under 2 ms
- [x] Scene snapshot from the engine to Studio (ABI version 2, scene revision)
- [x] Welcome window: New, Open, recents; Empty 3D template embedded
- [x] Workspace: navigator, viewport, inspector, bottom panel, resizable and hideable, state restored per project
- [x] Native toolbar and menus on a single command registry
- [x] Design system: tokens, PanelHeader, PropertyRow, Vector3Value, ComponentSection, EmptyState, StatusIndicator, DiagnosticRow, SearchField
- [ ] Editing components (NumericField, Vector3Field, AssetPicker, AssetThumbnail): with M2
- [x] Light and dark themes, preferences
- [x] ⌘K command palette (Actions, Objects)
- [x] Swift 6 language mode
- [x] Application icon
- [x] Gate, automatic part: Tab between viewport and panels, 1024 × 640 without overlap or clipped content
- [ ] Full self-test run at 59 out of 59, screen unlocked
- [ ] Gate, manual part: clicks, typed shortcuts, VoiceOver, Full Keyboard Access (list in STATUS)

## M2 — Editing

- [x] Scene commands in `engine-core`: create, delete, duplicate, rename, enable, reparent, property, component
- [x] Bounded transactional history, exact "modified" state after undo
- [x] ABI version 3: grouped commands, undo, redo, save, selection, tools, component catalog
- [x] The editing viewport no longer simulates (ADR 0005)
- [x] Scene Navigator: multiple selection, creation, renaming, duplication, deletion, reparenting without cycles, ordering
- [x] Picking and selection outline
- [x] Move, rotate and scale gizmos per axis, local or world frame; one drag = one step
- [x] Inspector built from the engine catalog: Transform in degrees, components, Add Component with dependencies, reset and removal
- [x] Saving, modification indicator, prompt on close
- [x] Import of `.glb` models and placement in the scene
- [x] Removal of `crates/engine-editor` and `bevy_egui`
- [x] Gate, automatic part: create, edit, save, close, reopen without loss
- [ ] Gate, manual part: drag and drop, inline renaming, rotate and scale handles (list in STATUS)
- [ ] Deltas: rebuild only what changes (60 ms per edit at 1000 objects today)
- [ ] Import of images and audio, asset identifiers: with the systems that use them

## Templates and Play mode — plan validated on 2026-11-30, T1 done

History. Going forward, the 2026-12-01 strategy at the top of this file is authoritative.

Source: `docs/STUDIO_NATIVE_TEMPLATES.md` (version 3). Four templates at MVP: Empty 3D, First Person, Third Person, Top Down. Platformer and Isometric visible, disabled, "Coming Soon". Three showcase games built afterwards by the user, guided step by step: INFERNO, STARHOP, ZOMBLAST.

### Audit of what exists

| Need | State |
| --- | --- |
| Scene format, UUID, hierarchy, validation, atomic write | Exists, tested |
| Components: Transform, MeshRenderer (primitives, GLB, color), Camera, DirectionalLight, Collider (box, sphere, capsule, sensor), RigidBody | Exist |
| Inspector, units, limits, undo/redo | Exists; it is built from the engine catalog, a new component appears in it without Swift code |
| Project creation from an embedded template, without overwriting, independent copy | Exists (`ProjectCreator`), tested; no manifest, no preview, no version |
| Empty 3D template | Exists, but with a floor. Version 3 asks for a camera, a light and nothing else: the floor is to be removed |
| New Project window | Simple sheet (name, folder, list). No card grid |
| Fixed-step 60 Hz simulation, Rapier | Exists in the runtime and the `player`; turned off in the editor |
| `player`: standalone binary that plays a project | Exists, with no dependency on the editor |
| Play / Pause / Stop in Studio | **Missing** |
| Game input: keyboard, relative mouse, pointer capture, gamepad, action table | **Missing**. The ABI only carries the pointer and the scroll wheel |
| Character controller | **Missing**. Rapier provides a kinematic controller (ground, slopes, steps) to wrap |
| Game cameras: first person, third person with avoidance, top-down view | **Missing** |
| Spawn Point, Kill Zone, respawn, sensor events | **Missing** |
| Standalone `.app` export | **Missing**. The `player` exists; it has to be assembled with the project data |
| TypeScript scripts linked to objects | **Missing**. The QuickJS VM exists with its time and memory limits, nothing links it to objects; no TypeScript transpilation, no SDK |
| HUD, audio, particles, textures, point lights, prefabs, environment | **Missing**. Needed for the showcase games, not for the templates |

Incompatibility to resolve: the document proposes `project.d2o` and `Main.scene`; the repository uses `project.json` and `scenes/Main.scene.json`, already read, validated and tested everywhere. Proposal: keep the current names and only add `template.json` and `preview.png` next to the project.

### Decisions to validate

1. **Play in a separate world, in the same process — to be checked by a trial.** Play would create a second Bevy application from a snapshot of the document, with the simulation, and would draw in the same viewport; Stop would destroy it and give the viewport back to the editor. The editing scene could not be modified by the game. What is already validated: detaching and reattaching a session's viewport (120 cycles), and sessions opened one after the other. What is not: two live Bevy applications at the same time (two graphics devices, two render threads, extra memory). T3 therefore starts with this trial, with its criteria: 20 Play/Stop cycles without error or leak, Play in under one second, memory measured during Play. Fallback if the trial fails: close the editing session during Play and recreate it on Stop from the document, which Studio keeps (40 ms measured at opening).
2. **Controllers and cameras are generic engine components, in Rust**, described in the catalog: they appear in the inspector like the others. A template is only a scene that composes them. No template name in the engine.
3. **Templates do not need scripts.** The showcase games do (weapon, enemies, waves, HUD). TypeScript scripting is therefore a separate work item, to do after the four templates and before INFERNO, with a prior trial of the transpilation.
4. **Gamepad: postponed**, unless told otherwise. The document asks for it "if a backend is available"; there is none, and adding it touches the ABI and Swift (GameController framework).
5. **AZERTY and QWERTY keyboards by physical key position**: WASD on a US keyboard maps to ZQSD on a French keyboard, with no setting.

### Steps

Each step ends with its tests, the Studio self-test and a STATUS update. A step is started only once the previous one is validated.

- [x] **T1 — Template format and creation service.** `template.json` validated at launch (identifier, versions, preview, start scene, licenses, relative paths), faulty templates left out with their reason, "Coming Soon" cards declared without a project, Empty 3D reduced to a camera and a light, template origin recorded in the created project, project checked before it is delivered. First Person, Third Person and Top Down are declared "Coming Soon" as long as they do not exist.
- [ ] **T2 — New Project window.** Card grid in the style of Xcode, four active and two disabled, then name and location, with a way back. After creation: scene open, level framed, player selected. A card shows the real preview of its template as soon as that template exists; until then, an icon. Files: `Welcome/`. Tests: self-test, VoiceOver and keyboard by hand.
- [ ] **T3 — Play / Pause / Stop.** Separate world, buttons and Run menu, ⌘R and ⌘., play indicator, 20 cycles without leaks or scene mutation. Files: `engine-editor-api`, `engine-ffi` (ABI 4), `Workspace/`, `Viewport/`. Validates Empty 3D: Play shows the camera's view.
- [ ] **T4 — Game input.** Keyboard and relative mouse through the ABI, pointer capture during Play only, released by Escape and Stop, keys released on loss of focus. Editable action table (Move, Look, Jump, Sprint, Crouch, Interact). Files: `engine-runtime/input`, `engine-core` (component), `Viewport/`.
- [ ] **T5 — Character controller and First Person.** Kinematic controller on Rapier (ground, gravity, slopes, obstacles, jump, sprint, crouch if there is room), first-person camera, Spawn Point, Kill Zone. First Person template with its arena and its preview rendered from the scene. Tests: fixed-step movement logic, collisions, jump at the set height.
- [ ] **T6 — Third Person.** Orbit camera with follow and wall avoidance, movement relative to the camera, rotation toward the direction. Template with a 30 × 30 m floor, ramp, platform, respawn, and its preview.
- [ ] **T7 — Top Down.** Tilted or orthographic camera with smooth follow, movement on the plane, facing the cursor by ray and plane. Template and preview.
- [ ] **T8 — `.app` export.** Assembly of the `player` and the project data, launch outside the repository. Measurements: creation, Play, frames per second, memory.
- [ ] **T9 — Validation of the four templates by the user.**
- [ ] **T10 — TypeScript scripting**, trial then integration, and generic capabilities missing for the games (HUD, audio, raycast, events), each one after agreement.
- [ ] **T11 — INFERNO, STARHOP, ZOMBLAST**, built by the user in Studio, guided step by step. Then Sample Games on the welcome screen.

## Native behaviors — plan validated on 2026-11-30, B1 done

Source: `docs/NATIVE_BEHAVIORS.md`. It replaces steps T2 to T11 above: the template controllers and cameras are the first native behaviors.

### Existing, incomplete, missing

| Topic | State | Detail |
| --- | --- | --- |
| Object: stable UUID, name, hierarchy, active, Transform | Exists | |
| Collider, sensor (Trigger), Rigid Body, Mesh Renderer, Camera | Exist | |
| Light | Incomplete | Directional only |
| Behavior registry, single source on the Rust side | Partly exists | `engine-core/src/catalog.rs`: name, category, description, default values, bounds, dependencies, type of each property. Missing: stable versioned identifier, per-component enabling, declared events and actions, search synonyms, incompatibilities, migrations, "object reference" property type |
| Inspector generated from the registry | Exists | Units, bounds, help, mixed values in multi-selection, Reset and Remove per component |
| Inspector: Copy/Paste, dragging on numbers, favorites and recents, reference field with drag and drop | Missing | |
| Add Component: search, categories, description, dependencies | Exists | Dependencies are added automatically, without confirmation |
| Commands, Undo/Redo, atomic save, unknown data preserved | Exists | |
| Duplication with remapping of internal references | Missing | Today the data is copied as is; no consequence as long as no component references an object |
| Fixed-step 60 Hz simulation, Rapier | Exists | In the runtime and the `player` |
| Play / Stop in an isolated world | Missing | |
| Input: remappable actions, keyboard, relative mouse, capture | Missing | |
| The twenty P0 behaviors | Missing | |
| Event → action links | Missing | |
| Prefabs with overrides | Missing | Required by Spawner and by Weapon in projectile mode |
| Collision masks | Missing | Required by Weapon, Projectile, Contact Damage, Collectible, Kill Zone |
| Audio Source, Animator, Button | Missing | UI Text and Crosshair exist since 2026-12-01 |
| `.app` export | Missing | The standalone `player` exists |
| TypeScript API | Missing | A QuickJS VM exists, with tested time and memory limits; nothing links it to objects. To be validated by measurement before choosing it |
| Console and diagnostics before Play | Missing | |

### Conflicts settled on 2026-11-30 (proposals accepted)

1. **Scene format.** The document proposes a `behaviors` list with `type`, `version`, `enabled`, `properties`. The repository stores a `components` table, name → data, read and tested everywhere, and both the inspector and the commands rely on it. Proposal: a behavior is a component like any other, in the same table; we add a reserved `enabled` key to it, and the version comes from the registry, with migration at open time. Consequence: **only one instance of a behavior per object**. Two Timers on one object would require two child objects. If you want several instances, we have to switch to the list, and rewrite the format and the commands.
2. **Default values.** The two documents do not give the same figures (first-person field of view 70° or 75°, speed 4 and 7 m/s or 5 m/s, jump height or jump velocity). Proposal: component default values follow the behaviors document; each template sets its own according to the templates document.
3. **Order.** The behaviors document asks for a Health vertical slice, with Play/Stop and export, before the controllers. The templates plan put export at T8. Proposal: follow the behaviors order.
4. **Spawn Point.** The templates document mentions it, the behaviors document does not (Checkpoint, Kill Zone, Death Action in Respawn mode). Proposal: no extra component; the initial spawn point is a Checkpoint marked as the starting point.

### Increments

Each one ends with tests, the Studio self-test, a check in the exported runtime as soon as it exists, and your validation.

- [x] **B1 — Play / Stop, extended registry, Health slice** (ADR 0006, done on 2026-11-30). Trial of two worlds in the same process, with a planned fallback. Registry: stable identifier, version, `enabled`, declared events and actions. Health end to end: inspector, Undo, save, Play, Stop that leaves the scene intact. Minimal `.app` export to check the same behavior outside Studio.
- [x] **B2a — Input, Character Motor, Player Input, First Person Camera, First Person template** (2026-11-30). Keyboard by physical position and relative mouse through the ABI (version 5), pointer capture released by Escape, Stop, Pause and loss of focus. Object references in the catalog, the inspector and duplication; conflicts between components; Play refused if a reference is broken. To be validated by the user by playing it.
- [x] **B2b, first part** (2026-11-30): Kill Zone and Checkpoint (respawn after a fall), two-step New Project window with the card grid, the previews and the "Coming Soon" cards.
- [x] **First Person Controller and presets** (2026-11-30, `docs/FPS_CONTROLLER_PRESETS.md`). A single component with five presets and Custom, on the existing character motor: Standard and Arena models, crouch, strafe and backward multipliers, coyote time, jump buffer, bunny hop, camera effects. Catalog version 5: sections, tooltips, grayed-out fields, computed values, presets. The First Person template uses it, in Modern. Still to do: stamina, slide, fall damage, prefabs.
- [x] **B2b, continued** (2026-11-30): Third Person Camera (orbit, wall avoidance), Top Down Camera (perspective or orthographic), Aim Controller (movement, camera, pointer on the ground), Third Person and Top Down templates with their previews. The pointer position reaches the game through the existing input, with no ABI change. To be validated by the user by playing it.
- [x] **B3a — Links, Score, Collectible, Timer** (2026-11-30, `docs/behaviors/links.md`). Event → action links stored on the source object, add and remove commands, non-blocking diagnostics (deleted target, unknown action, loop), execution deferred by one step with a queue bounded at 256 actions per frame, editor in the inspector. Catalog version 6.
- [x] **B3b** (2026-11-30): Death Action (Disable, Destroy, Respawn), Interactable (E key or entering a volume), Collider layer and "Affects" filter on Kill Zone, Checkpoint and Collectible, replacing a link in place.
- [ ] **Rest of B3.** Physical collision filtering by layer (who hits whom), parameters taken from the event, Interactable prompt text (with the game interface, B6).
- [ ] ~~B3 — Events and world.~~ Split into B3a and B3b. Event → action links (stable identifiers, checked types, bounded queue, detected cycles, deleted references visible as invalid), link editor in the inspector. Collision masks. Score, Timer, Collectible, Interactable, Checkpoint, Kill Zone, Death Action.
- [x] **B4 — Combat** (2026-12-01). Hitscan Weapon (aiming by the object or by the camera, fire rate, magazine, reload, Affects filter), Contact Damage (one hit per interval and per target), damage category and source, event order documented in the Health sheet. The mouse click reaches the game during Play, with no ABI change.
- [x] **Hydro** (2026-12-01, `docs/HYDRO_REBRANDING.md`). Hydro becomes the public name, D2O stays the codename and the repository name. App name, executable, app identifier, component identifiers (`hydro.*`), exported games, docs and logos move to Hydro; orange becomes glacier blue. Migrations: D2O Studio preferences carried over once, old exported games recognized, old `d2o.*` identifiers still read. Rule going forward: the TypeScript SDK (B7) will be `@hydro/sdk`, with the `hydro` namespace; a Hydro file extension will come with a real package format.
- [x] **Native Hydro Studio palette** (2026-12-01, `docs/HYDRO_STUDIO_COLOR_PALETTE.md`). macOS semantic colors centralized in `Tokens.swift`, accent chosen in macOS (no app-specific accent), native selection, system status colors, viewport selection outline in the accent color (ABI 6). Secondary text is darkened in light theme to keep AA contrast. Tried then removed: the navigator as a native sidebar, which could not be checked by the self-test screenshots and shifted the panel measurements.
- [x] **B5a — Follow Target and measurements** (2026-12-01). Straight-line pursuit through the Character Motor, named target or nearest player, dead or vanished target ignored. Measurements at 100, 500 and 1000 pursuers in `docs/behaviors/follow-target.md`: 9, 41 and 87 ms per step, the cost of a tight horde.
B5b, B6, B7 and B8 below are replaced by the 2026-12-01 strategy: what INFERNO needs from them is taken into phase 2, the rest is suspended.

- [ ] **B5b — Prefabs, Spawner, projectiles.** Prefabs with overrides and reference remapping, Spawner, Projectile and Weapon in projectile mode. File format to decide (Hydro public name).
- [ ] **B6 — World and game interface.** Moving Platform that carries the character, UI Text and Button, link to the HUD, Audio Source, scene restart action. Animator if the import pipeline allows it, otherwise postponed and stated.
- [ ] **B7 — TypeScript API.** Measurement and audit of the VM, typed API generated from the registry, scripts linked to objects, properties exposed in the inspector.
- [ ] **B8 — The three games.** INFERNO, STARHOP, ZOMBLAST, built by you in Studio, one action at a time. Each blocker becomes a generic improvement, after your agreement. P1 behaviors are promoted only if a game requires it (Wave Director, Door).

Risks: two Bevy worlds in one process (never tried); character controller and moving platforms (delicate with any physics engine); prefabs (they touch the format, the commands and the inspector); scripting (no TypeScript transpilation today); memory, already over budget before Play.

## Windows campaign (outside the MVP)

- [ ] Smoke test of the player on a real Windows x64 machine
