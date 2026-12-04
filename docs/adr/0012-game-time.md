# ADR 0012 — Game time: pause, time scale, real-time timers

Date: 2026-12-04. Status: accepted. Fifth slice of lot L3 (primitive P-TIME, first part), after ADR 0011.

## Context

Game time is the fixed step (60 Hz, at most 4 steps a frame): physics, behaviors, timers and Waits count it. Three things stop it today, each its own way:

- Studio's Pause and the splash pause `Time<Virtual>`: everything stops, the restart delay too.
- End Game (`GameFlow` end) stops the fixed steps and the view, but frames keep drawing and the restart delay keeps counting.

A game cannot pause itself for a menu, slow time down, or count time that goes on while it is paused.

## Decision

### Pause Game and Resume Game

- Two new actions of Game Flow: `pause` (Pause Game) and `resume` (Resume Game), for links and rules alike.
- A paused game is frozen as an ended one: no fixed step (physics, behaviors, keys of the player, game timers, Waits), no view turning, frames still drawn. It is its own flag: Resume does not lift End Game, Studio's Resume does not lift the game's pause, and the game's Resume does not lift Studio's Pause. Restart lifts the pause.
- The requests are read every frame, in the order they were asked, so Resume works while no fixed step runs. Pause takes effect at the end of the next fixed step: the other actions asked with it, read at that step, still happen, at any frame rate. As for End Game, the fixed steps already owed by that frame still run (at 30 frames per second, up to one more). Pause then Resume in one rule leaves the game running.
- Keys and the mouse are read frame by frame: a key tapped or a mouse moved during the pause is not played after it.
- What is asked while paused waits: requests stay until the next fixed step, as under End Game.
- Nothing of the game runs while paused but rules started by real-time timers (below) and the restart delay. Without a real-time timer or a restart, a paused game cannot be resumed in this slice: rules have no event for keys yet.

### Real-time timers

- Timer gains `clock`: `game` (default, as before) or `real`. A real-time timer counts every frame: it goes on while the game is paused, ended or slowed down, and stops while Studio pauses and during the splash.
- Its Start, Stop and Reset are read every frame too. A frame longer than the catch-up limit of game time (4 steps) counts as that limit, as game time does after a stall.
- It finishes on a frame, not on a step: at 30 frames per second it may finish up to one frame later than a game timer would.

### Time scale

- A third action of Game Flow: `setTimeScale` (Set Time Scale), parameter `scale`. 1 is normal speed, 0.5 half speed, 2 double. It is kept between 0.1 and 4; a value that is not a number is ignored. Game time and the restart delay follow it; real-time timers do not.
- The catch-up limit stays at 4 fixed steps per frame whatever the scale: it applies to scaled time. So a speed-up past what 4 steps a frame allow is not reached: at 30 frames per second, 2 is the most.
- Restart sets the scale back to 1.

### Out of this slice

- Rule events for keys, so that a key opens a pause menu (P-LOGIC-ADAPTERS, input).
- Waits in real time.
- Freezing animations: they play on the frame's game time, so they keep moving while the game is paused, and follow the time scale. No audio yet.

## Consequences

- `engine-core`: `TimerData.clock`, the Timer field Clock and the three Game Flow actions in the catalog. Studio's inspector and links show them; the manual is updated.
- `engine-runtime`: pause and scale in `GameFlowState`, read in `Update`, applied in the fixed step; `game_runs` false while paused; real-time timers counted in `Update`; the scale set on `Time<Virtual>`, whose catch-up limit applies after it.
- HECT tests in the `fps-modern` draft: HECT-TIM-003 (a paused game stops game timers and Waits and keeps real-time ones, at 30, 60 and 144 frames per second) and HECT-TIM-004 (a time scale of 0.5 slows game time; a scale of 4 never runs more than 4 steps a frame; speeding up is proven by cargo tests).
- Matrix: D3-CORE-01 gets the runtime and HECT evidence and stays partial: no key opens a pause yet. The export axis does not move.
