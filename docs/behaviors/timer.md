# Timer

Identifier: `hydro.timer`, version 1. Category: Gameplay.

Counts time and announces once when it has finished.

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Duration | `duration` | 60 s | greater than 0 |
| Mode | `mode` | Countdown | Countdown shows the remaining time, Elapsed the elapsed time |
| Auto Start | `autoStart` | yes | |
| Clock | `clock` | Game Time | Game Time or Real Time |

- **Actions:** Start (starts or resumes), Stop (stops and keeps the time), Reset (returns to the start, stopped).
- **Event:** On Finished, once per run. A finished timer needs a Reset before it can run again.
- **Game Time** counts on the simulation step: same duration at every display rate. It stops while the game is paused (Pause Game or End Game) and during Studio's Pause, and follows the time scale of [Game Flow](game-flow.md).
- **Real Time** counts every frame: it goes on while the game is paused, ended or slowed down, for example to resume a paused game after a few seconds. It stops during Studio's Pause. It may finish one frame later than a Game Time timer.
- During Play, the inspector shows "Time" and "Running".

To show it in the game: a [UI Text](ui-text.md) with the value Timer › Time.
