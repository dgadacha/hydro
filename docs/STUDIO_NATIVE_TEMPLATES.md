> Note of 2026-12-03: the Studio-first reset (`docs/STUDIO_FIRST_RESET.md`) removed the behaviors that encoded the rules of the old demo: Weapon, Contact Damage, Health, Death Action, Wave Director, Purchasable, Collectible and Mover. The Gameplay family of section 6 and the demos of section 12 still name pickups, health, damage, weapons and waves as needs; the engine no longer has components for them. The templates only use kept components and are unchanged.
>
> Note of 2026-12-01: templates are now developed one at a time, each one validated by a real game (see the strategy in `docs/PLAN.md`). Only Empty 3D and First Person are available; Third Person and Top Down are back to "Coming Soon", with nothing deleted. This document remains the reference for what each template must become.

# D2O Studio — Native Game Templates

Version 3 — Replaces v2: Empty 3D is back in the MVP, without a dedicated demo.

## 1. Mission

This document is a specification for Claude Code. D2O Studio is a native SwiftUI/AppKit macOS editor, with a Rust/Bevy/wgpu engine and TypeScript scripting. The engine and the native templates are free and open source. The commercial kits of the future D2O Store are separate.

Goal: **From idea to playable in seconds.** A user creates a project, clicks Play and immediately controls a character when the template includes a player. Three official demos replace SUNBOUND as the MVP showcases. They must start from the public templates, with no engine change specific to them.

## 2. Mandatory audit before implementation

- Read the existing specifications and inspect the repository, dependency versions, scene format, components, inputs, Play/Stop cycle and export.
- Identify what exists, what is missing and the incompatibilities. Do not invent APIs or replace a working architecture without justification.
- Present an incremental plan, the affected files and the tests. Reuse the existing systems.
- The component names below are proposed functional contracts, not APIs that already exist.

## 3. Scope and priorities

| Template | Priority | Usage |
|---|---|---|
| First Person | P0 | FPS, exploration |
| Third Person | P0 | Adventure, TPS action |
| Top Down | P0 | RPG, action, horde |
| Empty 3D | P0 | Blank scene, free creation |
| Platformer | Coming Soon | 3D platformers |
| Isometric | Coming Soon | Strategy, simulation |

Empty 3D, FPS, TPS and Top Down ship in the MVP. Only the three gameplay templates have an official demo. The other cards are visible but disabled, with no fake project and no download. Do not implement their specific systems now. No marketplace, multiplayer or visual script editor in this batch.

## 4. macOS UX — New Project

Native window inspired by the Xcode project picker: Choose a Template title, grid of cards with a real preview of the template, name, description and category. Available cards: Empty 3D, First Person, Third Person, Top Down. Future cards: Coming Soon badge, not selectable, no Continue action possible for them; use a clearly labeled concept preview or an icon. Single selection, keyboard navigation, VoiceOver, visible focus, Retina support and system theme. Cancel and Continue buttons; double-click or Return confirms the selection. Next step: Project Name, Location (Finder picker), Create. Show name, permission or existing-folder errors without overwriting data. Going back is possible without losing the selection.

Style: graphite in dark mode, system SF Pro, SF Symbols, D2O orange accent #FF6633 (replaced on 2026-12-01 by Hydro glacier blue #38BDF8) with sufficient contrast. Consistent previews, without excessive marketing. English interface at first, localizable strings. After creation: open the main scene, frame the level and select the player if present. Play available immediately. No account or network required.

## 5. Template architecture

Templates are data projects, not engine branches. They use exactly the same components, systems, inspectors and public APIs as user projects. No `if template == fps` in the runtime loop. Variations are configurations and compositions of components.

Proposed structure (adapt to the existing format):

```text
Templates/
  third-person/
    template.json
    preview.png
    project/
      project.d2o
      scenes/Main.scene
      assets/
      scripts/
      LICENSES/
```

Manifest: stable identifier, name, description, category, template version, schema version, engine compatibility, path of the preview and of the startup scene, list of licenses. Paths are relative. Distribute the templates in the application resources or through the existing native mechanism.

