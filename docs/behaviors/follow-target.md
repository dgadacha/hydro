# Follow Target

Identifier: `hydro.follow_target`, version 1. Category: Movement.

Makes a character walk toward a target, in a straight line, through its Character Motor. It only says where to go: the motor does the moving. It requires a Character Motor and a Collider, and cannot be combined with Player Input or the First Person Controller: a character is driven either by the player or by this behavior, not both.

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Target | `target` | none | optional |
| Speed | `speed` | 3 m/s | greater than 0 |
| Stop Distance | `stopDistance` | 0.8 m | 0 or more |
| Detection Radius | `detectionRadius` | 30 m | greater than 0 |
| Navigate Around Walls | `navigate` | yes | finds its way around walls; off: straight |

## In the game

- **Without a target**, it follows the nearest player-driven character. This is what an enemy that does not know the scene needs, such as one a Spawner will create.
- **With a target**, it follows only that target. If the target disappears, it stops: it does not fall back to the player.
- **An inactive target** is not followed: its Active box is unchecked, it was deactivated during the game (**Transform › Deactivate**), or one of its parents was. Once activated again, it is followed again.
- **An inactive follower** stops where it is.
- It only notices a target within Detection Radius, and stops at Stop Distance.
- **Navigate Around Walls** (on by default): it walks around the walls of the level and through open doors. The ground is cut into cells of 25 cm; a cell is blocked where a solid collider stands within 40 cm at the height of the characters. The grid is built when the game starts and again when a solid thing moves or is switched on or off (a door that opens), at most four times a second. The path is found again twice a second, or as soon as the target moves away or the walls change. Characters, what they carry and moving bodies are not walls.
- Its speed never exceeds the Character Motor's: Speed is a share of the motor's walk speed.
- It does not turn: add an Aim Controller in Move Direction mode so it faces where it goes.
- Characters block each other: a horde does not overlap.
- During Play, the inspector shows "Chasing".

## Cost

Measured with `cargo run --release -p engine-runtime --example horde`, simulation only, no rendering, one 60 Hz step per frame, on this Mac (M3 Pro):

| Characters | Standing, no Follow Target | Chasing, average over 10 s |
| ---: | ---: | ---: |
| 100 | 0.5 ms | 8 to 9 ms |
| 500 | 1.6 ms | 41 ms |
| 1000 | 2.9 ms | 87 ms |

The cost comes from the horde packed around the player: during the approach, 100 chasers cost 0.9 ms, and once packed 10 to 11 ms, each controller pushing against its neighbors at every step. Beyond about a hundred chasers in contact, a 60 Hz frame can no longer be held.

## Limitations

- Navigation knows one floor: no stairs, ramps or floors above one another. Without a path (a closed door), it walks straight toward the target and stops against the wall.
- No events or actions declared.
