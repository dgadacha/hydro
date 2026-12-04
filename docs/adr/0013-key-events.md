# ADR 0013 — Key events in rules

Date: 2026-12-04. Status: accepted. Sixth slice of lot L3 (primitive P-LOGIC-ADAPTERS, input), after ADR 0012.

## Context

Rules react to behaviors, custom events, On Start and triggers, but not to the player's keys. A game cannot open a pause menu from a key, resume from it, or restart after End Game when a key is pressed. The keys a game sees are the actions of the action map (move, jump, sprint, crouch, interact), bound to physical key positions; the map is fixed in code (P-INPUT, lot L6, makes it editable).

## Decision

### Two events: Key Pressed and Key Released

- `input.pressed` (Key Pressed) and `input.released` (Key Released). Their field `action` names an action of the map, never a key: `forward`, `backward`, `left`, `right`, `jump`, `sprint`, `crouch`, `interact`, `pause`. The list lives in `engine-core` for the checker; a runtime test checks that each name has keys in the map.
- A new action, `pause`, bound to P. Escape is not used: the exported game gives the pointer back with it, and Studio keeps it to itself while playing.
- Edges are those of the action, not of its keys. Pressed when the first of its keys goes down, Released when the last one goes up: crouch held with C then Ctrl says Pressed once and Released once.
- A key pressed and released within one frame says Pressed then Released. A key held down does not repeat. When the game loses the keyboard (focus lost), held actions say Released.

### When they fire: the field `while`

- Keys are read every frame, in `Last`, with the other events of rules, so they reach rules while the game is paused or ended. They are not read while Studio pauses or during the splash, as real-time timers: a key tapped then says nothing, and one still held when the game goes on says Pressed then.
- The field `while` says in which state of the game the event fires: `running` (default: neither paused nor ended), `paused` (paused by Pause Game, not ended), `always`. The state is the one at the start of the frame's rules: Pause Game asked by one rule does not change it for the next rule of the same press.
- So one key pauses and resumes with two rules, Key Pressed Pause while running → Pause Game, and Key Pressed Pause while paused → Resume Game, without a variable. A rule on a gameplay key stays quiet during a pause by default.
- What a rule asks of a behavior while paused waits for the next fixed step, as written in ADR 0012: five presses during the pause that each ask an action give five actions at Resume.

### Out of this slice

- Held and Is Action Down (a key kept down), the mouse buttons, and gamepads (P-INPUT).
- Editing the action map, and Escape as a pause key.
- The rule editor in Studio (L4): rules are written in the scene file.

## Consequences

- `engine-core`: the two operations and the list of key actions; the checker reports a missing or unknown action and an unknown `while`.
- `engine-runtime`: `ActionMap.pause`; `ActionEdges`, the actions that went down or up this frame, computed in `PreUpdate`; a `Key` trigger in rules, matched in `run_rules` against the game state of the frame.
- HECT test in the `fps-modern` draft: HECT-LOG-023 (a key pauses the game and the same key resumes it, once per press, at 30, 60 and 144 frames per second).
- P-INPUT keeps remapping, Held, the mouse and gamepads; its reason no longer says games cannot react to their keys.
- Matrix: D3-CORE-01 gets the runtime and HECT evidence and stays partial: the exported game is not tried and no editor writes these rules.
