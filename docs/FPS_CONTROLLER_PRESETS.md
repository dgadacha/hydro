> Note of 2026-12-01: only the Modern preset is available for now. Tactical, Arena, Realistic and Retro stay in the menu marked "Coming Soon" and cannot be selected; their values stay in the engine, and a scene that already uses one keeps working. See the strategy in `docs/PLAN.md`.

# D2O Engine — First Person Controller

## Goal
Implement five native FPS movement presets in D2O Studio: Tactical, Modern, Arena, Realistic and Retro, plus a Custom mode. Modern is the default preset. They all use the same configurable controller, with no game-specific logic. The values are starting points to validate in playtests, not exact measurements of the reference games.

Convention: 1 unit = 1 meter, Y axis up, time in seconds, angles in degrees. Accelerations and gravity are expressed in m/s². The symbol — means the feature is disabled, not that a zero speed is forced on the character.

## 1. Movement

| Parameter | Tactical | Modern | Arena | Realistic | Retro |
|---|---:|---:|---:|---:|---:|
| Walk Speed (m/s) | 4.5 | 5 | 8 | 2.5 | 8 |
| Sprint Speed (m/s) | — | 7.5 | — | 5.5 | 12 |
| Crouch Speed (m/s) | 1.8 | 2 | 3 | 1.2 | — |
| Strafe Multiplier | 1 | 0.9 | 1 | 0.75 | 1 |
| Backward Multiplier | 1 | 0.8 | 1 | 0.65 | 1 |
| Ground Acceleration (m/s²) | 45 | 35 | 80 | 15 | 100 |
| Ground Deceleration (m/s²) | 60 | 45 | 60 | 20 | 100 |
| Air Acceleration (m/s²) | 5 | 8 | 20 | 1 | 0 |

## 2. Jump and gravity

| Parameter | Tactical | Modern | Arena | Realistic | Retro |
|---|---:|---:|---:|---:|---:|
| Gravity (m/s²) | 22 | 20 | 20 | 9.81 | 20 |
| Jump Velocity (m/s) | 5 | 5.5 | 7 | 3 | — |
| Jump Height (m) | 0.57 | 0.76 | 1.23 | 0.46 | — |
| Jump Duration (s) | 0.45 | 0.55 | 0.70 | 0.61 | — |
| Max Fall Speed (m/s) | 50 | 50 | 60 | 55 | 50 |
| Coyote Time (ms) | 0 | 80 | 100 | 0 | — |
| Jump Buffer (ms) | 50 | 100 | 150 | 0 | — |
| Auto Bunny Hop | No | No | Yes | No | No |

Theoretical height = v² / (2g). Theoretical duration = 2v/g, for a landing at the starting height. These values are derived, not independent parameters. Physics discretization can slightly change the results.

## 3. Camera

| Parameter | Tactical | Modern | Arena | Realistic | Retro |
|---|---:|---:|---:|---:|---:|
| Vertical FOV | 60° | 65° | 80° | 60° | 75° |
| Sprint FOV Boost | 0° | 8° | 0° | 3° | 0° |
| Camera Height (m) | 1.65 | 1.65 | 1.65 | 1.65 | 1.65 |
| Head Bob Amplitude (m) | 0.01 | 0.025 | 0 | 0.035 | 0.04 |
| Head Bob Frequency (Hz) | 1.8 | 2 | 0 | 1.6 | 2.5 |
| Camera Tilt | 0° | 1.5° | 2° | 0.5° | 0° |
| Landing Dip (m) | 0.02 | 0.05 | 0 | 0.06 | 0 |
| Mouse Smoothing | No | No | No | No | No |

Provide options to disable head bob, tilt and FOV changes. Visual effects must not move the collider. The FOV is vertical; do not confuse it with the horizontal FOV.

## 4. Collisions

| Parameter | Tactical | Modern | Arena | Realistic | Retro |
|---|---:|---:|---:|---:|---:|
| Player Height (m) | 1.80 | 1.80 | 1.80 | 1.80 | 1.80 |
| Capsule Radius (m) | 0.30 | 0.30 | 0.30 | 0.30 | 0.30 |
| Crouch Height (m) | 1.20 | 1.10 | 1.10 | 1.20 | — |
| Step Height (m) | 0.30 | 0.35 | 0.40 | 0.25 | 0.40 |
| Max Slope Angle | 45° | 45° | 50° | 35° | 45° |
| Physics Tick Rate (Hz) | 60 | 60 | 60 | 60 | 60 |

Player Height is the total height of the capsule. For Rapier, the half-height of the central segment is height / 2 - radius. Keep the feet at the same level when the stance changes; check the clearance above the head before standing up.

