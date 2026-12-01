# Third Person Camera

Identifier: `hydro.third_person_camera`, version 1. Category: Camera.

Development paused since 2026-12-01, along with the Third Person template ("Coming Soon"): the component remains available and tested.

Orbits a target, from behind, with the mouse. It moves closer rather than passing through a wall. It requires a Camera component on the same object and cannot be combined with First Person Camera or Top Down Camera.

It only places the camera. The character is moved by its Character Motor and turned by an [Aim Controller](aim-controller.md).

## Properties

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Target | `target` | none | required: Play is refused without it |
| Distance | `distance` | 4 m | greater than 0 |
| Height | `height` | 1.5 m | height of the look-at point above the target's feet, like Eye Height on First Person Camera |
| Damping | `damping` | 12 /s | greater than 0; higher values make the camera follow more tightly |
| Collision Radius | `collisionRadius` | 0.2 m | greater than 0 |
| Sensitivity | `sensitivity` | 1 | greater than 0 |
| Look Up Limit | `lookUpLimit` | 30° | from 0 to 89° |
| Look Down Limit | `lookDownLimit` | 70° | from 0 to 89° |

## In the game

- At start, the camera is behind the target, 15° above.
- It requests the pointer: a click in the game captures it, Esc releases it. The mouse does nothing while it is not captured.
- The look-at point catches up with the target with damping: at 4 m/s and 12 /s, the camera lags by 0.33 m.
- Obstacle between the target and the camera: a sphere of the set radius is cast from the look-at point. The camera moves closer immediately and moves back out smoothly when the way is clear. Sensors and the target itself are ignored.
- "Forward" goes where the camera looks, flattened onto the ground: Player Input reads the active camera.

## Limitations

- No automatic recentering behind the character.
- No mouse-wheel zoom, no gamepad.
- No actions or events declared.
