# Purchasable

Identifiant : `hydro.purchasable`, version 1. Catégorie : Gameplay.

Quelque chose qu'on achète avec des points : une porte, une arme au mur, des munitions. Les points sont le [Score](score.md) d'un autre objet, le Wallet (porte-monnaie).

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Price | `price` | 1000 | points pris à l'achat, 0 ou plus |
| Wallet | `wallet` | aucun | l'objet dont le Score est dépensé ; obligatoire pour jouer |
| Once | `once` | oui | acheté une seule fois ; décoché : acheté encore et encore |

- **Action :** Buy. Si le Score du Wallet a au moins Price, Price y est pris et On Purchased est annoncé, en une seule étape. Sinon rien n'est pris et On Refused est annoncé.
- **Événements :** On Purchased, On Refused.
- Une fois acheté avec **Once** coché, Buy ne fait plus rien.
- Deux achats demandés au même moment ne peuvent pas dépenser les mêmes points : ils sont traités l'un après l'autre.
- Pendant Play, l'inspecteur affiche « Bought ».

## Exemple : une porte à 1000 points

Sur la porte : un [Interactable](interactable.md) (Prompt `E  OPEN DOOR  1000`), un Purchasable (Price 1000, Wallet : l'objet qui porte les points du joueur) et un [Mover](mover.md). Liaisons :

- **Interactable › On Interact** → **Door › Purchasable › Buy** ;
- **Purchasable › On Purchased** → **Door › Mover › Open**, et → **Door › Interactable › Disable** (le texte disparaît) ;
- **Purchasable › On Refused** → un UI Text « NOT ENOUGH POINTS » › Show, si vous en voulez un.

Les points : un Score avec Initial 500 sur un objet « Points » ; **Weapon › On Hit** → Points › Score › Add 10, **Wave Director › On Enemy Killed** → Add 100.

## Limites

- Le prix ne s'écrit pas tout seul dans le texte : écrivez-le dans le Prompt de l'Interactable.
- Une seule monnaie par Purchasable : le Score de son Wallet.
