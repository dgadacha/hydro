# Engine Requirements --- MVP v0.1 & Project Island

> Product and technical requirements for Claude Code. Engine name to be defined. Project Island is the reference game, not an internal module of the engine.

## 1. Vision and mandatory rules

Create the most accessible native 3D engine possible for independent developers. Simple by default, extensible when needed. The first user must be able to create a playable scene in ten minutes after installation, without a terminal or an account. Favor stylized 3D, small teams and desktop games. The interface is in English in the MVP, with understandable documentation and examples. The engine works offline once installed.

-   MUST: native Windows x64 and macOS ARM64, same project format and same features. macOS Intel subject to hardware tests; Linux later.
-   MUST: Rust code, runtime independent of the editor, editable game data, easy Git versioning.
-   MUST: no Electron, no dependency on a remote service, no Project Island logic hard-coded in the engine.
-   MUST: favor a working vertical slice over an accumulation of incomplete modules.
-   SHOULD: MIT for the original code, subject to validation of dependencies and asset licenses.
-   Out of MVP: 2D gameplay (2D UI included), multiplayer, mobile, Web, consoles, generative AI, marketplace, mesh editor, visual scripting, open world streaming, real-time GI, custom renderer.

## 2. Stack and technical decisions

  ----------------------------------------------------------------------------------------------------------------------------------------------
  Subsystem               MVP choice                                    Rule
  ----------------------- --------------------------------------------- ------------------------------------------------------------------------
  Language                Stable Rust                                   Pin the toolchain and Cargo.lock

  Framework               Full Bevy                                     Use the existing ECS, rendering, assets, animation, UI, input and tasks

  GPU                     wgpu via Bevy                                 Metal on macOS, DX12/Vulkan on Windows; do not duplicate the renderer

  Shaders                 WGSL                                          Materials compatible with the chosen Bevy version

  Editor                  egui + compatible Bevy integration            Native viewport, no WebView

  Physics                 Rapier3D via compatible Bevy plugin           No second physics simulation

  Audio                   Bevy Audio                                    Kira only if a demonstrated need justifies it

  Scripts                 TypeScript compiled to JS + embedded QuickJS  Test the Rust binding, the limits and the builds before generalizing

  TS compilation          Rust transpiler or distributed bundler        Controlled resolution, separate TS diagnostics if needed

  Data                    Serde, JSON, UUID                             Versioned schemas independent of Bevy

  Models                  GLB/glTF 2.0                                  PNG/JPEG, WAV/OGG; optional KTX2

  Profiling               tracing, Bevy diagnostics, optional Tracy     Measure CPU, GPU and memory
  ----------------------------------------------------------------------------------------------------------------------------------------------

Preliminary step: choose a stable Bevy version and check the bevy_egui / bevy_rapier3d / JS runtime matrix. Do not assume the latest versions are compatible. Pin the versions after a spike on both OSes. Document the choices in docs/adr/. Do not introduce competing versions of winit, Rayon or glam without need. References: https://docs.rs/bevy/latest/bevy/ ; https://bevy.org/assets/ ; https://github.com/bevyengine/bevy/blob/main/Cargo.toml . Check the APIs of the chosen version; the examples below are contracts to implement, not APIs that already exist.

## 3. Repository architecture

``` text
engine/
  Cargo.toml
  Cargo.lock
  rust-toolchain.toml
  crates/
    engine-core/       # IDs, schemas, components, events
    engine-assets/     # catalog, import, cache
    engine-runtime/    # plugins, simulation, gameplay API
    engine-render/     # Bevy adapters, stylized materials
    engine-scripting/  # JS VM, bindings, compilation
    engine-editor/     # panels, commands, gizmos
    engine-export/     # packaging and validation
    player/            # runtime executable without the editor
  sdk/engine.d.ts
  templates/empty-3d/
  examples/project-island/
  benchmarks/
  tests/fixtures/
  docs/adr/
  .github/workflows/
```

