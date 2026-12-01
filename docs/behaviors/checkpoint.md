# Checkpoint

Identifier: `hydro.checkpoint`, version 1. Category: World.

A place a character returns to. Entering its volume makes it the character's respawn point. It requires a Collider, which becomes a trigger. It has no settings.

## In the game

- The character respawns at the position and orientation of the Checkpoint object: place it at the height of the character's center (0.95 m for a 1.8 m capsule), not on the ground.
- Until a Checkpoint is reached, the character returns to where the scene places it. So there is no need for a separate start point.
- Event: On Reached, the first time a character takes it as its respawn point.

## Affects

The **Affects** property (`affects`) sets which characters it reacts to: Anything (default), Player or Enemy. It is compared with the layer (**Layer**) of the character's Collider. A First Person Controller is always on the Player layer.
