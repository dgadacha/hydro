# UI Text

Identifiant : `hydro.ui_text`, version 1. Catégorie : Interface.

Une ligne de texte par-dessus le jeu : un score, une santé, un message. Elle peut montrer une valeur du jeu en cours. La vue d'édition la montre telle qu'au début de la partie ; un texte caché au départ n'y apparaît que quand son objet est sélectionné. **View › Show Game Interface** la cache.

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Source | `source` | vide | l'objet dont la valeur est montrée ; vide : cet objet |
| Text | `text` | `{value}` | 200 caractères au plus ; `{value}` est remplacé par la valeur suivie, `{Composant.clé}` par n'importe quelle valeur en direct de la source |
| Value | `value` | vide | `Composant.clé`, par exemple `Health.current` ; vide : le texte tel quel |
| Decimals | `decimals` | 0 | de 0 à 3 |
| Anchor | `anchor` | Top Left | un coin, un bord ou le centre de l'écran |
| Offset X, Offset Y | `offsetX`, `offsetY` | 24 pt | distance à l'ancre, vers l'intérieur de l'écran ; au centre, vers la droite et le bas |
| Size | `size` | 24 pt | hauteur des lettres, de 1 à 400 |
| Color | `color` | blanc | |
| Visible at Start | `visible` | oui | |

- **Actions :** Show et Hide.
- Plusieurs valeurs sur une ligne : écrivez-les en `{Composant.clé}` dans Text, par exemple `AMMO {Weapon.ammo} / {Weapon.reserve}`. Le menu **{ }** à côté de Text les liste et insère celle choisie. Elles viennent de la Source, Value peut rester vide, et Decimals s'applique à tous les nombres. Les clés sont celles que Value enregistre : `Health.current`, `Weapon.reserve`, `Score.value`. Les autres accolades s'écrivent telles quelles.
- L'inspecteur propose dans Value les valeurs en direct des comportements de la source : Health › Current, Score › Value, Timer › Time, Weapon › Ammo, etc.
- Une valeur absente (source supprimée, comportement retiré) s'écrit `-`. Un nombre s'écrit avec Decimals chiffres après la virgule, un oui/non en `Yes`/`No`, une position en trois nombres séparés par des virgules.
- Pendant Play, l'inspecteur affiche « Shown » (le texte tel qu'il est dessiné) et « Visible ».
- Les tailles sont en points : le texte garde la même taille sur un écran Retina.

Limites :

- La police par défaut ne contient que les caractères ASCII : pas d'accents. L'import d'une police viendra plus tard.
- Un seul texte par objet : pour plusieurs textes, plusieurs objets.
- Un objet désactivé par une Death Action garde son texte : le cacher par un lien vers Hide.
