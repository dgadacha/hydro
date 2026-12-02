# Purchasable

Identifier: `hydro.purchasable`, version 1. Category: Gameplay.

Something bought with points: a door, a weapon on a wall, ammo. The points are the [Score](score.md) of another object, the Wallet.

| Property | Key | Default | Rule |
| --- | --- | --- | --- |
| Price | `price` | 1000 | points taken when bought, 0 or more |
| Wallet | `wallet` | none | the object whose Score is spent; required to play |
| Once | `once` | yes | bought once only; off: bought again and again |

- **Action:** Buy. If the Wallet's Score has at least Price, Price is taken from it and On Purchased is announced, in one step. Otherwise nothing is taken and On Refused is announced.
- **Events:** On Purchased, On Refused.
- Once bought with **Once** on, Buy does nothing more.
- Two purchases asked in the same step cannot spend the same points: they are handled one after the other.
- During Play, the inspector shows "Bought".

## Example: a door that costs 1000 points

On the door: an [Interactable](interactable.md) (Prompt `E  OPEN DOOR  1000`), a Purchasable (Price 1000, Wallet: the object with the player's points) and a [Mover](mover.md). Links:

- **Interactable › On Interact** → **Door › Purchasable › Buy**;
- **Purchasable › On Purchased** → **Door › Mover › Open**, and → **Door › Interactable › Disable** (the prompt goes);
- **Purchasable › On Refused** → a "NOT ENOUGH POINTS" UI Text › Show, if you want one.

The points: a Score with Initial 500 on an object "Points"; **Weapon › On Hit** → Points › Score › Add 10, **Wave Director › On Enemy Killed** → Add 100.

## Limitations

- The price is not written in the prompt by itself: write it in the Interactable's Prompt.
- One currency per Purchasable: the Score of its Wallet.
