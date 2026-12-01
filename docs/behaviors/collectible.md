# Collectible

Identifier: `hydro.collectible`, version 1. Category: Gameplay.

An object a character picks up by touching it. Its collider becomes a trigger. It requires a Collider and cannot be combined with Character Motor, First Person Controller, Kill Zone or Checkpoint.

| Property | Key | Default |
| --- | --- | --- |
| Consume | `consume` | yes: the object disappears once picked up |

- **Event:** On Collected, only once, even if the object stays in place.
- Once picked up and consumed, the object is hidden and its collider disabled; it still exists, so anything that references it stays valid.
- What it is worth is set in the [link](links.md): On Collected → Score ▸ Add.

Limitations: any character picks it up (no target mask); it does not respawn.

## Affects

The **Affects** property (`affects`) sets which characters it reacts to: Anything (default), Player or Enemy. It is compared with the layer (**Layer**) of the character's Collider. A First Person Controller is always on the Player layer.