Creation: validate the manifest and the destination, copy into a neighboring temporary folder, initialize the project metadata and identifiers according to the existing format, preserve internal references, check the assets, then finalize atomically if possible. On failure, clean up only the temporary files created. Never change the original template. Two projects created from the same template must be independent. Do not overwrite an existing project. Engine updates do not replace user scenes; versioned migrations and a backup if needed.

## 6. Generic components

| Family | Functional contracts |
|---|---|
| Core | Transform, hierarchy, activation, stable identifiers |
| Rendering | Mesh Renderer, Material, Light, Camera |
| Physics | Collider, Rigidbody, Trigger, Character Controller |
| Movement | Move, Jump, Sprint, Crouch (as needed) |
| Camera | First Person, Third Person, Top Down |
| Input | Action Map, keyboard/mouse/gamepad bindings |
| World | Spawn Point, Checkpoint, Kill Zone |
| Gameplay | Interactable, Collectible, Health, Damage (needed for the demos, not necessarily for the base scenes) |
| Animation | Animator, idle/walk/run/jump states (if the pipeline is ready) |
| Audio | Audio Source, Audio Listener |

The character controller must use the existing physics system and handle ground, gravity, slopes, obstacles and jumping. Avoid moving a transform directly through colliders. Systems use the appropriate delta time and fixed-step physics simulation. Components expose their parameters in the inspector with units, default values, limits, tooltips and undo/redo. Camera and movement stay decoupled. References are serializable and resolved after loading. Advanced systems (navigation, combat, inventory) do not block the base templates.

## 7. Specifications per template

The following values are starting points to adjust after testing. Convention: meters, seconds, degrees in the UI; respect the engine axes.

### Empty 3D — P0

Minimal scene: one main camera, one directional light and a default environment. No forced ground, character, controller, gameplay script or unnecessary asset. Use the same components and the same scene format as the other templates. Empty 3D is the shared conceptual base of the three gameplay templates, with no runtime dependency between projects.

Validation: create, open, save and export the scene offline; Play shows the camera view without error, even without a player. Add a primitive and change its material from Studio, then check the result in Play. No dedicated official demo.

### Third Person — P0

Scene: 30 × 30 m ground, obstacles, ramp, small platform, respawn zone, light, and a capsule player or original mannequin. Orbital camera with follow and obstacle avoidance. Camera-relative movement, rotation toward the movement direction, walk, sprint, jump, gravity. Initial parameters: walk 4 m/s, sprint 7 m/s, jump height 1.2 m, gravity 9.81 m/s², camera at 4 m, target height 1.5 m, vertical FOV 60°. Limit the pitch and prevent clipping through walls. Respawn on a fall. Animations if available, otherwise a clearly labeled static mannequin. No mandatory combat.

Validation: walk, run, jump, climb the ramp, hit a wall, orbit, fall and respawn. Change the speed in the inspector, then see the result. This template is the starting point of the demo inspired by Super Mario 64.

### First Person — P0

Scene: small graybox arena, walls, open doorways, ramp, low obstacle, test interactive object if the system is available. Capsule with an eye-level camera (1.65 m), yaw/pitch, walk 4 m/s, sprint 7 m/s, jump 1 m, crouch 2 m/s if supported. Check the free space before standing up. Vertical FOV 70°, limited pitch. Mouse capture only in the game, released with Escape or Stop; no permanent capture. 3 m interaction raycast if available. No weapon system needed.

Validation: collisions, view-relative movement, jump, mouse capture/release, interaction if any, and export.

### Top Down — P0

Scene: arena with obstacles and test collectibles if available. Configurable tilted perspective or orthographic camera, smooth follow, movement on a horizontal plane at 5 m/s. Facing toward the cursor through ray/plane intersection; keep the last valid direction if the intersection is impossible. Gamepad: facing through the right stick if available. Do not force automatic fire. Validation: normalized diagonal movement, stable camera, collisions, facing and respawn.

## 8. Input and Play/Stop behavior

