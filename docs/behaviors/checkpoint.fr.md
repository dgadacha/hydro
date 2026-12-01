# Checkpoint

Identifiant : `hydro.checkpoint`, version 1. Catégorie : World.

Un endroit où un personnage revient. Entrer dans son volume en fait le point de réapparition du personnage. Il a besoin d'un Collider, qui devient un déclencheur. Il n'a aucun réglage.

## Dans le jeu

- Le personnage réapparaît à la position et dans l'orientation de l'objet Checkpoint : placez-le à la hauteur du centre du personnage (0,95 m pour une capsule de 1,8 m), pas au sol.
- Tant qu'aucun Checkpoint n'est atteint, le personnage revient là où la scène le place. Il n'y a donc pas besoin d'un point de départ à part.
- Événement : On Reached, la première fois qu'un personnage le prend comme point de réapparition.

## Affects

La propriété **Affects** (`affects`) dit à quels personnages il réagit : Anything (défaut), Player ou Enemy. Elle compare avec la couche (**Layer**) du Collider du personnage. Un First Person Controller est toujours sur la couche Player.
