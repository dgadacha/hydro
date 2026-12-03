# Kill Zone

Identifier: `hydro.kill_zone`, version 1. Category: World.

A volume where a character must not stay: a pit, the void below a level. It requires a Collider, which becomes a trigger: the zone can be passed through, even if "Sensor" is not checked.

## Properties

| Property | Key | Default | Effect |
| --- | --- | --- | --- |
| Mode | `mode` | Respawn | the only mode: the character is put back at its last Checkpoint, or where the scene places it if it has reached none |

## In the game

- Affects objects that have a Character Motor.
- The character is put back at rest: its velocity restarts from zero.
- Event: On Entered, when a character enters.

## Limitations

- Does not affect ordinary physics bodies (Rigid Body).

## Affects

The **Affects** property (`affects`) sets which characters it reacts to: Anything (default), Player or Enemy. It is compared with the layer (**Layer**) of the character's Collider. A First Person Controller is always on the Player layer.
