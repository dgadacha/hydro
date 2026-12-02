# Interactable

Identifiant : `hydro.interactable`, version 1. Catégorie : Gameplay.

Quelque chose que le joueur peut utiliser : un bouton, un levier. Ce que cela déclenche se décide par ses [liaisons](links.md). Il ne cohabite pas avec Character Motor, First Person Controller, Kill Zone, Checkpoint ni Collectible.

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Mode | `mode` | Press | Press ou Trigger |
| Range | `range` | 2 m | plus grand que 0 ; ne sert qu'en mode Press |
| Prompt | `prompt` | `E  USE` | 60 caractères au plus ; mode Press ; vide n'affiche rien |

## Modes

- **Press** : le joueur appuie sur E à portée. La distance est mesurée entre l'origine du joueur et celle de l'objet. Un appui utilise une seule chose, la plus proche. Garder E enfoncé ne compte pas comme un nouvel appui. Aucun collider n'est nécessaire.
- **Trigger** : un personnage entre dans son collider, qui devient un déclencheur. Chaque entrée compte. Il faut un Collider sur l'objet, sinon rien ne se passe.

**Événement :** On Interact.

**Actions :** Enable et Disable. Désactivé, il ne peut plus être utilisé et son texte ne s'affiche plus : une porte déjà payée, un levier à usage unique. Enable le rend de nouveau utilisable.

## Invite

En mode Press, tant que le joueur peut l'utiliser (c'est le plus proche à portée), son **Prompt** s'affiche en bas au centre de l'écran, sur un fond sombre : `E  OUVRIR`, `E  PARLER`. Il disparaît quand le joueur s'éloigne. La police par défaut ne contient que les lettres sans accents.

Un objet caché ou désactivé (une porte ouverte, après **Transform › Deactivate**) ne peut plus être utilisé et n'affiche pas d'invite.

## Limites

- Le joueur n'a pas besoin de regarder l'objet, seulement d'être à portée.
- La touche E n'est pas réglable.
