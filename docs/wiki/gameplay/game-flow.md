# Win, Lose and Restart

[Home](../../index.md) › Bringing the Game to Life

A game has an end: time runs out, the player reaches the exit. The **Game Flow** component ends the game, pauses it, slows it down and restarts it.

## Set It Up

1. **Object › New › Empty**, name it "Game".
2. **Add Component › Gameplay › Game Flow**. It has no settings: you control it with [links](links.md).

## The Actions

| Action | Effect |
| --- | --- |
| **End Game** | Freezes the game: no more physics, no more behaviors, no more keys or mouse. The image and the interface stay: an end message can be shown. |
| **Pause Game** | Freezes the game like End Game, until **Resume Game**. |
| **Resume Game** | Lifts Pause Game. End Game stays. |
| **Set Time Scale** | Game time goes **Scale** times as fast: 0.5 for slow motion, 1 for normal, up to 4. |
| **Restart** | Restarts the scene from the beginning, as it was at launch, after **Delay** seconds. |

## Example: Losing

Add a **Timer** to "Game" (60 seconds by default). Under **Timer › Events › On Finished**:

1. → Game › Game Flow › **End Game**
2. → Defeat Text › UI Text › **Show** (a "GAME OVER" text hidden at the start)
3. → Game › Game Flow › **Restart**, Delay 3

Time runs out, everything freezes, "GAME OVER" appears, and the game starts again 3 seconds later.

## Example: A Short Pause

Add a Timer named "Thaw" (Duration 0.3, Auto Start off, **Clock: Real Time**). Under a Score's **On Changed** (a point scored), link → Game › Game Flow › **Pause Game**, → Thaw › Timer › **Reset**, then → Thaw › Timer › **Start**. Reset lets Thaw run again for the next point: a finished timer ignores Start until it is reset. Under Thaw › On Finished → Game › Game Flow › **Resume Game**. The game freezes for 0.3 seconds of real time, then goes on.

A Game Time timer would never finish here: it stops with the game.

## Example: Winning

Do the same, with a victory text, on an Interactable placed at the exit, in Trigger mode and with a Collider: it announces On Interact when a character walks into it.

## Good to Know

- The delay keeps running during End Game and Pause Game, and stops during Studio's **Pause**.
- Studio's **Pause** and the game's Pause Game are separate: resuming one does not resume the other.
- Restart lifts the pause and sets the time scale back to 1.
- A second Restart request during the wait is ignored.
- The restart happens even if the object that requested it was destroyed in the meantime.
- After End Game, the mouse stays captured: Esc releases it.
- Restart restarts the current scene: moving to another level does not exist yet.

Reference page: [Game Flow](../../behaviors/game-flow.md).
