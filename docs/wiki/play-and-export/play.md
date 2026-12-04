# Playing in Studio

[Home](../../index.md) › Play and Export

## Play, Pause, Stop

| Command | Shortcut | Effect |
| --- | --- | --- |
| **Play** | ⌘R | Runs the game in the viewport |
| **Pause** | ⌃⌘Y | Freezes the game; Play (then called **Resume**) continues it. It is not the game's own Pause Game ([Game Flow](../gameplay/game-flow.md)): each has its own resume. |
| **Stop** | ⌘. | Stops the game and returns to editing |

While the game runs, the window title shows "Playing" and the viewport has a colored frame around it.

## The Scene Is Never Changed

The game runs on a **copy** of the scene. What happens during the game (a door that opened, a moved player, a score) disappears when you press Stop: the scene goes back to exactly how it was.

For the same reason, the inspector is read-only while the game runs. At the top of each component, it shows the **live values**: a score, speed, a Timer's time, a UI Text's text…

A value typed in a field just before ⌘R is saved before the game starts.

## Mouse and Keyboard

- A **click in the viewport** gives the mouse to the game (for a first-person game). The pointer disappears.
- **Esc** releases the mouse. It is also released when you pause, stop, or switch to another window.
- The keyboard goes to the game as long as the viewport has focus. Shortcuts with ⌘ stay with Studio: ⌘. always stops the game.

## See What Happens: the Console

The **Console** tab of the bottom panel lists, in order and with the game time:

- every event of the behaviors: `Game › Timer › On Finished`, `Spawn Point › Spawner › On Spawned`;
- the warnings and errors of the engine, such as a prefab that cannot be read.

A link that does not run? Look whether its event appears. **Filter messages** and the menu next to it (All, Events, Warnings and Errors) narrow the list. The console stays readable after Stop and is emptied when the next game starts.

## Frames per Second

While the game runs, the top right corner of the viewport shows the frames drawn per second, measured by Studio. **View › Show FPS** hides or shows it. It is never part of an exported game.

## When Play Does Not Start

Studio tells you why, and what to do:

- **No active camera**: add a Camera, or activate one.
- **A required reference is empty or deleted**: for example, the camera of a First Person Controller. Choose an object in the inspector.

Links with errors do not stop you from playing: they are ignored.