Directed dependencies: editor -\> runtime, assets, export ; player -\> runtime ; runtime -\> core, assets, render, scripting (through interfaces) ; no reverse link to editor. Avoid cycles by placing the command and event interfaces in core. Modules are crates or internal modules depending on their real complexity; do not create empty crates just to match the tree.

### 3.1 World and components

GameObject is a facade over the ECS entity. Stable UUID on disk, Bevy Entity only in memory. UUID -\> Entity index, references invalidated on destruction or world change. Local Transform, with the global computation done by Bevy. Hierarchy without cycles, one root per object, stable child order. Units: meters, seconds, radians internally, degrees in the inspector, Y-up and -Z-forward frame. Components are data, systems operate on groups of entities. No deep GameObject inheritance.

Minimum components: Name, Active, Transform, MeshRenderer, Camera, DirectionalLight, PointLight, Collider, RigidBody, CharacterController, Script, Animator, AudioSource, Health, Tag, PrefabInstance, UIAnchor. Inherited and tested deactivation; deactivated objects do not simulate and do not render. Native components stay editable through a registry of typed metadata: type, default, min/max, units, serialization, validation, field editor.

### 3.2 Loop and events

Input -\> gameplay commands -\> fixed 60 Hz simulation -\> collision events -\> application of deferred commands -\> interpolation/animation/camera -\> Bevy extraction and rendering. Use the schedules and the actual order of the selected Rapier plugin; never call the physics engine twice. Limit catch-up to 4 ticks per frame, log overruns. Bounded visual delta, pause and step-by-step. No promise of bit-for-bit cross-platform determinism. Script callbacks do not mutate the world directly during an ECS iteration; commands are validated at phase boundaries.

## 4. Project and asset formats

``` text
MyGame/
  project.json
  scenes/Main.scene.json
  prefabs/Player.prefab.json
  assets/models/
  assets/textures/
  assets/audio/
  assets/materials/
  scripts/
  settings/input.json
  settings/render.json
  .engine/cache/     # ignored by Git
```

Scene example (proposed format):

``` json
{
  "schemaVersion": 1,
  "id": "scene-main",
  "name": "Main",
  "objects": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440000",
      "name": "Player",
      "parent": null,
      "active": true,
      "components": {
        "Transform": {"position":[0,1,0],"rotation":[0,0,0,1],"scale":[1,1,1]},
        "CharacterController": {"speed":5,"jumpSpeed":6,"radius":0.35,"height":1.7}
      }
    }
  ]
}
```

Stable resource IDs through .meta files or a committed catalog. Normalized relative paths, no absolute paths and no `..` traversal. Atomic save with a temporary file and an OS-appropriate replacement; migration backup; refusal to overwrite an unrecognized future format. Preserve unknown components on open. Validation of UUIDs, references, types and cycles. Generated files do not pollute Git.

Import of GLB/glTF, PNG/JPEG, WAV/OGG by drag and drop. Asynchronous import, thumbnail, actionable error message, placeholder if an asset is missing. Reuse handles and meshes; release them when no longer referenced. Hot reload with debounce, keeping the last valid asset. Prefab = reusable subtree with stable local references, simple per-instance overrides, no nested prefabs in the MVP. Deletion/renaming with reference diagnostics. Prevent external glTF files from escaping the import folder.

## 5. Native editor --- detailed UX

``` text
+------------------------------------------------------------------+
| Project / Save        Play | Pause | Stop             Export    |
+--------------+--------------------------------+------------------+
| Scene Tree   | Viewport 3D                    | Inspector        |
| + Add object | Move Rotate Scale Local/World  | Name / Active    |
| Camera       |                                | Transform        |
| Sun          |    real-time scene             | Mesh Renderer    |
| Player       |    grid + selection gizmo      | Collider         |
| Ground       |                                | + Add Component  |
+--------------+--------------------------------+------------------+
| Assets / Console / Diagnostics                                   |
+------------------------------------------------------------------+
```

