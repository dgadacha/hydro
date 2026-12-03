# Showing Information on Screen

[Home](../../index.md) › Bringing the Game to Life

The **game interface** (the HUD) is what is drawn on top of the view: a score, the time left, a message, the crosshair. You build it with two components, **UI Text** and **Crosshair**, placed on empty objects.

The edit view also shows it, as it looks when the game starts: values at their starting point (`SCORE 0`), a text hidden at start shown only while its object is selected. **View › Show Game Interface** hides it while you build the level.

Tip: put these objects in a "HUD" group (⌘G).

## The Crosshair

1. **Object › New › Empty**, name it "Crosshair".
2. **Add Component › Interface › Crosshair**.

Four small bars appear at the exact center of the screen. Settings: **Size** (length of the bars), **Thickness**, **Gap** (the empty space in the center), **Color**.

## A Fixed Text

1. An empty object, then **Add Component › Interface › UI Text**.
2. **Text**: type the text, for example `INFERNO`.
3. **Anchor**: the corner, edge or center of the screen where it is placed.
4. **Offset X / Offset Y**: the distance from that edge, in points.
5. **Size** and **Color** in the Style section.

The default font only has unaccented ASCII letters: write "CAFE", not "CAFÉ".

## A Text That Follows a Game Value

A UI Text can show a value that changes during the game: a score, the time left.

1. **Source**: the object that holds the value (the Game object, for its score). Empty: the text's own object.
2. **Text**: write `{value}` where the value should appear, for example `SCORE {value}`.
3. **Value**: the menu offers the values of the source's behaviors: Score › Value, Timer › Time, Spawner › Spawned…
4. **Decimals**: the number of digits after the decimal point (0 to 3).

During Play, select the text object: the inspector shows **Shown**, the text as it is drawn.

If the value no longer exists (source deleted), the text shows a dash: `SCORE -`.

### Several Values on One Line

Write each value as `{Component.key}` in **Text**, or pick it from the **{ }** menu next to the field: it lists the live values of the Source and adds the chosen one at the end of the text. For the score and the time of the Game object:

1. **Source**: Game.
2. **Text**: `SCORE {Score.value} / TIME {Timer.time}`.
3. **Value** can stay empty.

In Play, the line reads `SCORE 3 / TIME 42`. The keys are written as Value stores them: `Score.value`, `Timer.time`, `Spawner.spawned`. **Decimals** applies to every number of the line, and `{value}` still works next to them.

## Show or Hide a Text During the Game

Uncheck **Visible at Start** for a text hidden at the start, such as a "YOU WIN". Then make it appear with a [link](links.md) to its **Show** action (or **Hide** to hide it).

## Reference Pages

- [UI Text](../../behaviors/ui-text.md)
- [Crosshair](../../behaviors/crosshair.md)
