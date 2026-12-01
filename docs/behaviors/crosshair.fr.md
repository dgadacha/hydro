# Crosshair

Identifiant : `hydro.crosshair`, version 1. Catégorie : Interface.

Le viseur au centre exact de l'écran : quatre barres autour d'un vide. Il n'apparaît qu'en Play et dans le jeu exporté, jamais dans la vue d'édition.

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Size | `size` | 8 pt | longueur de chaque barre, de 0,5 à 200 |
| Thickness | `thickness` | 2 pt | largeur des barres, de 0,5 à 200 |
| Gap | `gap` | 4 pt | vide au centre, de 0 à 200 |
| Color | `color` | blanc à 90 % | |

- Le centre de l'écran est le point visé par une Weapon en Aim Camera.
- Il disparaît avec son objet.

Limite : une seule forme, la croix. Pas de point, de cercle ni d'écartement pendant le tir.
