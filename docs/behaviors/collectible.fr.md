# Collectible

Identifiant : `hydro.collectible`, version 1. Catégorie : Gameplay.

Un objet qu'un personnage ramasse en le touchant. Son collider devient un déclencheur. Il a besoin d'un Collider et ne cohabite pas avec Character Motor, First Person Controller, Kill Zone ni Checkpoint.

| Propriété | Clé | Défaut |
| --- | --- | --- |
| Consume | `consume` | oui : l'objet disparaît une fois ramassé |

- **Événement :** On Collected, une seule fois, même si l'objet reste en place.
- Ramassé et consommé, l'objet est caché et son collider coupé ; il existe toujours, donc ce qui le désigne reste valide.
- Ce qu'il rapporte se règle dans la [liaison](links.md) : On Collected → Score ▸ Add.

Limites : tout personnage le ramasse (pas de masque de cible) ; il ne réapparaît pas.

## Affects

La propriété **Affects** (`affects`) dit à quels personnages il réagit : Anything (défaut), Player ou Enemy. Elle compare avec la couche (**Layer**) du Collider du personnage. Un First Person Controller est toujours sur la couche Player.
