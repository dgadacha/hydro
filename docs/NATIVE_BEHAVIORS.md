> Note of 2026-12-03, which takes precedence over the notes below: the Studio-first reset removed Weapon, Contact Damage, Health, Death Action, Wave Director, Purchasable, Collectible and Mover from the engine, and the Kill mode of the Kill Zone. They encoded the rules of the old demo. What stays, and why, is in `docs/STUDIO_FIRST_RESET.md`. The examples below that use the removed behaviors (the zombie, the links of section 5, the showcase games) predate this.
>
> Note of 2026-12-01: the public identifiers of behaviors are now written `hydro.*` (Hydro is the public name of the engine); the `d2o.*` examples below predate this. The old identifiers are still read.
>
> Note of 2026-12-01: only the behaviors a complete FPS needs are developed, as INFERNO is being built (see the strategy in `docs/PLAN.md`). Those that only serve the templates set aside are on hold.

# D2O Studio --- Native Behaviors

## 1. Vision and scope

Proposed specification for Claude Code. D2O is a Rust/Bevy engine, with a SwiftUI/AppKit macOS editor and a TypeScript gameplay API. Audit the repository before choosing the versions, the FFI interfaces and the physics integrations. The API names below are proposals, not existing APIs.

Goal: create a character, an enemy, a door, a pickup or a moving platform by assembling behaviors in the inspector. No code required for standard cases. Behaviors are free, MIT, usable offline and available in the exported runtime. Commercial kits may assemble these building blocks without reserving engine capabilities for paying customers.

MVP: Empty 3D, FPS, TPS and Top Down. Platformer and Isometric stay Coming Soon. The three showcase games are INFERNO (DOOM-like), STARHOP (Mario 64-like) and ZOMBLAST (zombie horde). No system specific to these games in the engine core.

## 2. Conceptual model

-   GameObject: stable UUID identity, name, hierarchy, active state and transform.
-   Component: data or core capability (Transform, Collider, Mesh Renderer, Audio Source).
-   Native Behavior: configurable gameplay component, run by generic Rust systems.
-   Script Behavior: custom TypeScript behavior, subject to the same lifecycle and reference conventions.
-   Prefab: reusable assembly of objects, components and behaviors, with explicit overrides.

Do not create one Rust class per enemy type or a Player/Zombie/Boss hierarchy. Use ECS composition. An object can have Health without being a character. A projectile can damage a destructible object or an enemy without knowing its type.

## 3. Experience in Studio

Select an object → Add Component → search for a behavior → add → configure → Play. Menu with Movement, Camera, Combat, AI, Interaction, World, Audio, Rendering, UI categories. Search by name and synonyms, short description, dependencies, favorites and recently used.

Each inspector card shows name, activation, properties, units, default values, contextual help, and a Reset/Copy/Paste/Remove menu. References to objects and prefabs accept drag-and-drop and a filtered picker. Numeric fields accept direct input and dragging, with validation. Events have a simple link editor.

Missing dependencies are reported before Play: offer to add the required components, with confirmation and a single Undo. Never overwrite an existing configuration. Disabling a behavior must stop its effects and clean up its subscriptions. Errors appear in the inspector and the console with the object name and a corrective action. Multi-selection: show common properties and mixed values. All editing changes go through the Undo/Redo command system.

Zombie example: Character Motor, Health, Follow Target, Contact Damage, Animator (optional), Death Action. Create a prefab from this object, then assign it to a Spawner. No script required for a direct chase in an open arena.

## 4. Catalog and parameters

The following values are proposed defaults, to adjust during dogfooding. Distances in meters, times in seconds, angles displayed in degrees, speeds in m/s. Inputs use remappable actions, not hard-coded keys.

### P0 --- Foundations and controllers

  -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
  Component               Main properties                                                                                     Contract
  ----------------------- --------------------------------------------------------------------------------------------------- ---------------------------------------------------------------------------------
  Character Motor         speed=5, acceleration=25, gravity=9.81, jumpSpeed=5, stepHeight=0.25, slopeLimit=45°                Movement via physics controller, grounded, collision, jump; capsule required

  Player Input            move, look, jump, sprint, fire, interact                                                            Converts actions into intents; no keyboard reads in the physics engine

  First Person Camera     sensitivity=1, eyeHeight=1.65, FOV=75°, pitchLimit=85°                                              Mouse rotation, cursor capture/release, no roll

  Third Person Camera     target, distance=4, height=1.5, damping=12, collisionRadius=0.2                                     Orbit, camera obstruction, optional recentering

  Top Down Camera         target, height=12, tilt=55°, orthographic=false, damping=10                                         Follow and screen-to-ground projection for aiming

  Aim Controller          mode=CameraForward/CursorGround/MoveDirection, turnSpeed=720°/s                                     Produces the aim direction; ignores the cursor over the UI

  Health                  max=100, initial=100, invulnerability=0                                                             Clamp, damage/heal, single death event

  Weapon                  mode=Hitscan/Projectile, damage=25, rate=4/s, range=50, magazine=12, reload=1.2, projectilePrefab   Cooldown, ammo, reload, collision filter, events

  Projectile              speed=20, lifetime=3, damage=10, collisionMask                                                      Single impact by default, destruction or return to the pool

  Follow Target           target, speed=3, stopDistance=0.8, detectionRadius=30                                               Direct chase, movement intent, missing target handled

  Contact Damage          damage=10, interval=1, targetMask                                                                   Cooldown per target, no damage every frame

  Collectible             kind, amount=1, consume=true, targetMask                                                            Single trigger, attribution and event

  Interactable            prompt, range=2, mode=Press/Trigger                                                                 Range and action validation, interaction event

  Spawner                 prefab, interval=1, maxAlive=30, totalLimit, spawnPoints, seed                                      Strict limits, stop, count of living entities

  Death Action            mode=Disable/Destroy/Respawn, delay=0                                                               Reaction to death, cleanup and notification

  Score                   initial=0                                                                                           Add, reset, notify; bounded integer

  Timer                   duration=60, mode=Countdown/Elapsed, autoStart                                                      Start/Stop/Reset, single finished event

  Checkpoint              spawnTransform, targetMask                                                                          Stores the respawn point

  Kill Zone               targetMask                                                                                          Death or respawn depending on configuration

  Moving Platform         points, speed=2, loop=PingPong, wait=0                                                              Kinematic physics movement and carrying of the character
  -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

