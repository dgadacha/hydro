# Aim Controller

Identifier: `hydro.aim_controller`, version 1. Category: Movement.

Development paused since 2026-12-01, along with the Third Person and Top Down templates ("Coming Soon"): the component remains available and tested.

Turns the object around the vertical axis toward the point it aims at. It moves nothing. It cannot be combined with the First Person Controller, which already turns its character with the view.

## Properties

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Mode | `mode` | Move Direction | Move Direction, Camera Forward or Cursor on Ground |
| Turn Speed | `turnSpeed` | 720° per second | greater than 0 |

## Modes

- **Move Direction** (`moveDirection`): where the object is asked to go. When stopped, it keeps its last direction. This is the mode of the Third Person template.
- **Camera Forward** (`cameraForward`): where the active camera looks, flattened onto the ground.
- **Cursor on Ground** (`cursorGround`): the ground point under the pointer. The pointer ray is intersected with the horizontal plane at the object's height. With no point (pointer captured, outside the view, or ray pointing at the sky), the last direction is kept. This is the mode of the Top Down template.

## In the game

- The object turns along the shortest path, without exceeding its turn speed.
- During Play, the inspector shows "Facing" in degrees: 0 faces -Z, -90 faces +X, 90 faces -X.

## Limitations

- The pointer is not ignored when it is over a UI: the engine has no game UI yet.
- No right-stick aiming: no gamepad support.
- It does not produce a firing direction yet: no weapon exists.
- No actions or events declared.
