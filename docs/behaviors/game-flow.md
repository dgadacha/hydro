# Game Flow

Identifier: `hydro.game_flow`, version 1. Category: Gameplay.

Ends and restarts the game. It has no properties: it is driven by links, for example the player's Health › On Died → Game Flow › End Game, then → Game Flow › Restart.

- **Actions:**
  - **End Game** freezes the game: physics, behaviors, keys and mouse stop. Rendering and the UI continue, so an end text can be shown (link to Show on a UI Text). This is not Studio's Pause.
  - **Restart**, Delay parameter in seconds: restarts the scene from the beginning, as it was at launch, with the same objects. A second request during the wait is ignored. The end state is cleared on restart.
- The delay counts in game time: it keeps running during End Game and stops during Studio's Pause.
- The request belongs to the game, not to the object: it happens even if the object that made it is destroyed in the meantime.
- On restart, pending events and actions are discarded: nothing from the old game reaches the new one.
- During Play, the inspector shows "Ended" and "Restart In".

Limitations:

- No end or restart event yet: to chain steps, link the same event to several actions.
- The pointer stays captured after End Game: Esc releases it.
- A single level: Restart restarts the current scene; there is no switching to another scene.
