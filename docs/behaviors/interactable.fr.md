# Interactable

Identifiant : `hydro.interactable`, version 1. Catégorie : Gameplay.

Quelque chose que le joueur peut utiliser : un bouton, un levier. Ce que cela déclenche se décide par ses [liaisons](links.md). Il ne cohabite pas avec Character Motor, First Person Controller, Kill Zone, Checkpoint ni Collectible.

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Mode | `mode` | Press | Press ou Trigger |
| Range | `range` | 2 m | plus grand que 0 ; ne sert qu'en mode Press |

## Modes

- **Press** : le joueur appuie sur E à portée. La distance est mesurée entre l'origine du joueur et celle de l'objet. Un appui utilise une seule chose, la plus proche. Garder E enfoncé ne compte pas comme un nouvel appui. Aucun collider n'est nécessaire.
- **Trigger** : un personnage entre dans son collider, qui devient un déclencheur. Chaque entrée compte. Il faut un Collider sur l'objet, sinon rien ne se passe.

**Événement :** On Interact.

## Limites

- Pas de texte d'invite à l'écran : il n'y a pas encore d'interface de jeu, et le champ « prompt » de la spécification n'existe donc pas.
- Le joueur n'a pas besoin de regarder l'objet, seulement d'être à portée.
- La touche E n'est pas réglable.
