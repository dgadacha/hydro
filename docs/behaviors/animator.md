# Animator

Identifier: `hydro.animator`, version 1. Category: Rendering.

Plays the animations of a model: idle, walk and run with the speed of the character; attack, hit and death when a [link](links.md) asks. It goes on the object whose **Mesh Renderer** shows an animated model (`.glb` with a skeleton and animations), such as the Body of a zombie.

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Idle | `idle` | none | played while the character stands still |
| Walk | `walk` | none | played while it moves |
| Run | `run` | none | played above Run Speed; empty: Walk, played faster |
| Attack | `attack` | none | played once by the Attack action |
| Hit | `hit` | none | played once by the Hit action |
| Death | `death` | none | played once by the Die action; the last pose stays |
| Walk Speed | `walkSpeed` | 1.5 m/s | the speed the Walk clip was made for |
| Run Speed | `runSpeed` | 4 m/s | above it, Run instead of Walk |
| Blend | `blend` | 0.2 s | fade from one clip to the next |

- **Clips:** each menu lists the animations of the model, with their names in the file. An animation without a name is `Animation0`, `Animation1`…
- **The character** is the nearest object, from this one up through its parents, with a Character Motor (its speed).
- **Priorities:** death, then Attack or Hit until it ends, then Run or Walk while it moves (above 0.1 m/s), then Idle. Once Die is asked, Death plays and nothing else plays after it.
- **Speed:** Walk plays faster or slower with the real speed, so that the feet do not slide: at Walk Speed it plays as made.
- **Actions:** Attack, Hit, Die. **Event:** On Finished, when Attack, Hit or Death has played to its end.
- During Play, the inspector shows "Playing", the clip played.

## Example: a guard that falls when the player pulls a lever

On the **Body** of the guard (the object with the model): an Animator with Idle and Death. On a **Lever**: an [Interactable](interactable.md) with Prompt `E  PULL`, and the link **Interactable › On Interact** → **Body › Animator › Die**. The guard stands in Idle; when the player pulls the lever, it plays Death once and keeps its last pose.

## Limitations

- The edit view shows the model in its rest pose: clips play in the game only.
- The animation does not move the character: its Character Motor does ("root motion" is ignored).
- Die only plays the Death clip: it does not stop the character. What moves it (Follow Target, Player Input) keeps moving it.
- On Finished does not say which clip ended: Attack, Hit and Death all send it.
- No blending of two clips at once (walk while attacking).
