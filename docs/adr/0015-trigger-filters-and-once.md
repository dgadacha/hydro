# ADR 0015 — Trigger filters and rules that run once

Date: 2026-12-04. Status: accepted. Eighth slice of lot L3 (primitives P-LOGIC-ADAPTERS and P-TAGS), after ADR 0014.

## Context

Trigger Enter and Exit fire for whatever moves through the trigger (ADR 0010): the player, an enemy, a crate. A rule cannot say "only the player" or "only the objects tagged key", as the Kill Zone and the Checkpoint can with Affects. And a rule runs on every event: a trigger that opens a door once needs a variable and a condition.

## Decision

### Filters on Trigger Enter and Exit

- `affects`: `anything` (default), `player` or `enemy`, the words and the meaning of the Kill Zone's Affects: the layer of the object that crosses, set by its Collider. It is read through the same type as the Kill Zone's.
- `tag`: a tag name; only an object that has this tag counts. Checked as any tag name (ADR 0011).
- Both may be given: both must hold.
- The layer and the tags are those of the visitor when it entered. They are kept with what is inside the trigger, so the Exit of a visitor destroyed or deactivated inside is filtered the same way, and a tag removed while inside does not change it.

### Rules that run once

- A rule gains `once` (a boolean, default false). Once its actions have started, it never runs again in this game. This is for every event, not only triggers.
- What does not spend it: an event whose filters do not match, a false condition, a run refused because the rule still waits. What spends it: the start of its actions, even if one of them fails or waits.
- Each object has its own: every Spawner copy runs its rule once. Restart gives it back.
- A rule with `once` has no link form: the conversion to links refuses it, so it never becomes a link that runs every time.
- A `once` that is not a boolean is reported by the checker and its rule is skipped.

### Out of this slice

- A cooldown (run again after a delay).
- Named collision layers (P-LAYERS, L6): the three layers of today are used as they are.
- The rule editor in Studio (L4).

## Consequences

- `engine-core`: the checks of `affects`, `tag` and `once`; `links_from_rules` refuses `once`.
- `engine-runtime`: `TriggerTouch` carries the visitor's layer and tags, kept in `TriggerContents` from Enter to Exit; the touch trigger matches its filters; a rule keeps whether it has run.
- HECT test in the `fps-modern` draft: HECT-LOG-024 (a trigger rule filtered on the player's layer or tag runs, one filtered on another does not, and a once rule runs on the first crossing only, at 30, 60 and 144 frames per second).
- Matrix: D3-LEVEL-03 gets the evidence and stays partial: no cooldown, no rule editor.
