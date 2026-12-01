# Health

Identifier: `hydro.health`, version 1. Category: Combat.

Hit points. Any object can have them: a character, a crate, a door. The object dies once when they drop to zero.

## Properties

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Maximum | `max` | 100 | greater than 0 |
| Initial | `initial` | 100 | greater than 0; above the maximum, the game starts at the maximum |
| Invulnerability | `invulnerability` | 0 s | 0 or more: time without damage after each hit |
| Enabled | `enabled` | enabled | when disabled, the behavior keeps its settings and does not exist in the game |

In a scene:

```json
"Health": { "max": 100, "initial": 40, "invulnerability": 0.5 }
```

## In the game

Nothing changes health directly. Other behaviors send a request; Health applies them at the fixed step (60 times per second), in this order: new lives, then heals, then damage.

| Action | Effect |
| --- | --- |
| Damage (amount) | removes health. Ignored if the object is dead or invulnerable, or if the amount is not a positive number |
| Heal (amount) | restores health, up to the maximum. Ignored on a dead object |
| Kill | sets health to zero |
| Revive | restores the initial health and starts a new life |

| Event | When |
| --- | --- |
| On Damaged (amount) | health went down; the amount is what was actually removed |
| On Healed (amount) | health went up; the amount is what was actually added |
| On Died | health reached zero. Only once per life |

A lethal hit only removes what was left: 500 damage on 40 health announces 40. A request for an object that is gone or has no Health is ignored.

**Who requests damage:** a [Weapon](weapon.md), a [Contact Damage](contact-damage.md) volume, a Kill Zone in Kill mode, or a [link](links.md). Each request carries its source when known and its category (Weapon, Contact, Zone, or Generic for a link); both are passed on in the applied-damage message, for anything that will want to react to one category only.

**Order within a simulation step:** physics advances; weapons, volumes and zones send their requests; Health applies them (new lives, heals, damage, each in the order sent) and announces On Damaged then On Died; the [Death Action](death-action.md) reacts to the death in the same step; the links of these events run on the next step.

**Destroyed target:** a request for an object that no longer exists is ignored, without error.

During Play, the inspector shows the current value.

## Limitations

- One Health per object.
- No migration code: this is version 1.
- No scripting API.
