# Mover

Identifiant : `hydro.mover`, version 1. Catégorie : World.

Déplace son objet d'un décalage puis le ramène, en douceur : une porte qui coulisse, un pont qui descend, un mur secret. Il est piloté par des [liaisons](links.md).

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Offset | `offset` | 0, 4, 0 m | où va l'objet une fois ouvert, depuis son départ, dans l'espace de son parent |
| Duration | `duration` | 1 s | plus grand que 0 |

- **Actions :** Open (aller au décalage), Close (revenir), Toggle (ouvrir s'il est fermé ou se ferme, fermer sinon). Demander ce qu'il fait déjà ne change rien.
- **Événements :** On Opened et On Closed, une fois à chaque arrivée.
- Un mouvement démarre et finit lentement. Il peut repartir en sens inverse en cours de route, depuis là où il est.
- Il reste solide pendant son mouvement, et pousse ce qui est sur son chemin comme n'importe quel mur.
- Pendant Play, l'inspecteur affiche « Open » et « Moving ».

## Exemple : une porte qui monte

Sur la porte : un **Interactable** (Prompt `E  OUVRIR`) et un **Mover** (Offset 0, 4, 0). Liaison **Interactable › On Interact** → **Door › Mover › Open**.

## Limites

- Il se déplace en ligne droite, sans rotation : une porte qui pivote n'est pas encore possible.
- Un personnage debout sur une plateforme en mouvement n'est pas emporté.
