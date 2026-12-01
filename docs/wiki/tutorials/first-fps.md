# Tutorial: A Small FPS

[Home](../../index.md) › Tutorials

In 20 minutes, starting from the First Person template: a weapon, a crosshair, an ammo counter, a target to destroy, a victory message, and a game that starts again.

What to know first: [The Studio Window](../getting-started/studio-window.md) and [Objects and the Object List](../scene/objects.md).

## 1. Create the Project

1. **File › New Project…**, template **First Person**, **Next**.
2. Name: "My FPS". **Create**.
3. **⌘R** to try it: click in the viewport, walk with W A S D (Z Q S D on a French (AZERTY) keyboard), then Esc and **⌘.** to stop.

The player is the **Player** object. Its camera is the **Camera** object.

## 2. Give the Player a Weapon

1. Select **Player**.
2. **Add Component › Combat › Weapon**.
3. **Aim**: **Camera**. The shot starts from the camera, toward the center of the screen.

The default settings are fine: 25 damage per shot, 4 shots per second, 12 rounds, 1.2 s to reload.

In the game: left-click to shoot, R to reload.

## 3. A Target to Destroy

1. Select the **Crate**.
2. **Add Component › Combat › Health**: 100 health points.
3. **Add Component › Combat › Death Action**, Mode **Disable**: the crate disappears when it dies.

Try it: four shots, and the crate disappears. In the list, its icon is now a heart.

## 4. The Crosshair

1. **Object › New › Empty**, rename it "Crosshair".
2. **Add Component › Interface › Crosshair**.

## 5. The Ammo Counter

1. **Object › New › Empty**, rename it "Ammo Text".
2. **Add Component › Interface › UI Text**.
3. **Text**: `AMMO {value}`, then press Return.
4. **Source**: **Player**.
5. **Value**: **Weapon › Ammo**.
6. **Anchor**: **Bottom Left**. **Size**: 32.

Try it: the counter goes down with each shot and goes back up after R.

## 6. The Victory Message

1. **Object › New › Empty**, rename it "Win Text".
2. **Add Component › Interface › UI Text**.
3. **Text**: `YOU WIN`. **Anchor**: **Center**. **Size**: 64.
4. Uncheck **Visible at Start**.

## 7. Win and Restart

1. **Object › New › Empty**, rename it "Game".
2. **Add Component › Gameplay › Game Flow**.
3. Select **Crate**. In **Health**, open **Events**. On **On Died**, add three links with **+**:
   - **Game ▸ Game Flow ▸ End Game**;
   - **Win Text ▸ UI Text ▸ Show**;
   - **Game ▸ Game Flow ▸ Restart**, and set **Delay** to 3.

![The crate's three links](../images/crate-links.png)

## 8. Play

**⌘R**. Destroy the crate: everything freezes, "YOU WIN" appears, then the game starts again from the beginning 3 seconds later.

## 9. Organize

Select Ammo Text, Crosshair and Win Text in the list (⌘-click), then press **⌘G** and name the group "HUD". Do the same for the walls: "Walls".

## 10. Save and Export

**⌘S**, then **File › Export Game…**: your game is now an application.

## Going Further

- Losing: give the player a Health, and link its **On Died** to End Game, to a "GAME OVER" text and to Restart.
- An enemy: an object with Character Motor, Collider, **Follow Target** and Contact Damage.
- A timer: a **Timer** shown by a UI Text (Value: Timer › Time), whose **On Finished** ends the game.
