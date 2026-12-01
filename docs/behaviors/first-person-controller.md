# First Person Controller

Identifier: `hydro.first_person_controller`, version 1. Category: Movement.

A complete first-person character on a single object: it reads the keyboard and mouse, moves the object with its own capsule and drives the camera it is given. You start from a preset, then tune.

Original specification: `docs/FPS_CONTROLLER_PRESETS.md`. This sheet describes what is actually implemented.

It brings its own capsule, motor and input: it cannot be combined with Collider, Rigid Body, Character Motor, Player Input, Kill Zone or Checkpoint on the same object. The Character Motor, Player Input and First Person Camera components still exist and work as before; they serve characters that are not in first-person view.

## Presets

Tactical, Modern, Arena, Realistic, Retro, and Custom. Modern is the default. All five presets run on the same controller: they are only values.

**Since 2026-12-01, only Modern can be selected.** Tactical, Arena, Realistic and Retro are listed in the menu with the label "Coming Soon" and grayed out; the engine also refuses the command that would select them, and gives the reason. Their values remain in the table: a scene saved with one of them opens, plays and can be edited as before, but **Reset to** cannot return to it. Custom stays what it is: the state after a manual change.

- Selecting a preset writes all its values in a single undo step.
- Changing one of these values by hand switches the menu to Custom; the other values do not change.
- The component's "…" menu offers **Reset to** followed by the name of the starting preset.
- A preset does not touch the selected camera, the sensitivity, the pitch limit or the enabled checkbox.
- Preset values are written only once, in `crates/engine-core/src/first_person.rs`.

These are starting points to refine through play, not measurements of the games they are named after.

## Properties

Outside any section: **Preset**, and **Camera** (required: the camera object that shows what the character sees).

### Movement

| Property | Key | Tactical | Modern | Arena | Realistic | Retro |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Walk Speed (m/s) | `movement.walkSpeed` | 4.5 | 5 | 8 | 2.5 | 8 |
| Sprint | `movement.sprint` | no | yes | no | yes | yes |
| Sprint Speed (m/s) | `movement.sprintSpeed` | 6.75 | 7.5 | 12 | 5.5 | 12 |
| Crouch | `movement.crouch` | yes | yes | yes | yes | no |
| Crouch Speed (m/s) | `movement.crouchSpeed` | 1.8 | 2 | 3 | 1.2 | 3.2 |
| Strafe Multiplier | `movement.strafeMultiplier` | 1 | 0.9 | 1 | 0.75 | 1 |
| Backward Multiplier | `movement.backwardMultiplier` | 1 | 0.8 | 1 | 0.65 | 1 |
| Ground Acceleration (m/s²) | `movement.groundAcceleration` | 45 | 35 | 80 | 15 | 100 |
| Ground Deceleration (m/s²) | `movement.groundDeceleration` | 60 | 45 | 60 | 20 | 100 |
| Air Acceleration (m/s²) | `movement.airAcceleration` | 5 | 8 | 20 | 1 | 0 |

A disabled feature keeps a usable value, for the day it is turned on: this is the case for the sprint speeds of Tactical and Arena and the crouch speed of Retro. These values do not come from the specification.

### Jump & Gravity

| Property | Key | Tactical | Modern | Arena | Realistic | Retro |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Jump | `jump.enabled` | yes | yes | yes | yes | no |
| Gravity (m/s²) | `jump.gravity` | 22 | 20 | 20 | 9.81 | 20 |
| Jump Velocity (m/s) | `jump.velocity` | 5 | 5.5 | 7 | 3 | 5.5 |
| Max Fall Speed (m/s) | `jump.maxFallSpeed` | 50 | 50 | 60 | 55 | 50 |
| Coyote Time (s) | `jump.coyoteTime` | 0 | 0.08 | 0.1 | 0 | 0 |
| Jump Buffer (s) | `jump.buffer` | 0.05 | 0.1 | 0.15 | 0 | 0 |

**Jump Height** and **Jump Duration** are shown read-only: `velocity² / (2 × gravity)` and `2 × velocity / gravity`. Modern: 0.76 m and 0.55 s. Gravity applies even when jumping is disabled.

### Camera

| Property | Key | Tactical | Modern | Arena | Realistic | Retro |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Vertical FOV | `view.fovY` | 60° | 65° | 80° | 60° | 75° |
| FOV Effects | `view.fovEffects` | no | yes | no | yes | no |
| Sprint FOV Boost | `view.sprintFovBoost` | 0° | 8° | 0° | 3° | 0° |
| Camera Height (m) | `view.eyeHeight` | 1.65 | 1.65 | 1.65 | 1.65 | 1.65 |
| Head Bob | `view.headBob` | yes | yes | no | yes | yes |
| Head Bob Amplitude (m) | `view.headBobAmplitude` | 0.01 | 0.025 | 0 | 0.035 | 0.04 |
| Head Bob Frequency (Hz) | `view.headBobFrequency` | 1.8 | 2 | 0 | 1.6 | 2.5 |
| Camera Tilt | `view.tilt` | no | yes | yes | yes | no |
| Tilt Angle | `view.tiltAngle` | 0° | 1.5° | 2° | 0.5° | 0° |
| Landing Dip (m) | `view.landingDip` | 0.02 | 0.05 | 0 | 0.06 | 0 |
| Sensitivity | `sensitivity` | 1 | | | | |
| Pitch Limit | `pitchLimit` | 85° | | | | |

The FOV is vertical. During play it replaces the one on the camera object's Camera component. Sensitivity and Pitch Limit are not part of the presets.

