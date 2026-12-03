# UI Text

Identifier: `hydro.ui_text`, version 1. Category: Interface.

A line of text over the game: a score, a time, a message. It can show a value from the running game. The edit view shows it as it looks when the game starts; a text hidden at start shows there only while its object is selected. **View › Show Game Interface** hides it.

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Source | `source` | empty | the object whose value is shown; empty: this object |
| Text | `text` | `{value}` | 200 characters at most; `{value}` is replaced by the tracked value, `{Component.key}` by any live value of the source |
| Value | `value` | empty | `Component.key`, for example `Score.value`; empty: the text as is |
| Decimals | `decimals` | 0 | from 0 to 3 |
| Anchor | `anchor` | Top Left | a corner, an edge or the center of the screen |
| Offset X, Offset Y | `offsetX`, `offsetY` | 24 pt | distance from the anchor, toward the inside of the screen; at the center, toward the right and down |
| Size | `size` | 24 pt | letter height, from 1 to 400 |
| Color | `color` | white | |
| Visible at Start | `visible` | yes | |

- **Actions:** Show and Hide.
- Several values on one line: write them as `{Component.key}` in Text, for example `SCORE {Score.value} / TIME {Timer.time}`. The **{ }** menu next to Text lists them and inserts the chosen one. They come from the Source, Value can stay empty, and Decimals applies to every number. The keys are the ones Value stores: `Score.value`, `Timer.time`, `Spawner.spawned`. Other braces are written as is.
- In Value, the inspector offers the live values of the source's behaviors: Score › Value, Timer › Time, Spawner › Spawned, etc.
- A missing value (source deleted, behavior removed) is written `-`. A number is written with Decimals digits after the decimal point, a yes/no as `Yes`/`No`, a position as three comma-separated numbers.
- During Play, the inspector shows "Shown" (the text as drawn) and "Visible".
- Sizes are in points: text keeps the same size on a Retina display.

Limitations:

- The default font only has unaccented ASCII letters. Font import will come later.
- One text per object: for several texts, use several objects.
- An object deactivated during the game (**Transform › Deactivate**) keeps its text: hide it with a link to Hide.