## 5. Mechanics

| Mechanic | Tactical | Modern | Arena | Realistic | Retro |
|---|---|---|---|---|---|
| Sprint | No | Yes | No | Yes | Yes |
| Crouch | Yes | Yes | Yes | Yes | No |
| Jump | Yes | Yes | Yes | Yes | No |
| Air Strafe | Limited | Limited | Advanced | Minimal | No |
| Bunny Hop | No | No | Yes | No | No |
| Stamina | No | No | No | Yes | No |
| Fall Damage | Yes | Optional | Optional | Yes | No |
| Slide | No | Optional | No | No | No |
| Auto Step | Yes | Yes | Yes | Yes | Yes |

Feel references: Tactical (Counter-Strike, Valorant), Modern (Call of Duty), Arena (Quake, Unreal Tournament), Realistic (Arma, Squad), Retro (DOOM, Wolfenstein 3D). Stamina, slide and fall damage can be separate behaviors; do not introduce a mandatory dependency on a health system.

## 6. Architecture and implementation

- Audit the controller, the ECS components, the Rust/editor bindings and the existing conventions before changing the code. Do not invent APIs.
- Define a shared serializable configuration and a preset table. Keep the enable booleans separate from the numeric values.
- Normalize diagonal input, then apply the strafe/backward multipliers. Do not renormalize after these multipliers.
- Use a fixed physics step and apply acceleration as a function of dt. Decouple rendering and simulation.
- With a Rapier kinematic controller, integrate gravity only once, compute the desired movement, then resolve collisions. Use the collision result to determine the grounded state and cancel vertical velocity against the ceiling or the ground depending on the contact direction.
- Trigger the jump on the rising edge, except for auto bunny hop. Consume the buffer only once; prevent unintended double jumps during coyote time.
- For Arena, provide acceleration by directional projection, ground friction and momentum conservation in the air. A simple interpolation toward the target speed does not reproduce Quake movement. Define and test a configurable air speed limit.
- For Retro, keep gravity even if jumping is disabled. Zero air acceleration must not instantly remove horizontal velocity.
- Do not tie the controller to a particular render rate. Preserve the existing keyboard/mouse bindings.

### Rust pseudocode (to adapt to the existing APIs)

```rust
if grounded && vertical_velocity < 0.0 {
    vertical_velocity = 0.0;
}
if jump_enabled && can_jump && consume_jump_request() {
    vertical_velocity = jump_velocity;
}
vertical_velocity = (vertical_velocity - gravity * dt).max(-max_fall_speed);
// Compute the horizontal movement according to the chosen model.
// Resolve the movement with the collision controller.
// Update grounded and the velocities after resolution.
```

## 7. D2O Studio inspector

Component: First Person Controller.

- Preset menu: Tactical, Modern, Arena, Realistic, Retro, Custom.
- Sections: Movement, Jump & Gravity, Camera, Collision, Advanced.
- Display units, tooltips, and the derived jump height/duration values as read-only.
- Selecting a preset applies its values in a single undo/redo operation. Changing a property switches to Custom without losing the other settings.
- Visually disable the fields of inactive features, without preventing their configuration after they are re-enabled.
- Add Reset to Preset, serialization, prefab support and saving of custom values.
- Modern is the default for new FPS projects; do not overwrite existing controllers during a migration.

## 8. Validation

Create a generic test scene: flat ground, measured corridor, staircase, slopes, low ceiling and raised platform.

- Check the steady-state speeds and the absence of a diagonal bonus.
- Measure jump height and duration on flat ground; document the deviations caused by the physics step.
- Check sprint, crouch, jump and the disabling of each feature.
- Test coyote time, jump buffer, auto bunny hop and Arena momentum conservation.
- Test collisions, ceiling, stairs, slopes, falling and stance changes.
- Compare the behavior at 30, 60, 120 and 144 render FPS, with a fixed simulation at 60 Hz.
- Check save/reload, undo/redo, Play/Stop and runtime export.
- Test the camera effects disabled, and check that these effects do not move the collider.

## 9. Instructions for Claude Code

Start with an audit of the actual code. Present the affected files, the gaps with this specification and an implementation plan before coding. Wait for the plan to be approved. Reuse the existing architecture and avoid unnecessary refactorings. Implement the presets, the inspector and the tests step by step. Report features that are not available yet instead of faking their behavior. The values in this specification are game design assumptions to refine after testing, in particular the Arena model and the stamina, slide and fall damage parameters, which remain to be defined if these behaviors are implemented.
