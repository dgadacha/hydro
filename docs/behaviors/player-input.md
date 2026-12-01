# Player Input

Identifier: `hydro.player_input`, version 1. Category: Movement.

Lets the player drive the Character Motor on the same object. It has no settings.

| Action | Keys |
| --- | --- |
| Move forward, back, left, right | W A S D, or the arrow keys |
| Jump | Space |
| Sprint | Shift (left or right) |
| Crouch | C or Control (only the First Person Controller uses it) |
| Use | E (Interactable) |
| Fire | left mouse button (Weapon) |
| Reload | R (Weapon) |

Keys are identified by their position on the keyboard, not by their letter: on a French keyboard they are Z Q S D, with no setting needed.

Movement is relative to the game's active camera: "forward" goes where the camera looks, flattened onto the ground.

## Limitations

- The key table cannot be edited in Studio yet.
- No gamepad.
- The Fire and Interact actions from the reference document will come with the behaviors that use them.
