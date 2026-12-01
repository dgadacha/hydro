# Character Motor

Identifier: `hydro.character_motor`, version 1. Category: Movement.

Moves an object like a character: it walks on the ground, climbs slopes and steps, is stopped by walls, falls and jumps. It never reads the keyboard: it carries out a movement intent, written by Player Input today and by an AI later. It is the only thing that moves the object.

It requires a Collider (added automatically; a capsule is recommended) and cannot be combined with a Rigid Body: the motor owns the object's physics body.

## Properties

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Speed | `speed` | 5 m/s | 0 or more |
| Sprint Speed | `sprintSpeed` | 8 m/s | 0 or more |
| Acceleration | `acceleration` | 25 m/s² | greater than 0 |
| Gravity | `gravity` | 9.81 m/s² | greater than 0 |
| Jump Speed | `jumpSpeed` | 5 m/s | 0 or more; 0 disables jumping |
| Step Height | `stepHeight` | 0.25 m | 0 or more |
| Slope Limit | `slopeLimit` | 45° | from 0 to 89° |

Jump height is `jumpSpeed² / (2 × gravity)`: 5 m/s gives 1.27 m, 4.43 m/s gives 1 m.

## In the game

- Simulated 60 times per second by the physics engine's character controller. Between two steps, the object is drawn at an interpolated position, so that a camera following it does not stutter on a faster display.
- A diagonal is not faster than a straight line.
- A Jump press stays valid for 0.15 s: it is not lost if it lands between two simulation steps.
- Sensors (colliders marked Sensor) can be passed through.
- During Play, the inspector shows "On Ground" and the speed actually reached, which drops to zero against a wall.

## Limitations

- Keep the object at scale 1 and put the mesh on a child object: a capsule under a non-uniform scale behaves badly.
- The object's origin is the center of its collider, not its feet.
- The step limit is not sharp: between the set height and about 10 cm more, the rounded bottom of a capsule can still get over, especially at an angle.
- No crouching here: it is in the [First Person Controller](first-person-controller.md), which runs on the same motor. No double jump and no moving platforms for now.
- No actions or events declared.
