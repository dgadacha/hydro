# First Person Camera

Identifier: `hydro.first_person_camera`, version 1. Category: Camera. Goes on an object that has a Camera.

Places the camera at a target's eyes and turns it with the mouse. The target turns with the view: "forward" is always where the player looks.

## Properties

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Target | `target` | none | required: the followed object, usually the player |
| Eye Height | `eyeHeight` | 1.65 m | eye height above the target's feet |
| Sensitivity | `sensitivity` | 1 | greater than 0 |
| Pitch Limit | `pitchLimit` | 85° | from 0 to 89° |

The field of view is set on the Camera component.

The target's feet are taken to be half its Collider's height below its origin.

## In the game

- The camera requests the pointer. In Studio, a click in the viewport captures it; Esc, Stop, Pause or switching windows releases it. In an exported game, Esc releases it and a click captures it again.
- While the pointer is not captured, the mouse does not turn the view.
- No roll.

## Before Play

Play is refused, with a message, if the target is not set or has been deleted.
