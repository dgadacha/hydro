# Weapon

Identifiant : `hydro.weapon`, version 1. Catégorie : Combat.

Tire en ligne droite : la première chose solide sur le trajet est touchée tout de suite (« hitscan »). Le joueur tire avec le bouton gauche de la souris et recharge avec R ; une [liaison](links.md) peut aussi le faire tirer, pour une tourelle par exemple.

## Propriétés

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Aim | `aim` | Object | Object ou Camera |
| Damage | `damage` | 25 | plus grand que 0 |
| Fire Rate | `fireRate` | 4 /s | plus grand que 0 |
| Range | `range` | 50 m | plus grand que 0 |
| Magazine | `magazine` | 12 | nombre entier, 0 ou plus ; 0 ne recharge jamais |
| Reload Time | `reloadTime` | 1,2 s | 0 ou plus |
| Affects | `affects` | Anything | Anything, Player ou Enemy |
| Limited Reserve | `limitedReserve` | non | oui : les rechargements puisent dans la réserve |
| Reserve | `reserve` | 48 | entier, de 0 à Max Reserve ; munitions hors chargeur au départ |
| Max Reserve | `maxReserve` | 96 | entier ; ce que la réserve contient au plus |

**Aim.** Object tire depuis l'objet, dans la direction où il regarde : un personnage vu de dessus (avec un Aim Controller), une tourelle. Camera tire depuis la caméra active, dans la direction où elle regarde : la vue à la première personne. Sans caméra active, Camera tire comme Object.

## Dans le jeu

- **Qui tire.** Le joueur, si l'objet est piloté par lui (Player Input ou First Person Controller) : bouton gauche maintenu, un coup tout de suite puis à la cadence réglée. Sinon seule l'action Fire le fait tirer.
- **Le clic qui prend le pointeur ne tire pas.** Quand le jeu veut le pointeur et ne l'a pas encore (vue à la première personne, avant le premier clic), ce clic sert à le prendre. Un appui commencé avant ne compte pas non plus : il faut relâcher et rappuyer. En vue de dessus le pointeur reste libre et chaque clic tire.
- **Cadence.** Un clic avant que le coup suivant soit prêt n'est pas un coup. Un clic très court, appuyé et relâché dans la même image, tire quand même un coup. La cadence ne dépend pas de l'affichage : 4 coups par seconde à 30, 60, 120 et 144 images par seconde.
- **Chargeur.** Vide, l'arme recharge seule. R recharge avant. Pas de tir pendant un rechargement. R avec un chargeur plein ne fait rien.
- **Réserve.** Avec Limited Reserve, un rechargement prend dans la réserve seulement ce qui manque au chargeur ; s'il en reste moins, il prend ce qui reste. Une réserve vide ne peut pas recharger, et un chargeur vide ne peut pas tirer. Les munitions ne passent jamais sous zéro. Sans Limited Reserve, le chargeur se remplit sans fin. Pendant Play, l'inspecteur affiche « Reserve », qu'un UI Text peut suivre (Weapon › Reserve).
- **Ce qui est touché.** Le tir ignore son propre objet et les déclencheurs (zones, checkpoints, pièces). La première chose solide l'arrête. Si elle a un Health, ou si l'un de ses parents en a un, et si sa couche est dans Affects, elle perd Damage. Un objet d'une autre couche arrête quand même le tir.
- Pendant Play, l'inspecteur affiche « Ammo » (rien pour un chargeur à 0) et « Reloading ».

| Événement | Quand |
| --- | --- |
| On Fired | un coup est parti |
| On Hit | un coup a touché quelque chose avec Health qu'il affecte |
| On Reloaded | le chargeur est plein à nouveau |

| Action | Effet |
| --- | --- |
| Fire | un coup, si l'arme est prête et a des munitions |
| Reload | commence un rechargement, sauf chargeur plein |
| Refill | remplit la réserve jusqu'à Max Reserve (Max Ammo, munitions achetées) |
| Add Ammo (amount) | ajoute des munitions à la réserve, sans dépasser Max Reserve |

## Limites

- Pas de projectile : le mode Projectile de la spécification arrive avec les prefabs (B5).
- Aucun effet visible ni sonore : ni éclair, ni trace, ni impact (le composant Crosshair dessine le viseur). On voit le résultat sur la cible (sa vie dans l'inspecteur, sa Death Action).
- En vue à la troisième personne avec Aim Camera, le tir part de la caméra, pas du personnage.
- Bouton et touche fixes (clic gauche, R), pas de manette.
- Pas de dispersion ni de recul.
- Posée sur un objet enfant d'un personnage qui a son propre collider, l'arme tire depuis l'intérieur de ce collider et se touche elle-même. La mettre sur l'objet qui porte le collider.
