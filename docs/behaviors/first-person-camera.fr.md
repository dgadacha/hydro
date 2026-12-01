# First Person Camera

Identifiant : `hydro.first_person_camera`, version 1. Catégorie : Camera. Se pose sur un objet qui a une Camera.

Place la caméra aux yeux d'une cible et la fait tourner avec la souris. La cible tourne avec la vue : « avancer » est toujours là où le joueur regarde.

## Propriétés

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Target | `target` | aucun | obligatoire : l'objet suivi, en général le joueur |
| Eye Height | `eyeHeight` | 1,65 m | hauteur des yeux au-dessus des pieds de la cible |
| Sensitivity | `sensitivity` | 1 | plus grand que 0 |
| Pitch Limit | `pitchLimit` | 85° | de 0 à 89° |

Le champ de vision se règle sur le composant Camera.

Les pieds de la cible sont pris à la moitié de la hauteur de son Collider sous son origine.

## Dans le jeu

- La caméra demande le pointeur. Dans Studio, un clic dans le viewport le capture ; Échap, Stop, Pause ou un changement de fenêtre le rendent. Dans un jeu exporté, Échap le rend et un clic le reprend.
- Tant que le pointeur n'est pas capturé, la souris ne fait pas tourner la vue.
- Pas de roulis.

## Avant Play

Play est refusé, avec un message, si la cible n'est pas choisie ou si elle a été supprimée.
