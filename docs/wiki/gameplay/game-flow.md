# Win, Lose and Restart

[Home](../../index.md) › Bringing the Game to Life

A game has an end: the player dies, the last target falls, time runs out. The **Game Flow** component ends the game and restarts it.

## Set It Up

1. **Object › New › Empty**, name it "Game".
2. **Add Component › Gameplay › Game Flow**. It has no settings: you control it with [links](links.md).

## The Two Actions

| Action | Effect |
| --- | --- |
| **End Game** | Freezes the game: no more physics, no more behaviors, no more keys or mouse. The image and the interface stay: an end message can be shown. |
| **Restart** | Restarts the scene from the beginning, as it was at launch, after **Delay** seconds. |

## Example: Losing

On the player, under **Health › Events › On Died**:

1. → Game › Game Flow › **End Game**
2. → Defeat Text › UI Text › **Show** (a "GAME OVER" text hidden at the start)
3. → Game › Game Flow › **Restart**, Delay 3

The player dies, everything freezes, "GAME OVER" appears, and the game starts again 3 seconds later.

## Example: Winning

Do the same on the death of a target, on the end of a Timer (survive 60 seconds), or on an Interactable placed at the exit.

## Good to Know

- The delay keeps running during End Game, and stops during Studio's **Pause**.
- A second Restart request during the wait is ignored.
- The restart happens even if the object that requested it was destroyed in the meantime.
- After End Game, the mouse stays captured: Esc releases it.
- Restart restarts the current scene: moving to another level does not exist yet.

Reference page: [Game Flow](../../behaviors/game-flow.md).
