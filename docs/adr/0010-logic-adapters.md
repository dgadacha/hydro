# ADR 0010 — Logic adapters: On Start, Trigger Enter and Exit, unavailable operations

Date: 2026-12-04. Status: accepted. Third slice of lot L3 (primitive P-LOGIC-ADAPTERS, first part), after ADR 0009 and `docs/specs/HYDRO_LOGIC.md` §7.

## Context

Rules (ADR 0009) react to the events of the built-in behaviors and to custom events. Three things a game needs have no rule form: something that happens when an object appears, something entering or leaving a zone, and a way to say that an operation exists in Hydro's design but not in this build. The spec asks that an operation whose system is missing be shown as unavailable, never simulated.

What already has a rule form, through `component.action` on catalog actions, and gets no second way: restarting and ending the game (`GameFlow` restart and end), activating and deactivating an object (`Transform` activate and deactivate). A cargo test of ADR 0009 restarts the game from a rule.

## Decision

### In this slice

- **On Start** (`object.started`): `{"op": "object.started"}`. It runs once for each sheet spawned: when the scene loads, for each Spawner copy, and again after a restart (the objects are spawned again). An object inactive in the scene gets its On Start too: as for behaviors, an inactive object is hidden and without collisions, not stopped (`activation.rs`). On Start runs in the first frame of rules after the spawn, before the events of that frame. It is never cut by the limit of custom events.
- **Trigger Enter and Exit** (`trigger.entered`, `trigger.exited`): `{"op": "trigger.entered", "source": "self" | id}`. The source is an object whose Collider is a sensor. The checks report a source without a Collider, or with a solid one: a character touching a wall makes and breaks contact from one step to the next, so "once each" cannot hold there. Collisions on solid bodies are a later slice.
  - The sensor of a source gets the flags that make the physics engine report what crosses it (`trigger_bundle`, the same as Kill Zones and Checkpoints). Nothing changes for other sensors or for the character motor.
  - What enters: an object with an enabled collider that is not itself a sensor and belongs to a body that moves (a character, a dynamic or a kinematic body). A static object, like the floor a zone rests on, never enters: it would fire Enter the moment the game starts. An object with a Collider and no body counts as static: to make it enter triggers, give it a kinematic or dynamic RigidBody. A trigger carried by another object (a bite under a zombie) does not enter other triggers. Filtering by layer (`affects`, as zones do) is deferred.
  - The runtime keeps what is inside each trigger: an Exit only follows an Enter of the same pair, so each crossing gives exactly one of each.
  - Exit fires when what was inside leaves, is deactivated or is destroyed inside. It does not fire when the trigger itself is deactivated or destroyed: its object is off, its rules with it.
  - The physics step announces `TriggerTouch` messages after `PhysicsSet::Writeback`, as Interactables do; the rules read them in `Last`. They are not `BehaviorEvent`s, which carry the words of the catalog for links and the console. A restart clears them with the other messages.
- **Order**, extending ADR 0009: in a frame, waits that are over, then On Start, then behavior events, then trigger touches in the order the physics engine reported them, then custom events.
- **Unavailable operations**: an entry of the registry may be marked unavailable, with the reason, so that an editor can list it greyed out. The checks report its use (“Play Sound is not available in this version of Hydro: it has no audio yet.”), keep its fields as they are without checking them, and the rule is skipped. The test that compares the registry with the runtime only looks at available operations. The first one is `audio.play` (Play Sound). The ID and the shape of an unavailable operation are not a commitment of the format: they may change when the system arrives.

### Out of this slice

- Setting a property of a component from a rule: components have no typed property access at run time yet.
- Collisions between solid bodies, and filtering triggers by layer.
- The P-LOGIC-ADAPTERS primitive is not finished: these remain, and the catalog of the spec (input, animation completed, UI) grows with the systems.

## Consequences

- `engine-core` `logic`: the operations `object.started`, `trigger.entered`, `trigger.exited` and the unavailable `audio.play`; `OperationInfo` gains `unavailable: Option<&str>`.
- `engine-runtime`: `TriggerTouch`, `TriggerContents` (what is inside each trigger), the flags on sources, On Start in `run_rules`; a restart clears the messages and the contents.
- HECT tests in the `fps-modern` draft: HECT-LOG-021 (an unavailable operation is reported and its rule skipped, the others run) and HECT-LOG-022 (Trigger Enter and Exit fire once each at 30, 60 and 144 frames per second).
- Matrix: D3-LEVEL-03 gets the Enter and Exit evidence and stays partial (its "once" mode is not done).
- D3-PLAY-11 (pickups) gets runtime evidence: a sensor whose Enter rule adds to a score and deactivates itself is collected once. It stays partial: nothing restores a pickup after a load.
