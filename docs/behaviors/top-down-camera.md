# Top Down Camera

Identifier: `hydro.top_down_camera`, version 1. Category: Camera.

Development paused since 2026-12-01, along with the Top Down template ("Coming Soon"): the component remains available and tested.

Looks at a target from above, at a fixed angle, and follows it. The pointer stays free, so it can be used to aim. It requires a Camera component on the same object and cannot be combined with First Person Camera or Third Person Camera.

## Properties

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Target | `target` | none | required: Play is refused without it |
| Height | `height` | 12 m | greater than 0 |
| Tilt | `tilt` | 55° | from 10 to 90°; 90° looks straight down |
| Orthographic | `orthographic` | no | |
| Damping | `damping` | 10 /s | greater than 0 |

## In the game

- The camera looks toward -Z, tilted Tilt degrees below the horizon, at Height above the target. It never rotates.
- It catches up with the target with damping, and returns exactly to its place when the target stops.
- In orthographic mode, the view shows Height meters from top to bottom, and the Camera component's field of view is no longer used.
- It does not request the pointer: a click in the game does not capture it.

## Limitations

- The camera's orientation cannot be set: the top of the screen is always -Z.
- No zoom, no map bounds.
- No actions or events declared.
