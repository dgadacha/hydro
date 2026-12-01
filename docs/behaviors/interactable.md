# Interactable

Identifier: `hydro.interactable`, version 1. Category: Gameplay.

Something the player can use: a button, a lever. What it triggers is decided by its [links](links.md). It cannot be combined with Character Motor, First Person Controller, Kill Zone, Checkpoint or Collectible.

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Mode | `mode` | Press | Press or Trigger |
| Range | `range` | 2 m | greater than 0; only used in Press mode |

## Modes

- **Press**: the player presses E within range. Distance is measured between the player's origin and the object's origin. One press uses a single thing, the nearest. Holding E down does not count as a new press. No collider is needed.
- **Trigger**: a character enters its collider, which becomes a trigger. Every entry counts. The object needs a Collider, otherwise nothing happens.

**Event:** On Interact.

## Limitations

- No on-screen prompt text: there is no game UI yet, so the specification's "prompt" field does not exist.
- The player does not need to look at the object, only to be within range.
- The E key cannot be changed.
