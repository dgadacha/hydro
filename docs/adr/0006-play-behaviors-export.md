# ADR 0006 — Play mode, native behaviors and export

Date: 2026-11-30. Status: accepted. First increment (B1) of the plan in `docs/NATIVE_BEHAVIORS.md`.

## Play: a separate world in the same process

Play creates a second Bevy application from a copy of the scene as it is, saved or not, with the simulation and the behaviors. The viewport is handed to it: the editing world lets go of the surface, the game world takes it. Stop destroys the game world and gives the viewport back.

- The editing world is never touched by the game. Stop therefore has nothing to restore.
- During the game, only the displayed world advances; the editing world is idle.
- Editing commands, undo and redo are refused with a message while the game is running.
- Play is refused, without changing anything, if the scene has no active camera.
- Pause freezes the game's virtual time; the frame keeps being drawn. Resuming does not replay the time spent paused.

This was a trial, with a planned fallback (closing the editing session during Play). The trial succeeded: 20 Play/Stop cycles with the viewport without error, memory stable from one cycle to the next, Play in 250 to 310 ms. Cost: the game world adds around 100 to 200 MB while it runs, since two worlds and two graphics devices coexist. The fallback is not implemented.

## Behaviors: components like any other

- A behavior is a component in the object's `components` table. No separate `behaviors` list: the existing format, commands, inspector and save serve as they are. Consequence: only one instance of a behavior per object.
- **Enabling.** The reserved key `enabled` in a component's data. `false`: the behavior keeps its settings and does not exist in the game. Absent: enabled.
- **Registry.** The `engine-core` catalog now carries, for each component: stable identifier (`d2o.health`), version, whether it is a behavior, search synonyms, displayable game values, events and actions with their parameters. It is the only source; Studio receives it as JSON (catalog version 2).
- **Data and state kept apart.** `HealthData` (serializable, in `engine-core`) describes the settings. `Health` (ECS component, in `engine-runtime/src/behaviors`) carries the game state: current health, remaining invulnerability, death. None of this state is written to the scene.
- **Nobody changes health directly.** Other behaviors send `DamageRequest`, `HealRequest` or `ReviveRequest`. A single system applies them, at the fixed step, in the order received, and announces what actually happened: `DamageApplied`, `Healed`, `Died`. `Died` fires once per life.
- **Live values.** `d2o_play_values_json` returns, per object, the position and the state of the behaviors. Studio reads it four times per second during Play and the inspector shows current health.

Health's events and actions are declared in the registry, but nothing in Studio can link them yet: that is the purpose of B3.

## Export

`Export Game…` assembles a standalone application:

```text
Game.app/Contents/
  Info.plist
  MacOS/<name>           the runtime (player binary)
  Resources/project/     project.json, scenes, assets, licenses
```

- The runtime is the `player` binary, embedded in Studio (`Contents/Resources/Runtime/player`). Launched without arguments, it plays the project stored next to it. No Studio or editor code in the game.
- Export reads the project files: Studio offers to save first.
- The application is assembled next to the destination, then moved. An existing destination is replaced only if it is a game exported by Studio.
- Ad hoc signing: the game runs on this Mac. No Developer ID, no notarization.
- Only a Studio built in release embeds the runtime; a debug build says it cannot export.

## ABI version 4

`d2o_play_start`, `d2o_play_stop`, `d2o_play_set_paused`, `d2o_play_values_json`, and the play state in `D2OEditorState`.

## Consequences

- `D2O Studio.app` grows from 76 to 134 MiB: the runtime weighs 53. The 100 MB target is exceeded.
- An empty exported game weighs 53 MiB, for an "ambitious" target of 30 MB.

## Update of 2026-11-30 — game input and first controller (B2a)

- **A single input path.** Behaviors read Bevy's input resources. In an exported game the window fills them; in Studio, the ABI (version 5) writes the same keyboard and mouse messages into them; the tests do the same.
- **Keys by position.** Studio sends the macOS physical key code. W A S D and Z Q S D are the same codes. Shift and Control arrive through modifier changes, not through key events; repeats are not sent.
- **Pointer capture.** A behavior requests it (the first-person camera), the host grants it. In Studio: a click in the viewport during Play. Released by Escape, Stop, Pause, loss of focus, switching applications, closing, engine error. As long as it is not granted, the mouse does not turn the view.
- **Intent, not movement.** Player Input writes an intent (direction, sprint, jump). Character Motor is the only one that moves the object, through Rapier's character controller, at the fixed step. An AI will write the same intent.
- **Frame and fixed step.** The intent is read before the frame's simulation steps; a jump stays valid for 0.15 s so it is not lost between two steps; between two steps the object is drawn at an intermediate position, reset to the exact position before each step. Checked from 20 to 240 frames per second: same jump height, same speed, same final position.
- **The motor keeps the requested velocity against an obstacle.** Reducing it to the velocity reached prevented stepping over the edge of a step. The displayed speed is the one actually reached.
- **Object references.** New property type in the catalog. A reference internal to a duplicated group follows the copy. A deleted target does not make the scene invalid: the inspector shows it as missing and Play is refused with a message.
- **Conflicts.** The catalog declares components that cannot coexist (Character Motor and Rigid Body); adding one is refused with the steps to follow.
- **No downward push on the ground.** Staying on the ground on slopes and steps is left to the controller (`snap_to_ground`). An extra push made it lose a movement step from time to time.
