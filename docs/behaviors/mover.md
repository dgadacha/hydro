# Mover

Identifier: `hydro.mover`, version 1. Category: World.

Moves its object by an offset and back, smoothly: a door that slides open, a bridge that comes down, a hidden wall. It is asked by [links](links.md).

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Offset | `offset` | 0, 4, 0 m | where the object goes when opened, from where it starts, in the space of its parent |
| Duration | `duration` | 1 s | greater than 0 |

- **Actions:** Open (go to the offset), Close (go back), Toggle (open if closed or closing, close otherwise). Asking for where it already is or goes does nothing.
- **Events:** On Opened and On Closed, once each time it arrives.
- A move starts and ends slowly. It can be reversed halfway: it goes back from where it is.
- It stays solid while it moves, and pushes what is in its way like any wall.
- During Play, the inspector shows "Open" and "Moving".

## Example: a door that slides up

On the door: an **Interactable** (Prompt `E  OPEN`) and a **Mover** (Offset 0, 4, 0). Link **Interactable › On Interact** → **Door › Mover › Open**.

## Limitations

- It moves in a straight line, with no rotation: a swinging door is not possible yet.
- A character standing on a moving platform is not carried along.