Required foundations: Transform, Collider, Rigidbody, Trigger, Mesh Renderer, Camera, Light, Audio Source, Animator, UI Text and Button. Reuse the existing implementations. A simple Animator and simple audio are required for polished demos, but prototypes must work without animated assets or sounds.

### P1 --- Generic enrichment

Door (angle/distance, duration, locked), Loot On Death (prefab, chance, seed), Wave Director (list of waves, delays, limits), Patrol (waypoints, speed), NavMesh Agent (destination, radius, repathInterval), Inventory (slots, stack limits), Auto Fire (target filter, radius), Billboard, Lifetime, Object Pool, Camera Shake, Audio On Event, Particle On Event, HUD Binding, Scene Transition.

For ZOMBLAST, promote Wave Director to P0 if the three waves cannot be configured with Spawner, Timer and events. For INFERNO, promote Door if a door is needed. For STARHOP, promote only the features that are actually required. No complex navigation, behavior tree, RPG inventory or general-purpose visual scripting in the MVP.

## 5. Composition and events

A small event → action link system is enough for the MVP. It is not a complete visual language. Example: Collectible.OnCollected → Score.Add(1); Health.OnDied → DeathAction.Execute; Timer.OnFinished → Spawner.Stop; Score.OnChanged → HUD.Refresh; Interactable.OnInteract → Door.Toggle.

Each link stores the source UUID, a stable event identifier, the target UUID, an action identifier and typed parameters. Check type compatibility at edit time and at load time. Allow several subscribers. The available actions are declared by the registry, not by arbitrary reflection on Rust. Deleted references stay visible as invalid. Use a bounded event queue, detect cycles and excessive cascades, log without blocking the engine. Gameplay events must not directly modify ECS collections while they are being iterated.

Contracts: DamageRequest contains target, optional source, amount, category; DamageApplied contains the effective amount; Died is emitted only once per life; Collected only once per activation; Spawned and Despawned make it possible to count enemies. Explicitly define the order of events and the behavior when the target is destroyed.

## 6. Rust / Bevy architecture

Organize by domain (movement, camera, combat, interaction, spawning, world, events), following the actual structure of the repository. Separate serializable data, transient runtime state, ECS systems and the inspector schema. Use the existing Bevy plugins and schedules. Avoid an individual callback per entity if an ECS query is enough.

Conceptual pipeline: input → player/AI intents → fixed-step physics simulation → contacts → gameplay resolution → deferred events → animation/camera/UI. Check the exact order against the current physics integration. Interpolate rendering if needed. A single owner of physical movement: Character Motor receives intents; Follow Target and Player Input do not modify Transform directly. Explicitly arbitrate competing sources or forbid them. Cameras follow after the simulation.

Behavior registry: stable identifier (e.g. d2o.health), schema version, category, description, typed properties, defaults, bounds, dependencies, incompatibilities, events and actions, instantiation and migration function. Single source on the Rust side to avoid Swift/Rust divergence. Systems use native ECS types, not dynamic dictionaries in critical loops.

FFI bridge: expose metadata snapshots and typed commands (list/add/remove/set property/bind event), with structured results. Do not share unsafe ECS pointers with Swift. Define buffer ownership, release, UI main thread, command queue and synchronization. Batch updates; do not query every property on every frame.

## 7. Serialization and Play/Stop

Example of a conceptual format, to adapt to the existing format:

``` json
{
  "id": "uuid-zombie",
  "name": "Zombie",
  "behaviors": [
    {"type": "d2o.health", "version": 1, "enabled": true, "properties": {"max": 100, "initial": 100}},
    {"type": "d2o.follow_target", "version": 1, "enabled": true, "properties": {"target": "uuid-player", "speed": 3}}
  ]
}
```

