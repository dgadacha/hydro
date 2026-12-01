# Timer

Identifier: `hydro.timer`, version 1. Category: Gameplay.

Counts game time and announces once when it has finished.

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Duration | `duration` | 60 s | greater than 0 |
| Mode | `mode` | Countdown | Countdown shows the remaining time, Elapsed the elapsed time |
| Auto Start | `autoStart` | yes | |

- **Actions:** Start (starts or resumes), Stop (stops and keeps the time), Reset (returns to the start, stopped).
- **Event:** On Finished, once per run. A finished timer needs a Reset before it can run again.
- It counts on the simulation step: same duration at every display rate, and it stops during Pause.
- During Play, the inspector shows "Time" and "Running".

To show it in the game: a [UI Text](ui-text.md) with the value Timer › Time.
