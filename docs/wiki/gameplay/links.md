# Links: When This Happens, Do That

[Home](../../index.md) › Bringing the Game to Life

Behaviors talk to each other through **links**. A link connects an **event** of one object to an **action** of another object:

> When the **crate** dies (Health › On Died), **Game** ends the game (Game Flow › End Game).

No code, no graph: each link is one line in the inspector.

![Three links on the death of a crate](../images/crate-links.png)

## Create a Link

1. Select the object whose event you want to use (the crate).
2. In the inspector, under the behavior that announces the event (Health), open **Events**.
3. Click **+** to the right of the event (On Died).
4. A window opens. On the left, choose the target object; its actions appear on the right, each with what it does. Click the action (Game Flow › End Game).

The objects are listed in three parts: **This Object** (the one holding the link, already chosen, for a door that opens itself), **Behaviors** (the objects whose behaviors have actions of their own: a Score, a Game Flow, a UI Text), and **All Objects**, with their groups, as in the object list. Type in the search field to find an object by its name, one of its groups or one of its behaviors: "game", "win", "score".

The link appears under the event: "Game ▸ Game Flow ▸ End Game".

## Parameters

Some actions have a number to set: the amount of points for **Add**, the damage for **Damage**, the delay for **Restart**. It is shown under the link. Its starting value is 1.

## Several Actions for One Event

An event can have as many links as you need. They run **from top to bottom**.

- To change the order: hover over a link, then use the ↑ ↓ arrows; or right-click › **Move Up** / **Move Down**.
- To replace the action: click the link text and choose another one.
- To remove it: the **−** button, or right-click › **Remove Link**.

## What Can Be Linked

| Behavior | Events | Actions |
| --- | --- | --- |
| Health | On Damaged, On Healed, On Died | Damage, Heal, Kill, Revive |
| Score | On Changed | Add, Reset |
| Timer | On Finished | Start, Stop, Reset |
| Weapon | On Fired, On Hit, On Reloaded | Fire, Reload, Refill, Add Ammo |
| Contact Damage | On Hit | |
| Death Action | On Executed | Execute |
| Collectible | On Collected | |
| Interactable | On Interact | Enable, Disable |
| Purchasable | On Purchased, On Refused | Buy |
| Kill Zone | On Entered | |
| Checkpoint | On Reached | |
| Mover | On Opened, On Closed | Open, Close, Toggle |
| Spawner | On Spawned | Spawn |
| Wave Director | On Wave Started, On Wave Cleared, On Enemy Killed, On Victory | Start |
| Animator | On Finished | Attack, Hit |
| Game Flow | | End Game, Restart |
| UI Text | | Show, Hide |
| Any object (on its Transform) | | Activate, Deactivate |

## When a Link Does Not Work

A link that cannot run shows a **warning triangle**; hover over it to see why: target deleted, behavior removed or turned off, loop of links… It is never deleted for you and it does not stop you from playing: it is simply ignored.

## Good to Know

- An action runs only once per event, whatever the frame rate.
- A loop (A triggers B, which triggers A) does not block the game: it runs one round per simulation step.
- Duplicating an object duplicates its links.
- Removing a behavior removes its links.

For details: the [links reference page](../../behaviors/links.md).