Welcome screen: New, Open, Recent, Open Project Island. New project: name + folder, ground/camera/light scene, no complex wizard. Resizable panels, dark theme, HiDPI Retina scaling, consistent icons, tooltips, useful empty states. Search for objects and components. Ctrl/Cmd+K command palette if time allows.

-   Scene Tree: create primitive/camera/light/empty, select, rename, duplicate, delete, reorder, drag-and-drop parenting that keeps the global transform. Forbid cycles; handle non-uniform scales explicitly if decomposition is impossible.
-   Viewport: free camera WASD/QE or configurable ZQSD, right click, Alt+click orbit, mouse wheel zoom, F focus. Picking, highlighting, translation/rotation/scale gizmo, local/global, configurable snap. Do not select through panels. Rendering into a dedicated target that is resized without reallocation on every pixel of a drag.
-   Inspector: editing of typed properties, bounded sliders, asset picker, adding/removing components with explicit dependencies, error display. No JSON required.
-   Assets: tree, search, import, drag and drop of models and prefabs into the scene. Console: info/warning/error, filter and script location. Diagnostics: FPS, frame time, entities, draw calls if available, estimated memory.
-   Undo/redo: reversible commands, bounded history, coalesce a drag into one operation; creations, deletions, properties, parenting. Ctrl/Cmd+S, Z, Shift+Z, D; delete with a guard when a text field is active. Unsaved indicator; close confirmation.

### 5.1 Play Mode

On Play, snapshot of the editing data into an isolated simulation world; immutable GPU resources can be shared. No duplication of the renderer. Possible implementation through a sub-app or by rebuilding runtime entities from the snapshot with strict separation of resources. Editor mode triggers neither scripts nor gameplay physics. Pause stops the simulation; Stop destroys the runtime entities, VM, commands, timers and audio, and restores the edited scene exactly. No runtime change is saved by default. Automated test of 20 Play/Stop cycles and leak check. Mouse focus released on Escape. Errors never close the editor.

## 6. 3D rendering and visual identity

Reuse Bevy's forward pipeline, directional + ambient lighting, limited point lights, directional shadows with adjustable distance and quality, GPU-compatible anti-aliasing. Three presets Low/Medium/High; render resolution and render scale separate from the UI resolution. VSync, FPS limit and reduced rendering when the window is inactive. sRGB colors for albedo, linear space for normals/data. Transparency and alpha cutout tested; missing materials visible in magenta.

Two MVP materials: Standard (base color, texture, roughness, metallic, normal) and Toon (2-4 light bands, shadow color, optional rim light, stylized specular). Readable shadows and soft transitions; optional outlines after validating their cost. No different pipeline per OS. Sky gradient and simple fog; stylized opaque or semi-transparent water with animated normals, foam through a mask, no mandatory SSR reflection. Instanced grass/trees and vertex shader wind. Simple particle effects: burst, lifetime, speed, gravity, color and size, bounded pool, billboards. Material examples available in the asset browser.

## 7. Physics, controllers and native behaviors

Rapier: static/dynamic/kinematic bodies, box/sphere/capsule colliders, static mesh for scenery, sensor, friction/restitution, layers/masks, raycast. No dynamic concave mesh. Debug draw. Capsule CharacterController with movement resolved by shape cast, max slope 45°, step 0.3 m, gravity, jump and grounded. Set the exact dimensions according to the Rapier convention (total height versus segment). Do not combine frame-by-frame teleportation with dynamic simulation. Orbital third person camera with bounded pitch, FPS-independent smoothing and obstacle correction by sphere cast. FirstPerson second, if the schedule allows.

  ----------------------------------------------------------------------------------------
  Native behavior         Essential parameters            Test
  ----------------------- ------------------------------- --------------------------------
  ThirdPersonController   speed, sprint, jump, gravity    move and jump on terrain

  FollowCamera            target, offset, damping         no clipping through walls

  Health                  max, current, invulnerability   damage, death once

  Collectible             tag, amount, sound              picked up once

  Interactable            radius, prompt, event           E only within range

  Trigger                 filter, once                    reliable enter/exit

  Rotator                 axis, speed                     FPS-independent animation

  AudioSource             clip, loop, volume, spatial     stops on Stop

  Animator                clips, state, transition        idle/run/attack

  Spawner                 prefab, interval, maxAlive      limit respected
  ----------------------------------------------------------------------------------------

