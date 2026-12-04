# ADR 0014 — Real-time Waits

Date: 2026-12-04. Status: accepted. Seventh slice of lot L3 (primitive P-TIME, second part), after ADR 0013.

## Context

A Wait in a rule counts game time (ADR 0009): it stops while the game is paused or ended and follows the time scale. ADR 0012 gave timers a real-time clock, not Waits. A rule that pauses the game cannot wait a moment and resume it, nor show a message for two seconds of a slow motion, without a separate Timer object.

## Decision

- The Wait action gains `clock`, with the words of the Timer: `game` (default, as before) or `real`. A sheet without it reads as before.
- A real-time Wait counts every frame: it goes on while the game is paused, ended or slowed down, and stops while Studio pauses and during the splash. A frame longer than the catch-up limit of game time (4 steps) counts as that limit. It is the clock of real-time timers, counted in `Update`.
- The rest of its rule runs in the frame's rules (`Last`), as for a game-time Wait: what it asks of a behavior while the game is paused waits for the next fixed step (ADR 0012).
- It ends on a frame: at 30 frames per second it may end up to one frame later than a game-time Wait.
- A rule that waits, whatever the clock, does not start again until it is done (ADR 0009). Destroying the object, or restarting the game, drops it.
- The checker reports a `clock` that is neither `game` nor `real`; the runtime skips that rule.

## Out of this slice

- An editor for Waits in Studio (L4): rules are written in the scene file.

## Consequences

- `engine-core`: the check of `clock` on Wait.
- `engine-runtime`: a clock on `Waiting`; game-time Waits counted at the fixed step, real-time ones in `Update`, with the delta of real-time timers.
- HECT test in the `fps-modern` draft: HECT-TIM-005 (a real-time Wait resumes a paused game after its time, while a game-time Wait holds, at 30, 60 and 144 frames per second).
- Matrix: D3-CORE-01 gets the evidence; its gap no longer names real-time Waits.
