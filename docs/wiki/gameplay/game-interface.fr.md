# Afficher des informations à l'écran

[Accueil](../../index.md) › Donner vie au jeu

L'**interface de jeu** (le HUD) est ce qui s'affiche par-dessus la vue : la santé, les munitions, un score, un message, le viseur. Elle se construit avec deux composants, **UI Text** et **Crosshair**, posés sur des objets vides.

La vue d'édition la montre aussi, telle qu'elle est au début de la partie : les valeurs à leur point de départ (`HP 100`), un texte caché au départ visible seulement quand son objet est sélectionné. **View › Show Game Interface** la cache pendant la construction du niveau.

Astuce : rangez ces objets dans un groupe « HUD » (⌘G).

## Le viseur

1. **Object › New › Empty**, nommez-le « Crosshair ».
2. **Add Component › Interface › Crosshair**.

Quatre petites barres apparaissent au centre exact de l'écran, là où vise une arme en Aim Camera. Réglages : **Size** (longueur des barres), **Thickness**, **Gap** (le vide au centre), **Color**.

## Un texte fixe

1. Un objet vide, puis **Add Component › Interface › UI Text**.
2. **Text** : tapez le texte, par exemple `INFERNO`.
3. **Anchor** : le coin, le bord ou le centre de l'écran où il se place.
4. **Offset X / Offset Y** : la distance à ce bord, en points.
5. **Size** et **Color** dans la section Style.

La police fournie n'a pas d'accents : écrivez « NIVEAU TERMINE », pas « NIVEAU TERMINÉ ».

## Un texte qui suit une valeur du jeu

Un UI Text peut afficher une valeur qui change pendant la partie : les munitions, la santé, le score, le temps.

1. **Source** : l'objet qui porte la valeur (le joueur, pour ses munitions). Vide : l'objet du texte lui-même.
2. **Text** : écrivez `{value}` là où la valeur doit apparaître, par exemple `AMMO {value}`.
3. **Value** : le menu propose les valeurs des comportements de la source : Weapon › Ammo, Health › Current, Score › Value, Timer › Time…
4. **Decimals** : le nombre de chiffres après la virgule (0 à 3).

Pendant Play, sélectionnez l'objet du texte : l'inspecteur montre **Shown**, le texte tel qu'il est dessiné.

Si la valeur n'existe plus (source supprimée), le texte affiche un tiret : `AMMO -`.

### Plusieurs valeurs sur une ligne

Écrivez chaque valeur en `{Composant.clé}` dans **Text**, ou choisissez-la dans le menu **{ }** à côté du champ : il liste les valeurs en direct de la Source et ajoute celle choisie à la fin du texte. Pour les munitions et la réserve de l'arme du joueur :

1. **Source** : le joueur.
2. **Text** : `AMMO {Weapon.ammo} / {Weapon.reserve}`.
3. **Value** peut rester vide.

En Play, la ligne affiche `AMMO 12 / 24`. Les clés s'écrivent comme Value les enregistre : `Health.current`, `Score.value`, `Timer.time`. **Decimals** s'applique à tous les nombres de la ligne, et `{value}` marche toujours à côté.

## Montrer ou cacher un texte pendant le jeu

Décochez **Visible at Start** pour un texte caché au départ, comme un « YOU WIN ». Puis faites-le apparaître par une [liaison](links.md) vers son action **Show** (ou **Hide** pour le cacher).

## Fiches détaillées

- [UI Text](../../behaviors/ui-text.md)
- [Crosshair](../../behaviors/crosshair.md)
