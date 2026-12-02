# Wave Director

Identifier: `hydro.wave_director`, version 1. Category: Gameplay.

Sends waves of enemies through the active [Spawners](spawner.md) of the scene, each bigger than the last, with a break between them, then announces the victory. One per game, on an empty object such as "Game".

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Waves | `waves` | 3 | waves to clear for the victory; 0: no end |
| First Wave | `firstWave` | 5 | enemies of the first wave, 1 or more |
| Per Wave | `perWave` | 3 | enemies added at each wave: 5 then 3 gives 5, 8, 11 |
| Max Alive | `maxAlive` | 20 | enemies of a wave alive at the same time, at most |
| Spawn Interval | `spawnInterval` | 1.5 s | seconds between two enemies |
| Break | `breakTime` | 10 s | seconds between the end of a wave and the next one |
| Start Delay | `startDelay` | 3 s | seconds before the first wave |
| Auto Start | `autoStart` | yes | starts with the game; off, waits for its Start action |

- **Spawners used:** every Spawner of the scene that is active and has a prefab, taking turns. A Spawner made inactive (Deactivate, or unchecked in the scene) is left out until it is activated again: the Spawners of a room that opens later.
- **End of a wave:** every enemy of the wave was created, then died or left the game. An enemy dies when its Health reaches zero, on the root of the prefab or below it.
- **Events:** On Wave Started, On Wave Cleared, On Enemy Killed (once per enemy of a wave), On Victory.
- **Action:** Start, when Auto Start is off.
- **Live values**, for a UI Text: Wave (from 1, 0 before the first), Alive, Remaining (enemies of the wave not dead yet), Next Wave In (during the delay and the breaks).
- Only the enemies it asked for count: a copy a link made a Spawner create is not part of a wave.
- End Game stops it; Restart starts it again from the beginning.

## Example: three waves, a score and a victory

On an object **Game**: a Wave Director (3 waves), a Score and a Game Flow. Links:

- **Wave Director › On Enemy Killed** → **Game › Score › Add**, Amount 100.
- **Wave Director › On Victory** → a hidden UI Text "YOU SURVIVED" › **Show**, and **Game › Game Flow › End Game**.

A UI Text `WAVE {WaveDirector.wave}` with Source **Game** shows the wave.

## Limitations

- A Spawner whose prefab cannot be read makes the wave wait: Play refuses to start when a prefab is missing.
- No composition per wave yet (walkers, then runners): one prefab per Spawner.
- Enemies walk straight toward the player: no navigation around walls.
