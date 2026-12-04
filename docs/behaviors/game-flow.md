# Game Flow

Identifier: `hydro.game_flow`, version 1. Category: Gameplay.

Ends, pauses, slows down and restarts the game. It has no properties: it is driven by links, for example a Timer's On Finished → Game Flow › End Game, then → Game Flow › Restart.

- **Actions:**
  - **End Game** freezes the game: physics, behaviors, keys and mouse stop. Rendering and the UI continue, so an end text can be shown (link to Show on a UI Text). This is not Studio's Pause.
  - **Pause Game** freezes the game as End Game does, until **Resume Game**. Resume Game does not lift End Game, and Studio's Resume does not lift Pause Game. While paused, only real-time [Timers](timer.md) and a restart go on: a Real Time timer can resume the game.
  - **Set Time Scale**, Scale parameter: game time goes Scale times as fast (0.5 slow motion, 1 normal, up to 4). Kept between 0.1 and 4. Real-time timers are not affected. A frame still runs at most 4 simulation steps, so at 30 frames per second 2 is the fastest reached.
  - **Restart**, Delay parameter in seconds: restarts the scene from the beginning, as it was at launch, with the same objects. A second request during the wait is ignored. The end, the pause and the time scale are cleared on restart.
- The delay counts in game time: it keeps running during End Game and Pause Game, follows the time scale and stops during Studio's Pause.
- Pause Game takes effect after the simulation step that follows it: the actions asked with it still happen. Actions asked while the game is paused wait for Resume Game.
- The request belongs to the game, not to the object: it happens even if the object that made it is destroyed in the meantime.
- On restart, pending events and actions are discarded: nothing from the old game reaches the new one.
- During Play, the inspector shows "Ended" and "Restart In".

Limitations:

- No end or restart event yet: to chain steps, link the same event to several actions.
- Links have no key event. Rules have one (Key Pressed on the Pause key, P), but Studio cannot edit rules yet: they are written in the scene file. From Studio, use a Real Time timer to resume.
- Animations keep playing while the game is paused.
- The pointer stays captured after End Game: Esc releases it.
- A single level: Restart restarts the current scene; there is no switching to another scene.
