# Kill Zone

Identifiant : `hydro.kill_zone`, version 1. Catégorie : World.

Un volume où un personnage ne doit pas rester : un trou, le vide sous un niveau. Il a besoin d'un Collider, qui devient un déclencheur : la zone se traverse, même si « Sensor » n'est pas coché.

## Propriétés

| Propriété | Clé | Défaut | Effet |
| --- | --- | --- | --- |
| Mode | `mode` | Respawn | le seul mode : le personnage est remis à son dernier Checkpoint, ou là où la scène le place s'il n'en a atteint aucun |

## Dans le jeu

- Concerne les objets qui ont un Character Motor.
- Le personnage est remis à l'arrêt : sa vitesse repart de zéro.
- Événement : On Entered, quand un personnage entre.

## Limites

- Ne concerne pas les corps physiques ordinaires (Rigid Body).

## Affects

La propriété **Affects** (`affects`) dit à quels personnages il réagit : Anything (défaut), Player ou Enemy. Elle compare avec la couche (**Layer**) du Collider du personnage. Un First Person Controller est toujours sur la couche Player.
