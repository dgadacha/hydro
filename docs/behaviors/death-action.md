# Death Action

Identifier: `hydro.death_action`, version 1. Category: Combat.

What happens to the object when its Health drops to zero. It requires Health on the same object.

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Mode | `mode` | Disable | Disable, Destroy or Respawn |
| Delay | `delay` | 0 s | 0 or more |

## Modes

- **Disable**: the object is hidden and removed from the simulation, and the player no longer controls it. It still exists: anything that references it stays valid.
- **Destroy**: the object is removed from the game along with everything under it. The links of its last event run first. Any action requested on this object afterwards is ignored.
- **Respawn**: a new life with the initial Health. A character returns to its last checkpoint, or to its start. An object without a character motor returns to where the scene places it.

## In the game

- It triggers by itself when its object dies. A second death during the delay changes nothing.
- **Action:** Execute, which triggers it without waiting for a death, after the delay.
- **Event:** On Executed.
- With a Kill Zone in Kill mode, it decides what happens next: without a Death Action, a killed character stays dead where it is.

## Limitations

- A disabled object cannot be re-enabled yet.
- No visual or sound effect on death.