AI Chase and Door can be implemented in the demo scripts. Complex navigation/navmesh out of MVP ; use simple waypoint paths, steering and raycasts, with explicit behavior limits. Do not present local steering as universal navigation.

## 8. TypeScript scripting

Goal: the user writes a .ts file in their favorite editor, attaches the script to an object, then hits Play without compiling any Rust. engine.d.ts SDK for autocompletion. The transpiler erases types and produces JS modules; type checking requires a separate step. Relative resolution and a virtual `engine` module, no Node.js, arbitrary npm, network, FS or process. QuickJS does not run TypeScript directly. Mandatory spike on ARM64/x64 compilation, module loading, interrupt handler, memory limits and exceptions. Choose a compatible integration, or reassess Lua with approval before any change of language.

``` ts
import { Behavior, Audio, type GameObject } from "engine";

export default class Crystal extends Behavior {
  amount = 1;
  private collected = false;

  onTriggerEnter(other: GameObject) {
    if (this.collected || !other.hasTag("Player")) return;
    this.collected = true;
    this.events.emit("crystal.collected", { amount: this.amount });
    Audio.play("audio/crystal.ogg");
    this.object.destroy();
  }
}
```

Lifecycle contract: onStart, onUpdate(dt), onFixedUpdate(dt), onTriggerEnter/Exit, onDestroy; collision events if configured. onStart once per instance, onDestroy best effort. Properties exposed through an explicit typed manifest (number, bool, text, vec3, asset ref, object ref), default values and validation; no magic TS reflection. Event identifier types are documented. Minimal API: GameObject find/tag/get/set transform/enable/destroy, Scene instantiate/load, Input pressed/held/axis, Physics raycast, Events emit/subscribe, Audio play, UI setText/setVisible, Time, Log. Return a controlled error on a stale handle. No Rust pointers exposed.

One VM per playable world for the MVP, one instance per script/entity, not one VM per object. Sequential execution of JS callbacks, deferred mutation, no unbounded native call; favor batched native operations. Initial budget of 2 ms of script CPU per frame in the demo scene, configurable callback timeout and initial memory limit of 32 MiB to adjust; interrupt handler tested with an infinite loop; native callbacks bounded as well. Forbid eval/arbitrary import if possible. This is not a guarantee of isolation against hostile code; untrusted projects should open with scripts disabled by default. Catch exceptions and disable the faulty component. Clean up subscriptions on Stop.

MVP hot reload: automatic recompilation in edit mode; in Play, reload through a scene restart with an explicit message. Hot state preservation later. The last valid compiled version is kept for editing, but export is blocked if the sources are invalid.

## 9. UI, audio, animation, input, saving

Runtime UI through Bevy UI: Canvas, Panel, Text, Image, Button, ProgressBar; anchors, simple flex layout, 1920x1080 reference resolution, adaptation to 16:9 and common ratios. Property inspector and preview; no Figma clone in the MVP. UI intercepts clicks, keyboard support for menus. Audio: 2D music, 3D effects if the backend supports the feature, master/music/sfx volume, distance attenuation, initial limit of 24 voices. Animation: import GLB clips, play/loop, idle/walk/run/attack/hit/death transitions; root motion out of MVP, movement driven by physics. Input actions move, look, jump, sprint, attack, interact, pause ; AZERTY/QWERTY keyboards through configurable mappings, mouse, optional gamepad. Game saves in the per-OS application directory, versioned JSON and atomic write; the Project Island MVP can simply offer in-memory checkpoints and restart. No user file stored in the installation folder.

## 10. Export and distribution

