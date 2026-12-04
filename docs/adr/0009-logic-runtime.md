# ADR 0009 — Logic runtime: dispatch, Wait, custom events, limits

Date: 2026-12-04. Status: accepted. Second slice of lot L3 (primitive P-LOGIC-RUNTIME), after ADR 0008 and `docs/specs/HYDRO_LOGIC.md` §8.

## Context

ADR 0008 defined logic sheets and their checks; no rule runs. Links (ADR 0006) already run in the game: behaviors announce `BehaviorEvent`s, gathered in `Last`; links turn them into `ActionRequest`s, which behaviors read at the next physics step (`FixedUpdate`). Timers count fixed-step time, so they behave the same at any frame rate and stop when Play is paused.

This slice runs rules in Play; the exported game embeds the same runtime. Studio shows nothing new: editing rules is L4.

## Decision

### Where rules run

- `engine-runtime` gains `behaviors/logic.rs`. An object whose scene data has a `Logic` sheet gets, at spawn (in any world, the editor's included), a `LogicSheet` component (its rules, compiled) and its variables, set to their defaults. The same goes for the copies a Spawner makes: each copy has its own variables, nothing is shared.
- Targets are resolved at spawn, as for links: `"self"` is the object, an ID is the object of the scene with that ID.
- One system, `run_rules`, runs in `Last`, after `run_links`. Links of an event run before its rules.

### A rule that cannot run is skipped

- At spawn, each rule is compiled. A rule is skipped, counted and named when `logic::problems` reports a problem inside it, or when it cannot be compiled (for example it uses a variable of a type this version does not know: the checks now report that inside the rule). A skipped rule runs no part of itself. The other rules of the sheet run.
- Every operation of the registry has a runtime handler, and the runtime handles nothing the registry lacks: a test compares the two, as for the catalog and the links.

### Order

- Events are taken in the order they came. For one event, sheets run in the order their objects were spawned (a counter given at spawn, so a Spawner copy comes after the objects of the scene), then rules in the order of the sheet, then actions in the order of the rule.
- A variable is written as soon as its action runs: a later action, and a later rule for the same event, sees the new value.
- Actions asked of behaviors (`component.action`) become `ActionRequest`s in that order, read at the next physics step like the actions of links.

### Wait

- New action `wait`: `{"op": "wait", "seconds": <expression>}`. The rest of the rule is kept on the owner's `LogicSheet` and runs once that much game time has passed. Game time is counted in `FixedUpdate`, as timers do: the same at 30, 60 and 144 frames per second, stopped while Play is paused. The game never waits: other rules and behaviors go on.
- The rest of a rule ends with its owner. It lives in the owner's component, so a despawn, a scene restart (`GameFlow` restart) or the end of Play drops it; nothing runs for an object that is gone.
- Re-entry: while a rule waits, a new event for it is ignored and counted. Other policies (restart, several at once) come later.
- A negative or non-finite duration is a run-time error (below).

### Custom events

- A sheet may declare events it receives: `"events": [{"id": uuid, "name": "Opened"}]`. Names are labels; rules use the ID. The list is optional, so the sheet format stays at version 1.
- New event `event.received`: `{"op": "event.received", "event": id}`, a rule of the sheet that declares it.
- New action `event.send`: `{"op": "event.send", "target": "self" | id, "event": id}`. The checks report a target without a sheet, or a sheet that does not declare that event.
- No payload in this slice: an event carries nothing. Payloads are deferred, so capability D3-CORE-03 stays partial.
- A refused sheet now also includes: `events` that is not a list, an event without a valid ID or a name, two events with the same ID.

### Limits

- Events sent by rules go into a queue handled in the same frame, first in first out. A frame handles at most `MAX_CUSTOM_EVENTS_PER_FRAME` (256) of them. What is left is dropped: the rule that sent the first dropped event is reported once per frame it happens, with a counter, and the game goes on. A loop of custom events is cut this way. Waits that end and events of behaviors are never dropped: only sent events can loop within a frame.
- A loop through behaviors (a rule asks an action whose behavior announces an event that starts the rule again) goes around once per physics step, as links do today.

### Run-time errors

- A run-time error never stops the game. Division by zero, a whole number that overflows, a value of the wrong type, a negative Wait: the rest of that rule stops, the error is reported with the object, the rule and the action, once with a counter, and the other rules go on.
- Reports go into a `LogicReport` resource (what Studio's console will show in L4) and a warning in the log. `LogicStats` counts rule runs, skipped rules, ignored re-entries, dropped custom events and errors.

## Consequences

- `engine-core` `logic`: the operations `wait`, `event.received` and `event.send`, the `events` list, and a pure evaluator of conditions and expressions on variables (`logic::Values`). The runtime only resolves objects and talks to behaviors.
- HECT tests in the `fps-modern` draft: HECT-LOG-010 (rules run in a stable order), HECT-LOG-012 (a loop of events is cut and reported), HECT-LOG-013 (Wait does not block the game and is cancelled with its owner).
- The matrix moves on the runtime and HECT axes of the rows these tests prove. Nothing can be built in Studio yet, so the Studio and no-code axes do not move.
- Links are not converted: a scene keeps its links and may also have rules.
