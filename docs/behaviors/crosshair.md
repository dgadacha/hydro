# Crosshair

Identifier: `hydro.crosshair`, version 1. Category: Interface.

The crosshair at the exact center of the screen: four bars around a gap. It only appears in Play and in the exported game, never in the editor view.

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Size | `size` | 8 pt | length of each bar, from 0.5 to 200 |
| Thickness | `thickness` | 2 pt | width of the bars, from 0.5 to 200 |
| Gap | `gap` | 4 pt | gap at the center, from 0 to 200 |
| Color | `color` | white at 90% | |

- The center of the screen is the point a Weapon aims at with Aim set to Camera.
- It disappears with its object.

Limitation: a single shape, the cross. No dot, no circle, no spread while firing.
