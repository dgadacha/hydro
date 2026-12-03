# Follow Target

Identifiant : `hydro.follow_target`, version 1. Catégorie : Movement.

Fait marcher un personnage vers une cible, en ligne droite, par son Character Motor. Il dit seulement où aller : c'est le moteur qui déplace. Il a besoin d'un Character Motor et d'un Collider, et ne cohabite ni avec Player Input ni avec le First Person Controller : un personnage est conduit par le joueur ou par lui, pas les deux.

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Target | `target` | aucune | facultative |
| Speed | `speed` | 3 m/s | plus grand que 0 |
| Stop Distance | `stopDistance` | 0,8 m | 0 ou plus |
| Detection Radius | `detectionRadius` | 30 m | plus grand que 0 |
| Navigate Around Walls | `navigate` | oui | trouve son chemin autour des murs ; décoché : tout droit |

## Dans le jeu

- **Sans cible**, il suit le personnage conduit par le joueur le plus proche. C'est ce qu'il faut à un ennemi qui ne connaît pas la scène, comme celui qu'un Spawner fera apparaître.
- **Avec une cible**, il ne suit qu'elle. Si elle disparaît, il s'arrête : il ne se rabat pas sur le joueur.
- **Une cible inactive** n'est pas suivie : sa case Active est décochée, elle a été désactivée pendant la partie (**Transform › Deactivate**), ou l'un de ses parents l'a été. Une fois réactivée, elle est suivie de nouveau.
- **Un suiveur inactif** s'arrête là où il est.
- Il ne remarque une cible qu'à moins de Detection Radius, et s'arrête à Stop Distance.
- **Navigate Around Walls** (coché par défaut) : il contourne les murs du niveau et passe par les portes ouvertes. Le sol est découpé en cases de 25 cm ; une case est bloquée là où un collider solide se trouve à moins de 40 cm, à la hauteur des personnages. La grille est construite au début de la partie, puis de nouveau quand un objet solide bouge ou est activé ou désactivé (une porte qui s'ouvre), au plus quatre fois par seconde. Le chemin est recalculé deux fois par seconde, ou dès que la cible s'éloigne ou que les murs changent. Les personnages, ce qu'ils portent et les corps en mouvement ne sont pas des murs.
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

- La navigation connaît un seul étage : ni escaliers, ni rampes, ni étages superposés. Sans chemin (une porte fermée), il marche tout droit vers la cible et s'arrête contre le mur.
- Ni événement ni action déclarés.