Independent native player, scenes/assets/scripts packaged after reference validation; no editor dependency in the player's Cargo graph. Release build, reduced features and separate symbols if appropriate. Export through a precompiled player template for the target, copy of the used assets (or all declared assets for dynamic refs), build manifest, compiled scripts, hash check. Initial runtime format is a simple folder, no mandatory custom archive format. Windows .exe + data folder in a ZIP; macOS .app with Resources, Info.plist, ARM64 architecture; signing/notarization documented for public distribution. The MVP first guarantees export for the host platform. Windows cross-export from a Mac is possible with Windows templates produced in CI, but tests on Windows are mandatory; no promise of automatic cross-compilation/signing. No SDK required on the user's machine for an export from the provided templates. Clear packaging errors, do not overwrite an unrecognized folder. Test on a clean machine without Rust, Node or the editor.

## 11. Optimization and measurable budget

Do not rewrite the renderer before profiling. Reuse Bevy batching, frustum culling and tasks; check that they are actually enabled. Cache handles, avoid per-frame allocations in hot paths, targeted ECS queries, instancing for vegetation, simple manual LOD before automatic LOD. Asynchronous CPU loading, GPU uploads spread out if needed. No texture streaming or complex occlusion without proof of need. Profile every system added. Limit shadowed lights, shadow resolution, transparency and overdraw. No busy loop when the editor is idle.

  ----------------------------------------------------------------------------------------
  Target measure (not guaranteed)                  Initial budget
  ------------------------------------------------ ---------------------------------------
  Project Island 1080p medium                      Stable 60 FPS, p95 frame \<= 16.7 ms

  High target on M3 Pro and mid-range PC           120 FPS if possible, 8.33 ms

  Fixed CPU simulation                             \<= 4 ms p95

  Total script CPU                                 \<= 2 ms p95

  RAM empty editor scene                           \<= 300 MiB, stretch, to measure

  RAM Island runtime                               \<= 600 MiB

  Editor cold start                                \<= 2 s stretch

  Play/Stop simple scene                           \<= 1 s stretch

  Compressed editor size                           \<= 100 MiB stretch

  Compressed empty runtime excluding assets        \<= 30 MiB stretch

  Compressed full demo                             \<= 100 MiB target
  ----------------------------------------------------------------------------------------

Release measurements outside the debugger, 1080p actually rendered (not implicit Retina), VSync off for throughput, 10 s warm-up + 60 s capture, three repetitions, median FPS and p95/p99 frame time, not only the average. Cold start separate from warm cache. Reference hardware: Mac M3 Pro ARM64 and a mid-range Windows x64 PC with a DX12 GPU (exact model to be set); record OS, GPU, RAM, drivers. Measure RSS and GPU memory separately, taking Apple unified memory into account. Benchmark scenes: empty, 1000 cubes with the same materials, 100 physics bodies, 100 scripts, the real island. Versioned reports; flag any reproducible regression \>10%. Budgets are validated on real hardware, not through assumptions.

------------------------------------------------------------------------

# PART II --- PROJECT ISLAND

## 12. Pitch and scope of the showcase game

Single-player third person 3D action-adventure, 10--15 min, mysterious island. Explore, collect three crystals, activate three shrines, open a temple, then defeat the guardian. A project that is fully editable and exportable with the same tools as any other game. Inspired by the readability of cel-shaded adventures, without copying protected characters, assets or universes. Original art direction, original assets or assets under documented compatible licenses.

Strict scope: an island of about 250 x 250 m (smaller walkable area), a separate temple scene if the transition is validated, one character, two enemy variants from the same rig, one simple boss, three puzzles, one NPC, one menu, one victory screen. No crafting, grid inventory, branching dialogue, massive open world, swimming, multiplayer, or mandatory day cycle.

## 13. Art direction and asset production

