# Kill Zone

Identifiant : `hydro.kill_zone`, version 1. Catégorie : World.

Un volume où un personnage ne doit pas rester : un trou, le vide sous un niveau. Il a besoin d'un Collider, qui devient un déclencheur : la zone se traverse, même si « Sensor » n'est pas coché.

## Propriétés

| Propriété | Clé | Défaut | Effet |
| --- | --- | --- | --- |
| Mode | `mode` | Respawn | Respawn : le personnage est remis à son dernier Checkpoint, ou là où la scène le place s'il n'en a atteint aucun. Kill : il perd toute sa vie |

## Dans le jeu

- Concerne les objets qui ont un Character Motor.
- En mode Respawn, le personnage est remis à l'arrêt : sa vitesse repart de zéro.
- En mode Kill, le personnage qui a un Health meurt, une fois ; la suite dépend de ce qui réagira à sa mort. Un personnage sans Health est remis au point de réapparition, pour ne jamais tomber sans fin.
- Événement : On Entered, quand un personnage entre.

## Limites

- Ne concerne pas les corps physiques ordinaires (Rigid Body).

## Affects

La propriété **Affects** (`affects`) dit à quels personnages il réagit : Anything (défaut), Player ou Enemy. Elle compare avec la couche (**Layer**) du Collider du personnage. Un First Person Controller est toujours sur la couche Player.
