# Score

Identifiant : `hydro.score`, version 1. Catégorie : Gameplay.

Un nombre entier qui compte quelque chose : points, pièces, ennemis. Il ne fait rien seul : d'autres comportements lui ajoutent par des [liaisons](links.md).

| Propriété | Clé | Défaut |
| --- | --- | --- |
| Initial | `initial` | 0 |

- **Actions :** Add (amount ; un montant négatif retire ; 2,6 ajoute 3), Reset (revient à la valeur initiale).
- **Événement :** On Changed, seulement quand la valeur change vraiment.
- La valeur reste entre -999 999 999 et 999 999 999.
- Pendant Play, l'inspecteur affiche « Value ».

Pour le montrer dans le jeu : un [UI Text](ui-text.md) avec la valeur Score › Value.