Do not serialize ECS handles, pointers, temporary cooldowns or runtime subscriptions in the scene. Resolve UUIDs and asset references at load time, including remapping on duplication and prefab instantiation. Preserve unknown data and report unavailable components; versioned and tested migrations. Atomic writes and crash recovery.

Play instantiates an isolated runtime world from the editing scene. Stop destroys this world, restores the scene without gameplay changes, and releases audio, input, timers, scripts and temporary resources. Runtime changes are persisted only through a later explicit action. Export the same runtime and the same behaviors with no dependency on Studio.

## 8. TypeScript and extensibility

Expose native behaviors through a typed API generated from the registry or a shared schema source. Illustrative example:

``` typescript
const health = entity.get(Health);
health?.damage(10);
```

Provide validated read/write, deferred add/remove, events, stable references, understandable errors, automatic unsubscription on destruction. Scripts do not bypass collision or Health rules. Custom scripts can expose their properties in the inspector. The chosen JS runtime must be validated by benchmark and audit; do not assume QuickJS is already integrated. Avoid one FFI/JS call per enemy per frame for bulk operations. Project scripts are potentially untrusted code: document permissions and limit system access by default.

## 9. Validation through the three showcase games

### INFERNO --- FPS

Create First Person → room with colliders → hitscan Weapon → enemy prefab with Health, Follow Target, Contact Damage, Death Action → Spawner or placed enemies → health/ammo pickups → exit trigger. Health/ammo HUD, victory/defeat, Restart. One small map, original assets. Test obstacles, reload, damage and export. No specific retro rendering engine needed.

### STARHOP --- TPS

Create Third Person → simple terrain → static and moving platforms → Collectible coins → Score → Checkpoint → Kill Zone → final goal conditioned on the number of coins. For the condition, provide a generic score threshold action or a small documented TypeScript script. Test obstructed camera, carrying on platforms, respawn and victory. No reproduction of Nintendo assets.

### ZOMBLAST --- Top Down

Create Top Down → Aim Controller toward the cursor → Weapon → zombie prefab → Spawner → three waves through Wave Director or simple links → Score and HUD → victory/defeat and Restart. Start in an open arena, without NavMesh. Test several zombies in contact, spawn limits, cleanup and performance. No special zombie system in the engine.

Templates stay neutral bases: controller, camera, test scene and input. The demos are separate, fully editable projects. Empty 3D contains no gameplay behavior.

## 10. Tests and performance

Unit tests: Health clamp, single death, cooldown, reload, timer, score, migration, property validation. ECS tests: chase without a target, filtered collisions, projectile destroyed only once, capped spawning, platform and respawn, enable/disable. Integration tests: scene/prefab round-trip, duplication and remapping, Undo/Redo, repeated Play/Stop, standalone export, invalid links, target deletion, event cycle. UI tests: adding a behavior, missing dependency, drag/drop, multi-selection, keyboard editing and accessibility.

Benchmark on a Mac M3 Pro: release build, documented resolution and settings, 100/500/1000 simple enemies, measure CPU/GPU, p50/p95/p99 frame time, memory and simulation cost. Separate rendering, physics and AI. Exploratory target: 60 FPS at 1080p with 500 simple enemies, to be confirmed; no promise before measurement. Use batched queries, culling, pooling if justified, suitable AI update rate, avoid per-frame allocations. Do not sacrifice collision correctness for a marketing figure.

Proposed UX criteria: add Health in less than 10 s, create a working enemy in less than 2 min, configure a horde in less than 5 min after creating the prefab, Play in less than 1 s on a small scene. Test with external users, without assistance.

## 11. Implementation roadmap

1.  Audit: inventory of components, physics, input, serialization, inspector, FFI, scripts, runtime/export. Identify what is reusable. Present the plan and the risks before any change.
2.  Registry and inspector: implement a vertical slice of Health, validation, Undo/Redo, persistence, Play/Stop and export.
3.  Controllers and cameras: validate the four templates, including Empty 3D without gameplay.
4.  Combat and interactions: Health, Weapon, Projectile, Contact Damage, Collectible, Interactable, events.
5.  AI and spawning: Follow Target, Spawner, Death Action, score and timer. Validate a test arena.
6.  World and UI: checkpoints, kill zones, moving platforms, HUD bindings, restart; promote only the P1 items that are needed.
7.  Dogfooding: guide the user through the three demos, one action at a time. Each blocker becomes a generic ticket, not a workaround.
8.  Stabilization: tests, benchmarks, documentation of each behavior, examples, export and user feedback.

## 12. Definition of Done

A behavior is done only if its schema is documented and it is configurable in Studio, serializable, compatible with Undo/Redo and Play/Stop, tested in the exported runtime, and has consistent defaults, useful diagnostics and a documented script API when scripting is available. No fake button, no hidden system reserved for the demos. Performance is measured and limits are documented.

## 13. Final instructions for Claude Code

Read this document and the Native Templates v3 specifications. In case of conflict, report the conflict before changing the repository. Do not reimplement existing features. Present an existing/missing/incomplete matrix and a plan in testable increments. Ask for approval before implementation. During the game creation sessions, act as a trainer: the user operates Studio; do not edit the scenes in their place; ask for permission before each engine improvement. Prioritize real workflows over the number of components.
