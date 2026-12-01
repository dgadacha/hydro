# Score

Identifier: `hydro.score`, version 1. Category: Gameplay.

An integer that counts something: points, coins, enemies. It does nothing by itself: other behaviors add to it through [links](links.md).

| Property | Key | Default |
| --- | --- | --- |
| Initial | `initial` | 0 |

- **Actions:** Add (amount; a negative amount subtracts; 2.6 adds 3), Reset (returns to the initial value).
- **Event:** On Changed, only when the value actually changes.
- The value stays between -999,999,999 and 999,999,999.
- During Play, the inspector shows "Value".

To show it in the game: a [UI Text](ui-text.md) with the value Score › Value.