Configurable actions: Move, Look, Jump, Sprint, Crouch, Interact, Pause, Select, Zoom, Pan. WASD and ZQSD through alternative bindings or documented physical key positions; arrow keys if relevant. Space jump, Shift sprint, Ctrl/C crouch, E interact, Escape releases the cursor. Gamepad if a backend is available: sticks, south button for jump, triggers/buttons depending on the action. Do not intercept macOS shortcuts outside the game viewport. Handle focus loss, gamepad disconnection and stuck keys.

Play uses a separate runtime instance or an isolated snapshot, depending on the architecture. Stop restores the editing scene, without persisting gameplay mutations. Intentional editor changes follow the existing save rules. Pause and resume must not accumulate an excessive delta. No template asset depends on an absolute path in the repository.

## 9. Assets and licenses

Use primitives or original/redistributable assets. Include the required license notices and attributions. Template code under MIT if compatible with the dependencies; assets under explicit licenses. No third-party commercial asset without redistribution rights. Previews generated from the real scenes. No download on first launch. Keep projects lightweight; share immutable system resources only if standalone export stays guaranteed.

## 10. Boundary with D2O Store

The free templates provide the playable foundations. Paid kits bring content and advanced systems: weapons, AI, inventory, quests, levels, animations, VFX. No essential component may be artificially locked. Provide identifiers and manifests compatible with a future package import, without building payment, DRM or a marketplace now.

## 11. Tests and acceptance criteria

- Creation of each active template from the UI, in an empty folder and offline.
- Open, save, close, reopen: same references and parameters.
- Two independent copies; changing one copy has no effect on the other.
- Clean failure on an inaccessible folder, invalid name, corrupted manifest, existing destination.
- Play/Stop repeated 20 times without an obvious leak, crash or unwanted scene mutation.
- Behavior tests specific to each template; check AZERTY/QWERTY keyboards, mouse and trackpad, gamepad if supported.
- Standalone macOS ARM64 export, launched outside the repository, without network access or the editor.
- Measure creation, Play, FPS and memory on an Apple Silicon reference machine; indicative targets: creation <10 s, Play <1 s, stable 60 FPS on simple scenes at a documented resolution. Publish measurements and gaps; do not claim to reach them without testing.
- Automated tests: manifest validation, serialization, copy, references, input actions and movement logic; manual UI and rendering tests.

## 12. Official demos — D2O Showcase

Templates are neutral starting scenes; the three gameplay templates are immediately playable. Empty 3D stays a minimal scene with no associated demo. The demos are three separate, complete, free, editable and exportable projects, built from these templates. The commercial references below describe the mechanics; they do not grant permission to copy their assets, levels, characters, sounds, logos or trademarks. Use original identities; working titles are provisional and to be validated later.

### 12.1 FPS — DOOM-like (working title: INFERNO)

- Reference: classic DOOM, fast combat, retro 3D atmosphere. One small original map with 3 to 5 rooms, corridors and an exit door.
- Loop: explore, shoot, eliminate enemies, pick up health and ammo, reach the exit. Target duration 2 to 4 minutes.
- One hitscan weapon (configurable fire rate, damage, range and ammo), one enemy type, two pickup types. Enemies with chase and a simple attack, paths suited to the small map; no complex navmesh required.
- HUD: health, ammo, crosshair; victory, death, restart. Impact effects, muzzle flash, original sounds, high-contrast lighting, original retro textures or primitives.
- Out of scope: full arsenal, bosses, networking, multiple levels, complex secrets, exact reproduction of DOOM or its engine.
- Validation: shots hit targets, enemies deal damage, pickups work, the exit triggers victory, restart restores the initial state.
- Studio showcase: room building, object duplication, materials, lighting, colliders, raycast, audio, scripts and HUD. Show a change of fire rate and of a light, followed by Play.

### 12.2 TPS — Super Mario 64-like (working title: STARHOP)

