# Event → Action Links

When a behavior on one object announces an event, a link requests an action from a behavior on another object. Example: when this coin is picked up, add 1 to the score of "Game".

This is not a visual scripting language: a link connects one event to one action, with fixed parameters.

## In the inspector

Every behavior that announces events has an **Events** section. The "+" button to the right of an event opens the list of objects that have at least one action, then their actions. The link appears under the event, with its parameters and a "−" button to remove it. Clicking the link itself reopens the same list: choosing another action replaces it in place, in one undo step, keeping the parameters the new action also has.

Links on the same event run from top to bottom. When hovering a link, two arrows move it up or down; the context menu also offers Move Up, Move Down and Remove Link. A move is undone in one step.

A link that will not run shows a warning and says why: target deleted, behavior removed, unknown action, missing parameter, source behavior disabled, loop. It is never deleted for you and it does not block Play.

## Available events and actions

| Behavior | Events | Actions |
| --- | --- | --- |
| Health | On Damaged, On Healed, On Died | Damage (amount), Heal (amount), Kill, Revive |
| Kill Zone | On Entered | |
| Checkpoint | On Reached | |
| Score | On Changed | Add (amount), Reset |
| Collectible | On Collected | |
| Timer | On Finished | Start, Stop, Reset |
| Death Action | On Executed | Execute |
| Interactable | On Interact | Enable, Disable |
| Purchasable | On Purchased, On Refused | Buy |
| Weapon | On Fired, On Hit, On Reloaded | Fire, Reload, Refill, Add Ammo |
| Contact Damage | On Hit | |
| Mover | On Opened, On Closed | Open, Close, Toggle |
| Spawner | On Spawned | Spawn |
| Wave Director | On Wave Started, On Wave Cleared, On Enemy Killed, On Victory | Start |
| Animator | On Finished | Attack, Hit |
| Game Flow | | End Game, Restart (delay) |
| UI Text | | Show, Hide |
| Any object (on its Transform) | | Activate, Deactivate |

A test compares this list with what the game actually announces and executes, in both directions.

## In the scene file

An object's links are in its `Bindings` component, in the order they run. This component is not in Add Component and disappears when the object has no links left.

```json
"Bindings": {"links": [
  {"component": "Collectible", "event": "collected",
   "target": "<uuid>", "targetComponent": "Score", "action": "add",
   "parameters": {"amount": 1}}
]}
```

Everything is referenced by stable identifier. An identifier this version of the engine does not know is kept on save.

## In the game

- A frame's events are collected at the end of the frame; their actions run on the next simulation step. So a link never changes the world while a system is iterating over it.
- An action runs exactly once per event, whatever the display rate.
- Several links on the same event run in list order.
- A loop of links runs one round per simulation step: the game does not hang. The inspector flags it.
- At most 256 actions per frame. Beyond that they are dropped and counted, with a single message in the log.
- Missing target, disabled target behavior or unknown action: the link is skipped, and the following ones run.

## Editing

- Removing a behavior removes its links.
- Duplicating an object follows the targets located inside the copy and keeps those outside it.
- Deleting the target is allowed; Undo makes the link valid again.
- A parameter is edited like a property, with Undo.

## Limitations

- Parameters are fixed numbers. The amount carried by an event (the damage received, for example) cannot be passed on yet.
- Links are made on one selected object at a time.
- Kill goes through damage: an active invulnerability blocks it.
