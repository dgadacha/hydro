# Showing Information on Screen

[Home](../../index.md) › Bringing the Game to Life

The **game interface** (the HUD) is what is drawn on top of the view: health, ammo, a score, a message, the crosshair. You build it with two components, **UI Text** and **Crosshair**, placed on empty objects.

The edit view also shows it, as it looks when the game starts: values at their starting point (`HP 100`), a text hidden at start shown only while its object is selected. **View › Show Game Interface** hides it while you build the level.

Tip: put these objects in a "HUD" group (⌘G).

## The Crosshair

1. **Object › New › Empty**, name it "Crosshair".
2. **Add Component › Interface › Crosshair**.

Four small bars appear at the exact center of the screen, where a weapon with Aim Camera points. Settings: **Size** (length of the bars), **Thickness**, **Gap** (the empty space in the center), **Color**.

## A Fixed Text

1. An empty object, then **Add Component › Interface › UI Text**.
2. **Text**: type the text, for example `INFERNO`.
3. **Anchor**: the corner, edge or center of the screen where it is placed.
4. **Offset X / Offset Y**: the distance from that edge, in points.
5. **Size** and **Color** in the Style section.

The default font only has unaccented ASCII letters: write "CAFE", not "CAFÉ".

## A Text That Follows a Game Value

A UI Text can show a value that changes during the game: ammo, health, score, time.

1. **Source**: the object that holds the value (the player, for its ammo). Empty: the text's own object.
2. **Text**: write `{value}` where the value should appear, for example `AMMO {value}`.
3. **Value**: the menu offers the values of the source's behaviors: Weapon › Ammo, Health › Current, Score › Value, Timer › Time…
4. **Decimals**: the number of digits after the decimal point (0 to 3).

During Play, select the text object: the inspector shows **Shown**, the text as it is drawn.

If the value no longer exists (source deleted), the text shows a dash: `AMMO -`.

### Several Values on One Line

Write each value as `{Component.key}` in **Text**, or pick it from the **{ }** menu next to the field: it lists the live values of the Source and adds the chosen one at the end of the text. For the ammo and the reserve of the player's weapon:

1. **Source**: the player.
2. **Text**: `AMMO {Weapon.ammo} / {Weapon.reserve}`.
3. **Value** can stay empty.

In Play, the line reads `AMMO 12 / 24`. The keys are written as Value stores them: `Health.current`, `Score.value`, `Timer.time`. **Decimals** applies to every number of the line, and `{value}` still works next to them.

## Show or Hide a Text During the Game

Uncheck **Visible at Start** for a text hidden at the start, such as a "YOU WIN". Then make it appear with a [link](links.md) to its **Show** action (or **Hide** to hide it).

## Reference Pages

- [UI Text](../../behaviors/ui-text.md)
- [Crosshair](../../behaviors/crosshair.md)