- One small original colorful island or arena of about 30 × 30 m, original character, orbital camera, platforms, ramp, 10 coins and an original final goal.
- Loop: run, jump, explore, collect the coins and reach the goal. Target duration 2 to 3 minutes. No combat required.
- Reused TPS controller; settings for speed, acceleration, jump and camera. One moving platform if the controller supports it; checkpoint and respawn after a fall. Simple idle/run/jump animations if the pipeline is ready; otherwise procedural animation of the original character.
- HUD: coins collected, goal, victory and restart. Colorful low poly art direction, soft shadows, pickup particles.
- Out of scope: open world, multiple levels, complex acrobatic moves, Nintendo characters or levels. The Platformer template stays Coming Soon: the needed capabilities are generic TPS components.
- Validation: course can be completed, camera without major clipping, each coin collected only once, fall and respawn, goal unlocked after collection, restart.
- Studio showcase: platform placement, material editing, controller and camera, triggers, animation and UI. Show moving a platform and tuning the jump live.

### 12.3 Top Down — Zombie horde (working title: ZOMBLAST)

- One compact original arena, tilted camera, character controlled with the keyboard and aimed with the mouse. One zombie type, one weapon, three progressive waves (e.g. 10, 20, 30 enemies), target duration 2 to 3 minutes.
- Loop: move, aim, shoot, avoid the zombies, survive the waves. Spawn outside the player's immediate area, simple chase, contact damage with a delay, health, score and wave counter. Limit simultaneous enemies; avoid unnecessary allocations.
- HUD: health, score, wave; victory after the last wave, defeat at zero health, restart. Simple shooting and death effects, stylized lighting, light original models.
- Out of scope: crafting, building, inventory, skill tree, multiplayer, procedural world, bosses.
- Validation: reliable aiming, shots and damage, spawning and end of wave, victory/defeat, restart without leftover entities. Measure FPS, CPU/GPU time and memory with 30 enemies; separate stress test at 100 if relevant, without making it a performance promise.
- Studio showcase: editing spawn parameters, duplication/prefabs if available, scripts, particles, audio, collisions and profiling. Show changing the number of zombies, then Play.

## 13. Demo integration and learning

Welcome screen: New Project, Open Project, Sample Games. For each demo: real preview, description, associated template, Play (launch), Explore (create an editable copy), Learn (open the creation guide). Adapt these actions to the existing runtime mechanism; do not show an action that does not work. Sample projects are immutable at the source, standalone, offline and shipped with licenses. The guides must make it possible to reproduce the demos from the blank templates.

Claude Code must audit the actual features, then guide the user step by step in Studio: location of commands, objects, components, values, public scripts if needed, expected test. Wait for each step to be validated. The user performs the actions; Claude may propose scripts to type/import through the public workflow. Do not silently generate the scenes or bypass Studio through direct file changes. If a capability is missing, document the blocker, propose a generic improvement and wait for permission before changing the engine. No demo-specific Rust code.

## 14. Implementation plan

1. Audit and inventory of the existing components.
2. Template format, creation service, validation and independent copy.
3. Native New Project window, four active cards and two Coming Soon cards; validate Empty 3D first.
4. Shared controller, input, First Person camera and safe mouse capture.
5. Third Person: orbital camera, movement, jump and respawn.
6. Top Down: tilted camera, movement, cursor facing.
7. Play/Stop, save and standalone export tests, and validation of the four templates.
8. Build INFERNO with the FPS guide; add only the missing generic capabilities after approval.
9. Build STARHOP with the TPS guide.
10. Build ZOMBLAST with the Top Down guide.
11. Integrate Sample Games, guides, licenses and previews, and measure performance.

At each step: build, test, present the changes and the limits. Do not announce a feature as done if it cannot be used from Studio. The old SUNBOUND and Project Island documents are out of scope for this delivery; this specification takes precedence for the MVP templates and demos.

## 15. Definition of Done MVP

- The four active templates can be edited, saved, reopened and exported offline on macOS Apple Silicon. The three gameplay templates are immediately playable; Empty 3D starts in Play without error and without a character.
- The two Coming Soon cards are visible and disabled; no future implementation blocks the MVP.
- The three demos are playable from start to finish, with victory/defeat depending on the game, and restart; no protected asset reused without permission.
- Each demo can be reproduced from its template through Studio and the public API, with a guide and an independent editable copy.
- The tests of section 11 apply to the active templates and to the demos; performance targets are measured and gaps documented.
- No account, network, game-specific Rust code or paid kit required.
