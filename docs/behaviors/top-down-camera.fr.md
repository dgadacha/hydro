# Top Down Camera

Identifiant : `hydro.top_down_camera`, version 1. Catégorie : Camera.

Développement suspendu depuis le 2026-12-01, avec le template Top Down (« Coming Soon ») : le composant reste disponible et testé.

Regarde une cible d'en haut, sous un angle fixe, et la suit. Le pointeur reste libre, pour viser avec. Elle a besoin d'un composant Camera sur le même objet et ne cohabite ni avec First Person Camera ni avec Third Person Camera.

## Propriétés

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Target | `target` | aucune | obligatoire : Play est refusé sans elle |
| Height | `height` | 12 m | plus grand que 0 |
| Tilt | `tilt` | 55° | de 10 à 90° ; 90° regarde droit vers le bas |
| Orthographic | `orthographic` | non | |
| Damping | `damping` | 10 /s | plus grand que 0 |

## Dans le jeu

- La caméra regarde vers -Z, inclinée de Tilt sous l'horizon, à Height au-dessus de la cible. Elle ne tourne jamais.
- Elle rattrape la cible avec l'amortissement, et revient exactement à sa place quand la cible s'arrête.
- En orthographique, la vue montre Height mètres de haut en bas, et le champ de vision du composant Camera ne sert plus.
- Elle ne demande pas le pointeur : un clic dans le jeu ne le capture pas.

## Limites

- L'orientation de la caméra n'est pas réglable : le haut de l'écran est toujours -Z.
- Pas de zoom, pas de limites de carte.
- Aucune action ni événement déclaré.