Modern cel-shaded look, rounded and readable shapes, warm palettes, sharp silhouettes, simple textures, turquoise water, green vegetation, cream stone and cyan crystals. Late afternoon sun lighting, blue-violet shadows. No photorealism. Avoid visual noise; one accent color per zone. Close camera, readable horizon. Minimalist UI with hearts/HP and a 0/3 counter. Procedural assets generated outside the runtime or through a fixed-seed generation tool, exported as editable GLB/scene/prefab. Do not generate a whole level every frame or hide a scene coded in Rust behind an empty file.

  ------------------------------------------------------------------------------------------------------------
  Asset                               Quantity / indicative budget
  ----------------------------------- ------------------------------------------------------------------------
  Character                           1, 5--12k triangles, simple rig

  Enemy                               1 mesh + color variant, 2--5k triangles

  Boss                                1, 5--12k triangles

  Trees                               3 variants, 300--1500 triangles, instancing

  Rocks                               4 variants, 100--600 triangles

  Grass                               a few instanced tufts, alpha cutout

  Houses                              2--3 modules, distinct doors and windows

  Ruins                               8 reusable modules

  Objects                             crate, plate, crystal, altar, door, sign

  Terrain                             chunked mesh, simplified collisions

  Textures                            512/1024 atlas; 2048 in exceptional cases

  Audio                               music loop, wind, sea, footsteps, attack, hit, crystal, door, victory
  ------------------------------------------------------------------------------------------------------------

Use placeholder primitives first; replace them progressively with original assets. Each imported asset has a source/license. Shared materials, not a unique instance per blade of grass. Budgets to measure, not arbitrary blocking caps.

## 14. Level design

``` text
                 NORTH
            [TEMPLE / BOSS]
                   |
    [RUINS S3] --- crossroads --- [VILLAGE S2]
                   |
             [FOREST S1]
                   |
              [BEACH]
                 SOUTH
```

Short distances, visually guided paths, temple visible from some areas. Island boundary made of non-navigable water and cliffs; fall -\> respawn at checkpoint. No invisible wall in the middle of the path. Each zone can be visited in any order after the tutorial.

  ------------------------------------------------------------------------------------------------------------------
  Zone                                      Duration Interaction / technology
  --------------------- ---------------------------- ---------------------------------------------------------------
  Beach                                        2 min movement, jump, camera, tutorial sign, first checkpoint

  Forest                                       3 min two enemies, crystal, shadows, instanced vegetation

  Village                                      2 min NPC and pressure plate activated with a physics crate

  Ruins                                        3 min three platforms, jump, crystal, particles

  Temple                                    3--5 min conditional door, boss, transition, victory
  ------------------------------------------------------------------------------------------------------------------

S1: defeat two enemies, then collect the crystal; S2: push a crate onto a plate, open a chest; S3: short platforming section leading to the crystal. Each crystal is tied to a unique shrine; interacting with the altar activates it, with a change of color and sound. The player can collect a crystal even after leaving the zone. Once all three are active, the temple door is unlocked. No puzzle can block the game permanently: crate reset if out of the zone, checkpoint and crystal respawn on a fall.

## 15. Detailed gameplay

  Action                       Starting value
  ---------------------------- ------------------------------------------
  Walk/run                     4.5 / 7 m/s
  Jump                         vertical speed 6 m/s, gravity 18 m/s²
  Health                       100 HP
  Attack                       sword, 25 damage, cooldown 0.55 s
  Attack range                 1.6 m, hitbox in front of the player
  Invulnerability after a hit  0.65 s
  Interaction                  2 m, E key
  Camera                       distance 4.5 m, target height 1.5 m

Inputs: ZQSD/WASD, mouse, Space, Shift, left click, E, Escape. Camera-relative movement, normalized diagonals, jump from the ground only; optional coyote time of 0.1 s. Attack through a hitbox window synchronized with the animation; a target is hit once per swing. Feedback: flash, slight knockback, particle effect, sound; no excessive shake, option to disable it. Death: short fade and respawn, HP restored, already activated shrines kept; clearly define which enemies respawn (those of the current segment). No irreversible loss of progress.

### 15.1 Enemies

Slime / minor guardian: 50 HP, speed 2.5 m/s, detection 8 m and leash 14 m, attack 10 damage, wind-up 0.5 s, cooldown 1.4 s. FSM Idle -\> Chase -\> Windup -\> Attack -\> Recover -\> Chase; Hit/Dead and ReturnHome. Line of sight through raycast, waypoints around predefined obstacles; plan for stuck cases and returning home. Two visual variants, no complex generic AI system.

