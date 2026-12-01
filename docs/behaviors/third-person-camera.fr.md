# Third Person Camera

Identifiant : `hydro.third_person_camera`, version 1. Catégorie : Camera.

Développement suspendu depuis le 2026-12-01, avec le template Third Person (« Coming Soon ») : le composant reste disponible et testé.

Tourne autour d'une cible, par-derrière, à la souris. Elle se rapproche plutôt que de traverser un mur. Elle a besoin d'un composant Camera sur le même objet et ne cohabite ni avec First Person Camera ni avec Top Down Camera.

Elle ne fait que placer la caméra. Le personnage est déplacé par son Character Motor et tourné par un [Aim Controller](aim-controller.md).

## Propriétés

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Target | `target` | aucune | obligatoire : Play est refusé sans elle |
| Distance | `distance` | 4 m | plus grand que 0 |
| Height | `height` | 1,5 m | hauteur du point regardé au-dessus des pieds de la cible, comme Eye Height de First Person Camera |
| Damping | `damping` | 12 /s | plus grand que 0 ; plus haut, la caméra colle davantage |
| Collision Radius | `collisionRadius` | 0,2 m | plus grand que 0 |
| Sensitivity | `sensitivity` | 1 | plus grand que 0 |
| Look Up Limit | `lookUpLimit` | 30° | de 0 à 89° |
| Look Down Limit | `lookDownLimit` | 70° | de 0 à 89° |

## Dans le jeu

- Au départ la caméra est derrière la cible, 15° au-dessus.
- Elle demande le pointeur : un clic dans le jeu le capture, Échap le rend. La souris ne fait rien tant qu'il n'est pas capturé.
- Le point regardé rattrape la cible avec l'amortissement : à 4 m/s et 12 /s, la caméra traîne de 0,33 m.
- Obstacle entre la cible et la caméra : une sphère du rayon réglé est lancée depuis le point regardé. La caméra se rapproche tout de suite et repart doucement quand la voie est libre. Les capteurs et la cible elle-même sont ignorés.
- « Avancer » va là où la caméra regarde, à plat sur le sol : c'est Player Input qui lit la caméra active.

## Limites

- Pas de recentrage automatique derrière le personnage.
- Pas de zoom à la molette, pas de manette.
- Aucune action ni événement déclaré.
