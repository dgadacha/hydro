# Interactable

Identifier: `hydro.interactable`, version 1. Category: Gameplay.

Something the player can use: a button, a lever. What it triggers is decided by its [links](links.md). It cannot be combined with Character Motor, First Person Controller, Kill Zone, Checkpoint or Collectible.

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Mode | `mode` | Press | Press or Trigger |
| Range | `range` | 2 m | greater than 0; only used in Press mode |
| Prompt | `prompt` | `E  USE` | 60 characters at most; Press mode; empty shows nothing |

## Modes

- **Press**: the player presses E within range. Distance is measured between the player's origin and the object's origin. One press uses a single thing, the nearest. Holding E down does not count as a new press. No collider is needed.
- **Trigger**: a character enters its collider, which becomes a trigger. Every entry counts. The object needs a Collider, otherwise nothing happens.

**Event:** On Interact.

**Actions:** Enable and Disable. Disabled, it can no longer be used and its prompt no longer shows: a door already paid for, a lever used once. Enable makes it usable again.

## Prompt

In Press mode, while the player can use it (it is the nearest one within range), its **Prompt** is shown at the bottom center of the screen, on a dark background: `E  OPEN`, `E  TALK`. It goes away when the player steps back. The default font has unaccented ASCII letters only.

A hidden or deactivated object (an opened door, after **Transform › Deactivate**) can no longer be used and shows no prompt.

## Limitations

- The player does not need to look at the object, only to be within range.
- The E key cannot be changed.