### 15.2 Boss

Temple guardian: 200 HP, circular arena, phase 1: telegraphed close-range attack and recovery ; phase 2 below 50% HP: area attack telegraphed by a circle on the ground. Damage 20/25, cooldown 2--3 s, vulnerable window 1 s. No new systems outside the engine. The player can restart the fight from the temple entrance. Death triggers an animation, disables hitboxes and shows the victory screen with elapsed time. No attack after death.

### 15.3 UI and progression

Play/Settings/Quit menu, HUD with HP and activated shrines, contextual prompts, Resume/Restart/Quit pause, Replay/Main Menu victory. Settings: volumes, mouse sensitivity, quality, resolution/windowed, camera shake. GameState: Menu, Playing, Paused, Victory; single registry of three shrine IDs (idempotent). Save or in-memory checkpoint for the MVP; if disk saving is implemented, version IDs, checkpoint position and progress, never ECS entities. Temple loads after confirming that its assets are available; loading screen if needed.

## 16. Implementing Project Island with the public SDK

``` text
examples/project-island/
  project.json
  scenes/{Menu,Island,Temple}.scene.json
  prefabs/{Player,Slime,Boss,Crystal,Shrine,Crate,PressurePlate}.prefab.json
  scripts/{GameState,Crystal,Shrine,EnemyAI,BossAI,Door,NPC,HUD,Checkpoint}.ts
  assets/{models,textures,materials,audio}/
  settings/{input,render}.json
  LICENSE-ASSETS.md
```

Every Island script uses only engine.d.ts. Every missing feature is added to the engine as a generic API, documented and tested with a different, minimal project. Events: crystal.collected(id), shrine.activated(id), player.died, boss.defeated, objective.changed. Quest transitions are idempotent. Tests: double crystal collision, repeated activation, death while holding a crystal, return to the temple, boss hit twice per swing, resume from pause, crate reset. The demo is technically sellable, but its content is intended only as a showcase.

## 17. Engine validation matrix through the demo

  ---------------------------------------------------------------------------------------------------------------
  Mechanic                Engine capability                     Acceptance criterion
  ----------------------- ------------------------------------- -------------------------------------------------
  Beach                   camera, input, character controller   10 min of movement with no ground clipping

  Forest                  instancing, toon materials            consistent quality and frame budget

  Crystals                triggers, scripts, audio              exact count, once

  Crate                   rigid body, forces                    plate activates/deactivates correctly

  Village                 UI, interactions                      prompt only within range

  Ruins                   collisions, animation, checkpoint     recoverable fall

  Temple                  scene loading                         no stale runtime references

  Boss                    scripts, animation, particles         complete fight, victory once

  Export                  packaging                             same progress on Mac and Windows

  Editing                 editor                                change speed/color/place an enemy without Rust
  ---------------------------------------------------------------------------------------------------------------

------------------------------------------------------------------------

# PART III --- DELIVERY PLAN

## 18. Milestones and development order

Each milestone ends with a playable build and green tests. Do not start the next milestone if the previous one does not work on the target platform or if a blocker is not documented. Priorities P0 = essential, P1 = after the vertical slice.

### M0 --- Cross-platform spike (P0)

-   [ ] Workspace, toolchain, locked dependencies, Windows/macOS ARM64 CI (suitable runner or real machine).
-   [ ] Bevy window, cube, camera, egui, GLB import, Rapier body, JS script run and interrupted.
-   [ ] Release build on both OSes, ADR on versions and any blockers.

### M1 --- Editor vertical slice (P0)

-   [ ] New/Open, scene JSON, UUID, tree, Transform inspector, primitive creation.
-   [ ] Viewport picking/gizmo, save, undo/redo.
-   [ ] Isolated Play/Stop, minimal runtime export.
-   [ ] Validation: a cube created in the editor is visible in the exported player, scene identical after Stop.

