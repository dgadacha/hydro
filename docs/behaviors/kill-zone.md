# Kill Zone

Identifier: `hydro.kill_zone`, version 1. Category: World.

A volume where a character must not stay: a pit, the void below a level. It requires a Collider, which becomes a trigger: the zone can be passed through, even if "Sensor" is not checked.

## Properties

| Property | Key | Default | Effect |
| --- | --- | --- | --- |
| Mode | `mode` | Respawn | Respawn: the character is put back at its last Checkpoint, or where the scene places it if it has reached none. Kill: it loses all its health |

## In the game

- Affects objects that have a Character Motor.
- In Respawn mode, the character is put back at rest: its velocity restarts from zero.
- In Kill mode, a character with a Health dies, once; what follows depends on what reacts to its death. A character without Health is put back at the respawn point, so it never falls forever.
- Event: On Entered, when a character enters.

## Limitations

- Does not affect ordinary physics bodies (Rigid Body).

## Affects

The **Affects** property (`affects`) sets which characters it reacts to: Anything (default), Player or Enemy. It is compared with the layer (**Layer**) of the character's Collider. A First Person Controller is always on the Player layer.
