# Health

Identifiant : `hydro.health`, version 1. Catégorie : Combat.

Des points de vie. N'importe quel objet peut en avoir : un personnage, une caisse, une porte. L'objet meurt une fois quand ils tombent à zéro.

## Propriétés

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Maximum | `max` | 100 | plus grand que 0 |
| Initial | `initial` | 100 | plus grand que 0 ; au-dessus du maximum, le jeu démarre au maximum |
| Invulnerability | `invulnerability` | 0 s | 0 ou plus : durée sans dégâts après chaque coup |
| Enabled | `enabled` | activé | désactivé, le comportement garde ses réglages et n'existe pas dans le jeu |

Dans une scène :

```json
"Health": { "max": 100, "initial": 40, "invulnerability": 0.5 }
```

## Dans le jeu

Rien ne modifie la vie directement. Les autres comportements envoient une demande ; Health les applique au pas fixe (60 fois par seconde), dans l'ordre : nouvelles vies, puis soins, puis dégâts.

| Action | Effet |
| --- | --- |
| Damage (amount) | retire de la vie. Ignoré si l'objet est mort ou invulnérable, ou si la quantité n'est pas un nombre positif |
| Heal (amount) | rend de la vie, jusqu'au maximum. Ignoré sur un objet mort |
| Kill | met la vie à zéro |
| Revive | rend la vie initiale et commence une nouvelle vie |

| Événement | Quand |
| --- | --- |
| On Damaged (amount) | la vie a baissé ; la quantité est ce qui a réellement été retiré |
| On Healed (amount) | la vie a monté ; la quantité est ce qui a réellement été ajouté |
| On Died | la vie a atteint zéro. Une seule fois par vie |

Un coup mortel ne retire que ce qui restait : 500 de dégâts sur 40 de vie annoncent 40. Une demande pour un objet disparu ou sans Health est ignorée.

**Qui demande des dégâts :** une [Weapon](weapon.md), un volume [Contact Damage](contact-damage.md), une Kill Zone en mode Kill, ou une [liaison](links.md). Chaque demande porte sa source quand elle est connue et sa catégorie (Weapon, Contact, Zone ou Generic pour une liaison) ; les deux sont reprises dans le message de dégâts appliqués, pour ce qui voudra réagir à une catégorie seulement.

**Ordre dans un pas de simulation :** la physique avance ; les armes, les volumes et les zones envoient leurs demandes ; Health les applique (nouvelles vies, soins, dégâts, chacun dans l'ordre d'envoi) et annonce On Damaged puis On Died ; la [Death Action](death-action.md) réagit à la mort dans le même pas ; les liaisons de ces événements tournent au pas suivant.

**Cible détruite :** une demande pour un objet qui n'existe plus est ignorée, sans erreur.

Pendant Play, l'inspecteur affiche la valeur courante.

## Limites

- Un seul Health par objet.
- Pas de code de migration : c'est la version 1.
- Pas d'API de script.
