# Follow Target

Identifiant : `hydro.follow_target`, version 1. Catégorie : Movement.

Fait marcher un personnage vers une cible, en ligne droite, par son Character Motor. Il dit seulement où aller : c'est le moteur qui déplace. Il a besoin d'un Character Motor et d'un Collider, et ne cohabite ni avec Player Input ni avec le First Person Controller : un personnage est conduit par le joueur ou par lui, pas les deux.

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Target | `target` | aucune | facultative |
| Speed | `speed` | 3 m/s | plus grand que 0 |
| Stop Distance | `stopDistance` | 0,8 m | 0 ou plus |
| Detection Radius | `detectionRadius` | 30 m | plus grand que 0 |

## Dans le jeu

- **Sans cible**, il suit le personnage conduit par le joueur le plus proche. C'est ce qu'il faut à un ennemi qui ne connaît pas la scène, comme celui qu'un Spawner fera apparaître.
- **Avec une cible**, il ne suit qu'elle. Si elle disparaît, il s'arrête : il ne se rabat pas sur le joueur.
- **Une cible morte** (Health à zéro) n'est pas suivie ; rendue à la vie, elle l'est de nouveau.
- **Un suiveur mort** s'arrête là où il est tombé, même pendant le délai de sa Death Action.
- Il ne remarque une cible qu'à moins de Detection Radius, et s'arrête à Stop Distance.
- Sa vitesse ne dépasse jamais celle du Character Motor : Speed est une part de la marche du moteur.
- Il ne se tourne pas : ajoutez un Aim Controller en Move Direction pour qu'il regarde où il va.
- Les personnages se bloquent entre eux : une horde ne se superpose pas.
- Pendant Play, l'inspecteur affiche « Chasing ».

## Coût

Mesuré avec `cargo run --release -p engine-runtime --example horde`, simulation seule, sans affichage, un pas à 60 Hz par image, sur ce Mac (M3 Pro) :

| Personnages | Debout, sans Follow Target | En poursuite, moyenne sur 10 s |
| ---: | ---: | ---: |
| 100 | 0,5 ms | 8 à 9 ms |
| 500 | 1,6 ms | 41 ms |
| 1000 | 2,9 ms | 87 ms |

Le coût vient de la horde serrée autour du joueur : pendant l'approche, 100 poursuivants coûtent 0,9 ms, et une fois serrés 10 à 11 ms, chaque contrôleur poussant contre ses voisins à chaque pas. Au-delà d'une centaine de poursuivants au contact, une image à 60 Hz n'est plus tenue.

## Limites

- Ligne droite : pas de contournement d'obstacle, pas de navigation.
- Ni événement ni action déclarés.
