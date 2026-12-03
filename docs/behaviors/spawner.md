# Spawner

Identifier: `hydro.spawner`, version 1. Category: Gameplay.

Creates copies of a [prefab](../wiki/scene/prefabs.md) around its object when a [link](links.md) asks. Put one at each place enemies come from, on an empty object.

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Prefab | `prefab` | none | a prefab of the project, `prefabs/<name>.prefab.json` under `assets`; required to play |
| Radius | `radius` | 1 m | 0 or more: copies appear at a random point within this distance, on the level of the object |

- **Action:** Spawn, Count parameter (1 when left out): creates Count copies at the next fixed step.
- **Event:** On Spawned, once per copy.
- A copy gets everything its prefab has: children, behaviors, links between its own objects. It is placed at the height of the spawner: put the spawner where the copy's origin should be (for a character, the center of its collider, about 1 m above the ground).
- The places are random but the same from one game to the next.
- Copies belong to the game: Restart takes them away. During Play, the inspector shows "Spawned", the number of copies created.
- Play refuses to start when the prefab is not chosen, or its file is missing or unreadable.

## Example: a zombie each time a button is pressed

On an empty object **Spawn Point**: a **Spawner** with Prefab **Walker**, Radius 2. On a **Button**: an [Interactable](interactable.md) with Prompt `E  CALL`, and the link **Interactable › On Interact** → **Spawn Point › Spawner › Spawn**.

## Limitations

- No limit on the number of copies alive.
- Copies take the spawner's place, not its rotation.
- A copy is not checked for room: in a wall, it is pushed out by the physics or stays stuck.
