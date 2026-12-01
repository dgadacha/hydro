# Aim Controller

Identifiant : `hydro.aim_controller`, version 1. Catégorie : Movement.

Développement suspendu depuis le 2026-12-01, avec les templates Third Person et Top Down (« Coming Soon ») : le composant reste disponible et testé.

Tourne l'objet autour de la verticale vers l'endroit qu'il vise. Il ne déplace rien. Il ne cohabite pas avec le First Person Controller, qui tourne déjà son personnage avec la vue.

## Propriétés

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Mode | `mode` | Move Direction | Move Direction, Camera Forward ou Cursor on Ground |
| Turn Speed | `turnSpeed` | 720° par seconde | plus grand que 0 |

## Modes

- **Move Direction** (`moveDirection`) : là où l'objet est demandé d'aller. À l'arrêt il garde sa dernière direction. C'est le mode du template Third Person.
- **Camera Forward** (`cameraForward`) : là où regarde la caméra active, à plat sur le sol.
- **Cursor on Ground** (`cursorGround`) : le point du sol sous le pointeur. Le rayon du pointeur est coupé avec le plan horizontal à la hauteur de l'objet. Sans point (pointeur capturé, hors de la vue, ou rayon vers le ciel), la dernière direction est gardée. C'est le mode du template Top Down.

## Dans le jeu

- L'objet tourne par le plus court chemin, sans dépasser sa vitesse de rotation.
- Pendant Play, l'inspecteur affiche « Facing » en degrés : 0 regarde vers -Z, -90 vers +X, 90 vers -X.

## Limites

- Le pointeur au-dessus d'une interface n'est pas ignoré : le moteur n'a pas encore d'interface de jeu.
- Pas de visée au stick droit : pas de manette.
- Il ne produit pas encore de direction de tir : aucune arme n'existe.
- Aucune action ni événement déclaré.