### M2 --- Generic gameplay (P0)

-   [ ] GLB import, standard/toon materials, collisions, ThirdPerson, FollowCamera.
-   [ ] Prefabs, triggers, input actions, Health, Audio, Animator, basic UI.
-   [ ] TS-\>JS, SDK, exposed fields, callbacks, errors and time limits.
-   [ ] Validation: mini scene with player + coin + door produced entirely through the editor, tested on both OSes.

### M3 --- Island graybox (P0)

-   [ ] Simple terrain and four zones, three crystals, puzzles, enemies, boss, victory.
-   [ ] Checkpoints, menu, HUD, placeholder audio.
-   [ ] Full playthrough without developer commands and without any Island Rust code.

### M4 --- Island visuals (P0/P1)

-   [ ] Replacement of visible placeholders, toon, terrain, vegetation, water, lighting, animations, audio.
-   [ ] P1: outlines, advanced wind, richer particles, retro preset, FPS control.
-   [ ] Profiling, reduction of overheads and gameplay polish.

### M5 --- Delivery (P0)

-   [ ] Host export for Mac and Windows, clean machine test, correct folders and licenses.
-   [ ] 10 min tutorial, SDK docs, sample project, screenshots, benchmark report, known limitations.
-   [ ] Novice user test: create a scene, add a controller, place a coin, play, export.

No guaranteed duration: an ambitious project even when relying on Bevy. Estimate after M0/M1; cut P1 before sacrificing core reliability or support for both OSes.

## 19. Tests and quality

CI commands: cargo fmt --all --check ; cargo clippy --workspace --all-targets -- -D warnings (adapt with documented exceptions) ; cargo test --workspace ; cargo build --release for editor/player with the appropriate features. Windowless tests for ECS systems, serialization round-trip, migrations, parenting cycles, inverse commands, prefab refs, path validation, script timeout and events. GPU integration tests on real machines: resize, HiDPI, Metal/DX12 shader compilation, model import, input focus, audio, export. Stress test of 20 Play/Stop and opening 5 projects, memory stabilized after warm-up; full Island scenario test with simulated input or a documented manual tester. Do not confuse a successful build with a validated game. Log anomalies, repro steps and OS.

Definition of Done: code implemented, no fake button, no critical TODO, errors reported, relevant tests, documentation updated, proof that it works, no unexplained measured regression. Unavailable features are hidden or explicitly disabled, never faked.

## 20. Operational instructions for Claude Code

1.  Read this document in full, inspect the existing repository, do not delete pre-existing work.
2.  Create docs/PLAN.md with the M0-M5 tasks, docs/adr/ for decisions, docs/STATUS.md for the checks actually run.
3.  Start with M0 only, then M1. Check the documentation of the chosen versions before writing the integrations. Do not invent Bevy/Rapier/egui APIs.
4.  Deliver small, compilable increments. After each major change, run fmt, check, targeted tests, then a smoke test if a graphical environment is available. Never claim to have tested an inaccessible OS.
5.  If dependencies are incompatible, document it and choose a compatible version; do not change Rust, Bevy or TypeScript without explaining the trade-off, and ask for approval for a major change.
6.  Do not add networking, AI, a custom renderer, multiplayer or advanced editors before M5 is complete. Do not optimize at random: provide a before/after profile.
7.  Use the demo assets as data, not as exceptions in the engine systems. No hard-coded Island object name or path in engine-runtime.
8.  At each milestone, provide: modified files, exact launch command, manual scenario, real test results, available metrics, blockers and next task. If a feature cannot be tested in the environment, say so explicitly.

## 21. Final success criterion

On an Apple Silicon Mac and a Windows PC, a user opens Project Island, plays from the start to victory, stops Play without altering the scene, changes a material, duplicates an enemy, changes the player speed, saves, relaunches and exports their own game without changing Rust. The exported game works offline, independently of the editor. Performance and limitations are documented. This is what proves the promise of the engine, not a long list of features.
