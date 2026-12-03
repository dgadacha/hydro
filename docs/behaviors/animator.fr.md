# Animator

Identifiant : `hydro.animator`, version 1. Catégorie : Rendering.

Joue les animations d'un modèle : repos, marche et course selon la vitesse du personnage ; attaque, coup reçu et mort quand une [liaison](links.md) le demande. Il se pose sur l'objet dont le **Mesh Renderer** affiche un modèle animé (`.glb` avec un squelette et des animations), comme le Body d'un zombie.

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Idle | `idle` | aucune | jouée quand le personnage est immobile |
| Walk | `walk` | aucune | jouée quand il se déplace |
| Run | `run` | aucune | jouée au-delà de Run Speed ; vide : Walk, jouée plus vite |
| Attack | `attack` | aucune | jouée une fois par l'action Attack |
| Hit | `hit` | aucune | jouée une fois par l'action Hit |
| Death | `death` | aucune | jouée une fois par l'action Die ; la dernière pose reste |
| Walk Speed | `walkSpeed` | 1,5 m/s | la vitesse pour laquelle le clip Walk a été fait |
| Run Speed | `runSpeed` | 4 m/s | au-delà, Run au lieu de Walk |
| Blend | `blend` | 0,2 s | fondu d'un clip au suivant |

- **Clips :** chaque menu liste les animations du modèle, avec leur nom dans le fichier. Une animation sans nom s'appelle `Animation0`, `Animation1`…
- **Le personnage** est l'objet le plus proche, en partant de celui-ci et en remontant par ses parents, qui a un Character Motor (sa vitesse).
- **Priorités :** la mort, puis Attack ou Hit jusqu'à leur fin, puis Run ou Walk quand il bouge (au-delà de 0,1 m/s), puis Idle. Une fois Die demandée, Death est jouée et plus rien n'est joué après.
- **Vitesse :** Walk est jouée plus ou moins vite selon la vitesse réelle, pour que les pieds ne glissent pas : à Walk Speed, elle est jouée telle quelle.
- **Actions :** Attack, Hit, Die. **Événement :** On Finished, quand Attack, Hit ou Death est allée au bout.
- Pendant Play, l'inspecteur affiche « Playing », le clip joué.

## Exemple : un garde qui tombe quand le joueur actionne un levier

Sur le **Body** du garde (l'objet qui a le modèle) : un Animator avec Idle et Death. Sur le levier, nommé **Lever** : un [Interactable](interactable.md) avec le Prompt `E  PULL`, et la liaison **Interactable › On Interact** → **Body › Animator › Die**. Le garde reste en Idle ; quand le joueur actionne le levier, il joue Death une fois et garde sa dernière pose.

## Limites

- La vue d'édition montre le modèle dans sa pose de repos : les clips ne jouent qu'en jeu.
- L'animation ne déplace pas le personnage : c'est son Character Motor qui le fait (le « root motion » est ignoré).
- L'action Die joue seulement le clip Death : elle n'arrête pas le personnage. Ce qui le déplace (Follow Target, Player Input) continue de le déplacer.
- On Finished ne dit pas quel clip s'est terminé : Attack, Hit et Death l'envoient tous les trois.
- Pas de mélange de deux clips à la fois (marcher en attaquant).
