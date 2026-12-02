# Contact Damage

Identifier: `hydro.contact_damage`, version 1. Category: Combat.

Damages whatever stays in its volume: spikes, lava. Its collider becomes a trigger. It requires a Collider and cannot be combined with Character Motor, First Person Controller, Kill Zone, Checkpoint or Collectible.

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Damage | `damage` | 10 | greater than 0 |
| Interval | `interval` | 1 s | greater than 0 |
| Affects | `affects` | Anything | Anything, Player or Enemy |

## In the game

- One hit on entry, then one every Interval seconds while the target stays inside. Once out, nothing more.
- The delay is tracked per target: leaving and re-entering right away does not give a new hit before the interval ends.
- Anything with a Health is affected, on the touched object or one of its parents, if its layer is in Affects.
- Same number of hits at 30, 60, 120 and 144 frames per second.
- The target's Health invulnerability also applies.
- The volume can move: on a child of a character, such as a zombie's bite, it hurts the characters it reaches. Once that character is dead, it hurts no more.

## Limitations

- The volume can be passed through. For a solid thing that hurts (an enemy, a cactus), put Contact Damage on a child object with its own, slightly larger collider.
- **Event:** On Hit, once per hit: link it to the Attack action of an [Animator](animator.md). The target announces On Damaged.
