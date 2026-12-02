# Contact Damage

Identifiant : `hydro.contact_damage`, version 1. Catégorie : Combat.

Blesse ce qui reste dans son volume : des pics, de la lave. Son collider devient un déclencheur. Il a besoin d'un Collider et ne cohabite pas avec Character Motor, First Person Controller, Kill Zone, Checkpoint ni Collectible.

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Damage | `damage` | 10 | plus grand que 0 |
| Interval | `interval` | 1 s | plus grand que 0 |
| Affects | `affects` | Anything | Anything, Player ou Enemy |

## Dans le jeu

- Un coup à l'entrée, puis un toutes les Interval secondes tant que la cible reste dedans. Sorti, plus rien.
- Le délai compte par cible : sortir et rentrer aussitôt ne redonne pas un coup avant la fin de l'intervalle.
- Tout ce qui a un Health est concerné, sur l'objet touché ou l'un de ses parents, si sa couche est dans Affects.
- Même nombre de coups à 30, 60, 120 et 144 images par seconde.
- L'invulnérabilité du Health de la cible s'applique en plus.
- Le volume peut bouger : sur un enfant d'un personnage, comme la morsure d'un zombie, il blesse les personnages qu'il atteint. Une fois ce personnage mort, il ne blesse plus.

## Limites

- Le volume se traverse. Pour une chose solide qui blesse (un ennemi, un cactus), mettre Contact Damage sur un objet enfant avec son propre collider, un peu plus grand.
- **Événement :** On Hit, une fois par coup : reliez-le à l'action Attack d'un [Animator](animator.md). La cible annonce On Damaged.
