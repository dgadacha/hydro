# Character Motor

Identifiant : `hydro.character_motor`, version 1. Catégorie : Movement.

Déplace un objet comme un personnage : il marche sur le sol, monte les pentes et les marches, est arrêté par les murs, tombe et saute. Il ne lit jamais le clavier : il exécute une intention de déplacement, écrite par Player Input aujourd'hui et par une IA plus tard. C'est le seul à déplacer l'objet.

Il a besoin d'un Collider (ajouté d'office, une capsule est recommandée) et ne peut pas cohabiter avec un Rigid Body : le moteur possède le corps physique de l'objet.

## Propriétés

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Speed | `speed` | 5 m/s | 0 ou plus |
| Sprint Speed | `sprintSpeed` | 8 m/s | 0 ou plus |
| Acceleration | `acceleration` | 25 m/s² | plus grand que 0 |
| Gravity | `gravity` | 9,81 m/s² | plus grand que 0 |
| Jump Speed | `jumpSpeed` | 5 m/s | 0 ou plus ; 0 désactive le saut |
| Step Height | `stepHeight` | 0,25 m | 0 ou plus |
| Slope Limit | `slopeLimit` | 45° | de 0 à 89° |

La hauteur d'un saut vaut `jumpSpeed² / (2 × gravity)` : 5 m/s donnent 1,27 m, 4,43 m/s donnent 1 m.

## Dans le jeu

- Simulé 60 fois par seconde par le contrôleur de personnage du moteur physique. Entre deux pas, l'objet est dessiné à une position intermédiaire, pour qu'une caméra qui le suit ne saccade pas sur un écran plus rapide.
- Une diagonale n'est pas plus rapide qu'une ligne droite.
- Un appui sur Saut reste valable 0,15 s : il n'est pas perdu s'il tombe entre deux pas de simulation.
- Les capteurs (colliders marqués Sensor) se traversent.
- Pendant Play, l'inspecteur affiche « On Ground » et la vitesse réellement atteinte, qui tombe à zéro contre un mur.

## Limites

- Placez l'objet à l'échelle 1 et mettez le maillage sur un objet enfant : une capsule sous une échelle non uniforme se comporte mal.
- L'origine de l'objet est le centre de son collider, pas ses pieds.
- La limite des marches n'est pas nette : entre la hauteur réglée et environ 10 cm de plus, le bas arrondi d'une capsule peut encore passer, surtout de biais.
- Pas d'accroupissement ici : il est dans le [First Person Controller](first-person-controller.md), qui tourne sur le même moteur. Pas de double saut, pas de plateformes mobiles pour l'instant.
- Aucune action ni événement déclaré.
