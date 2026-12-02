# Animator

Identifier: `hydro.animator`, version 1. Category: Rendering.

Plays the animations of a model: idle, walk and run with the speed of the character, death when its Health reaches zero, attack and hit when a [link](links.md) asks. It goes on the object whose **Mesh Renderer** shows an animated model (`.glb` with a skeleton and animations), such as the Body of a zombie.

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Idle | `idle` | none | played while the character stands still |
| Walk | `walk` | none | played while it moves |
| Run | `run` | none | played above Run Speed; empty: Walk, played faster |
| Attack | `attack` | none | played once by the Attack action |
| Hit | `hit` | none | played once by the Hit action |
| Death | `death` | none | played once when its Health reaches zero; the last pose stays |
| Walk Speed | `walkSpeed` | 1.5 m/s | the speed the Walk clip was made for |
| Run Speed | `runSpeed` | 4 m/s | above it, Run instead of Walk |
| Blend | `blend` | 0.2 s | fade from one clip to the next |

- **Clips:** each menu lists the animations of the model, with their names in the file. An animation without a name is `Animation0`, `Animation1`…
- **The character** is the nearest object, from this one up through its parents, with a Character Motor (its speed) and with a Health (its death).
- **Priorities:** death, then Attack or Hit until it ends, then Run or Walk while it moves (above 0.1 m/s), then Idle.
- **Speed:** Walk plays faster or slower with the real speed, so that the feet do not slide: at Walk Speed it plays as made.
- **Actions:** Attack, Hit. **Event:** On Finished, when Attack, Hit or Death has played to its end.
- During Play, the inspector shows "Playing", the clip played.

## Example: a zombie that walks, bites and falls

On the **Body** of the zombie (the object with the model): an Animator with Idle, Walk, Attack and Death. On its **Bite** (the Contact Damage): link **Contact Damage › On Hit** → **Body › Animator › Attack**. On the zombie, **Death Action** with a **Delay** about as long as the Death clip, so that it falls before it goes.

## Limitations

- The edit view shows the model in its rest pose: clips play in the game only.
- The animation does not move the character: its Character Motor does ("root motion" is ignored).
- No blending of two clips at once (walk while attacking), and no animation of the first person weapon yet.
