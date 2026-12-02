# Waves of Enemies

[Home](../../index.md) › Bringing the Game to Life

A survival game sends enemies in waves: a few at first, more each time, with a break between them. Three pieces do it: a [prefab](../scene/prefabs.md) of the enemy, **Spawners** where they appear, and one **Wave Director** that runs the waves.

## 1. The enemy, as a prefab

Build one enemy in the scene: for a zombie, a character with a Collider on the **Enemy** layer, a Character Motor, a Follow Target without target, a Health and a Death Action in **Destroy** mode. Then **Object › Create Prefab**, and delete it from the scene.

## 2. Where they appear

For each place enemies come from:

1. An empty object, about 1 m above the ground (the center of the enemy).
2. **Add Component › Spawner**, **Prefab**: your enemy, **Radius**: 1 or 2 m.

## 3. The waves

1. An empty object "Game", then **Add Component › Wave Director**.
2. **Waves**: how many to clear; **First Wave** and **Per Wave**: how many enemies, 5 then 3 gives 5, 8, 11.
3. **Break** between two waves, **Start Delay** before the first.

Press Play: after the delay, the enemies come out of the spawners in turn, one every **Spawn Interval**. When the last of a wave is dead, the break starts, then the next wave.

## A score, the wave on screen, a victory

- On **Game**: **Add Component › Score**, then the link **Wave Director › On Enemy Killed** → **Game › Score › Add**, Amount 100.
- A [UI Text](game-interface.md) with Source **Game**: `WAVE {WaveDirector.wave}   SCORE {Score.value}`.
- A UI Text "YOU SURVIVED", **Visible at Start** unchecked, then the links **Wave Director › On Victory** → its **Show**, and → **Game Flow › End Game** (see [Win, Lose and Restart](game-flow.md)).

## A room that opens later

A Spawner that is inactive is not used. Uncheck **Active** on the spawners of a closed room; when its door opens, a link to their **Activate** action adds them to the waves.

## Reference Pages

- [Spawner](../../behaviors/spawner.md)
- [Wave Director](../../behaviors/wave-director.md)