### Collision

| Property | Key | Tactical | Modern | Arena | Realistic | Retro |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Player Height (m) | `collision.height` | 1.8 | 1.8 | 1.8 | 1.8 | 1.8 |
| Capsule Radius (m) | `collision.radius` | 0.3 | 0.3 | 0.3 | 0.3 | 0.3 |
| Crouch Height (m) | `collision.crouchHeight` | 1.2 | 1.1 | 1.1 | 1.2 | 1.1 |
| Step Height (m) | `collision.stepHeight` | 0.3 | 0.35 | 0.4 | 0.25 | 0.4 |
| Max Slope Angle | `collision.slopeLimit` | 45° | 45° | 50° | 35° | 45° |

Player Height is the total height of the capsule, caps included.

### Advanced

| Property | Key | Default |
| --- | --- | --- |
| Movement Model | `movement.model` | Arena for the Arena preset, Standard for the others |
| Air Speed Limit (m/s) | `movement.airSpeedLimit` | twice Walk Speed; only used by the Arena model |
| Auto Bunny Hop | `jump.autoBunnyHop` | yes for Arena |

## In the game

**Keys.** W A S D or the arrow keys, Space to jump, Shift to sprint, C or Control to crouch. They are read by physical position: Z Q S D on a French keyboard.

**Speeds.** The requested direction is normalized to a length of 1, then its sideways part and its backward part are multiplied. It is not lengthened afterwards: a diagonal is never faster than walking forward.

**Standard model.** Velocity moves toward the requested velocity: at the ground acceleration when it increases, at the deceleration when it decreases or reverses, at the air acceleration in the air. With 0 in the air (Retro), horizontal velocity is kept as is until landing.

**Arena model.** On the ground, friction removes what does not go in the requested direction, then velocity is added along that direction. In the air nothing slows the character down, and velocity is only added for the part of the requested direction it does not already have: turning while moving sideways gains speed, up to Air Speed Limit. A velocity already above the limit is kept. The step of a jump counts as "in the air": a bunny hop loses no speed on landing.

**Jump.** A press is held until a simulation step has seen it, then for the buffer duration, and it is used only once. Coyote time does not apply after a jump: no double jump. With Auto Bunny Hop, holding Space jumps again on every landing.

**Gravity.** Applied once per step. The height covered during a step is the average of the velocity before and after: with constant gravity this is exact, so a jump reaches the theoretical height whatever the step. Measured error at 60 Hz: less than 1 cm on height, at most two steps (0.033 s) on duration, because the ground is detected one step after it is touched.

**Crouch.** The capsule gets shorter and its feet stay where they are: the object does not move. Standing up requires room above the head; otherwise the character stays crouched and stands up by itself as soon as there is room. The eyes go down as much as the head.

**Camera effects.** FOV widening when sprinting, walking head bob, tilt when moving sideways, dip on landing. They are only drawn: the capsule never moves with them, and with the same keys the character ends up at exactly the same place, effects on or off.

**Rate.** The simulation runs at 60 Hz whatever the display. Speeds, jump height and jump duration are the same at 30, 60, 120 and 144 frames per second.

During Play, the inspector shows "On Ground", the speed actually reached, and "Crouched".

## Not implemented

- **Stamina, Slide, Fall Damage.** None of the three exists. The specification plans them as separate behaviors.
- **Mouse Smoothing.** "No" for all presets in the specification: no setting.
- **Physics Tick Rate.** 60 Hz for the whole engine. It is not a component setting.
- **Prefabs.** The engine does not have them yet.
- **Gamepad, rebindable keys.** Keyboard and mouse only, fixed key table.
- **Migration.** None: an existing project keeps its Character Motor, which works as before.
- The body mesh does not shrink when the character crouches; in first-person view this only shows in its shadow.

## Choices made where the specification is silent

- **Modern Step Height:** 0.35 m, as in the specification's table.
- **Crouched eye height:** it drops by the difference between Player Height and Crouch Height.
- **Arena Air Speed Limit:** 16 m/s, twice the walk speed. The specification asks for a limit without giving a number.
- **Arena friction:** ground deceleration serves as friction, in m/s², and does not oppose acceleration in the requested direction. Otherwise 80 m/s² of acceleration against 60 of friction would leave only 20.
- **Coyote Time and Jump Buffer** are in seconds, like the rest of the engine, not in milliseconds.
- **Landing dip:** full for a fall at jump speed, proportional below that, played over 0.25 s.

## Limitations

- Keep the object at scale 1 and put the mesh on a child object.
- The object's origin is the center of the standing capsule, not its feet.
- The step limit is not sharp: between the set height and about 10 cm more, the rounded bottom of the capsule can still get over.
- A hand-written scene file with only `"preset": "arena"` does not receive the Arena values: the written values are what count. The inspector menu, on the other hand, writes all of them.
- No actions or events declared.

## Tests

`crates/engine-runtime/src/behaviors/controller_tests.rs` plays each preset in a real physics world, through keyboard messages: walk, sprint and crouch speeds, multipliers and diagonal, accelerations, jump height and duration, disabled jump, coyote time, buffer, a press between two steps at 30, 60, 120 and 144 frames per second, bunny hop, Arena momentum, maximum fall speed, crouching under a low ceiling, steps, slopes, ceiling, camera and effects. `motor.rs` tests the two movement models separately. Presets, undo and the switch to Custom are tested in `engine-core` and, through the real library, in the Swift tests.
