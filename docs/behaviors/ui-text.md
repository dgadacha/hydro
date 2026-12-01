# UI Text

Identifier: `hydro.ui_text`, version 1. Category: Interface.

A line of text over the game: a score, a health value, a message. It can show a value from the running game. It only appears in Play and in the exported game, never in the editor view.

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Text | `text` | `{value}` | 200 characters at most; `{value}` is replaced by the tracked value, `{Component.key}` by any live value of the source |
| Source | `source` | empty | the object whose value is shown; empty: this object |
| Value | `value` | empty | `Component.key`, for example `Health.current`; empty: the text as is |
| Decimals | `decimals` | 0 | from 0 to 3 |
| Anchor | `anchor` | Top Left | a corner, an edge or the center of the screen |
| Offset X, Offset Y | `offsetX`, `offsetY` | 24 pt | distance from the anchor, toward the inside of the screen; at the center, toward the right and down |
| Size | `size` | 24 pt | letter height, from 1 to 400 |
| Color | `color` | white | |
| Visible at Start | `visible` | yes | |

- **Actions:** Show and Hide.
- Several values on one line: write them as `{Component.key}` in Text, for example `AMMO {Weapon.ammo} / {Weapon.reserve}`. They come from the Source, Value can stay empty, and Decimals applies to every number. The keys are the ones Value stores: `Health.current`, `Weapon.reserve`, `Score.value`. Other braces are written as is.
- In Value, the inspector offers the live values of the source's behaviors: Health › Current, Score › Value, Timer › Time, Weapon › Ammo, etc.
- A missing value (source deleted, behavior removed) is written `-`. A number is written with Decimals digits after the decimal point, a yes/no as `Yes`/`No`, a position as three comma-separated numbers.
- During Play, the inspector shows "Shown" (the text as drawn) and "Visible".
- Sizes are in points: text keeps the same size on a Retina display.

Limitations:

- The default font only has unaccented ASCII letters. Font import will come later.
- One text per object: for several texts, use several objects.
- An object disabled by a Death Action keeps its text: hide it with a link to Hide.
