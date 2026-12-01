# Weapon

Identifier: `hydro.weapon`, version 1. Category: Combat.

Fires in a straight line: the first solid thing in the path is hit instantly ("hitscan"). The player fires with the left mouse button and reloads with R; a [link](links.md) can also make it fire, for a turret for example.

## Properties

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Aim | `aim` | Object | Object or Camera |
| Damage | `damage` | 25 | greater than 0 |
| Fire Rate | `fireRate` | 4 /s | greater than 0 |
| Range | `range` | 50 m | greater than 0 |
| Magazine | `magazine` | 12 | integer, 0 or more; 0 never reloads |
| Reload Time | `reloadTime` | 1.2 s | 0 or more |
| Affects | `affects` | Anything | Anything, Player or Enemy |
| Limited Reserve | `limitedReserve` | off | on: reloads take from the reserve |
| Reserve | `reserve` | 48 | integer, 0 to Max Reserve; ammo outside the magazine at the start |
| Max Reserve | `maxReserve` | 96 | integer; the most the reserve holds |

**Aim.** Object fires from the object, in the direction it faces: a character seen from above (with an Aim Controller), a turret. Camera fires from the active camera, in the direction it faces: the first-person view. Without an active camera, Camera fires like Object.

## In the game

- **Who fires.** The player, if the object is driven by them (Player Input or First Person Controller): left button held, one shot immediately then at the set rate. Otherwise only the Fire action makes it fire.
- **The click that captures the pointer does not fire.** When the game wants the pointer and does not have it yet (first-person view, before the first click), that click is used to capture it. A press that started before does not count either: you must release and press again. In top-down view the pointer stays free and every click fires.
- **Rate.** A click before the next shot is ready is not a shot. A very short click, pressed and released within the same frame, still fires one shot. The rate does not depend on the display: 4 shots per second at 30, 60, 120 and 144 frames per second.
- **Magazine.** When empty, the weapon reloads by itself. R reloads earlier. No firing during a reload. R with a full magazine does nothing.
- **Reserve.** With Limited Reserve on, a reload takes from the reserve only what the magazine lacks; with less left, it takes what there is. An empty reserve cannot reload, and an empty magazine cannot fire. Ammo never goes below zero. Off, the magazine refills endlessly. During Play, the inspector shows "Reserve", which a UI Text can follow (Weapon › Reserve).
- **What gets hit.** The shot ignores its own object and triggers (zones, checkpoints, coins). The first solid thing stops it. If that thing has a Health, or one of its parents has one, and its layer is in Affects, it loses Damage. An object on another layer still stops the shot.
- During Play, the inspector shows "Ammo" (nothing for a magazine of 0) and "Reloading".

| Event | When |
| --- | --- |
| On Fired | a shot was fired |
| On Hit | a shot hit something with Health that it affects |
| On Reloaded | the magazine is full again |

| Action | Effect |
| --- | --- |
| Fire | one shot, if the weapon is ready and has ammo |
| Reload | starts a reload, unless the magazine is full |
| Refill | fills the reserve up to Max Reserve (Max Ammo, ammo bought) |
| Add Ammo (amount) | adds ammo to the reserve, never above Max Reserve |

## Limitations

- No projectile: the specification's Projectile mode comes with prefabs (B5).
- No visual or sound effect: no muzzle flash, no tracer, no impact (a Crosshair component draws the aiming mark). The result shows on the target (its health in the inspector, its Death Action).
- In third-person view with Aim set to Camera, the shot comes from the camera, not from the character.
- Fixed button and key (left click, R), no gamepad.
- No spread or recoil.
- Placed on a child object of a character that has its own collider, the weapon fires from inside that collider and hits itself. Put it on the object that carries the collider.
