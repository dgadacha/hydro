# Se déplacer et éditer dans le viewport

[Accueil](../../index.md) › Construire une scène

## Regarder la scène

| Geste | Effet |
| --- | --- |
| Glisser avec le bouton gauche, dans le vide | Tourner autour du point regardé |
| Glisser avec le bouton droit ou du milieu | Se décaler (panoramique) |
| Molette, ou deux doigts sur le trackpad | Avancer, reculer |
| Pincer sur le trackpad | Avancer, reculer |
| F, ou double-clic dans la liste | Centrer la vue sur la sélection |

## Sélectionner

Un clic sur un objet le sélectionne. Un clic dans le vide vide la sélection. Pour sélectionner plusieurs objets, utilisez la liste d'objets (⌘-clic).

## Les outils

| Touche | Outil | Effet |
| --- | --- | --- |
| Q | Select | Sélectionner seulement |
| W | Move | Des flèches pour déplacer le long d'un axe |
| E | Rotate | Des anneaux pour tourner autour d'un axe |
| R | Scale | Des poignées pour étirer le long d'un axe |
| B | Wall | Glisser sur le sol pour tracer un mur (voir plus bas) |

On les trouve aussi dans la barre d'outils. Tirer une poignée modifie l'objet ; un seul ⌘Z annule tout le geste. Échap annule un geste en cours.

Les axes sont rouges pour X, verts pour Y (vers le haut) et bleus pour Z. Le bouton en forme de globe, dans la barre d'outils, fait suivre aux outils les axes du **monde** ou les axes **locaux** de l'objet (tourné avec lui).

## La vue de dessus

**View › Top View**, le bouton en forme de carte dans la barre d'outils, ou **T** dans le viewport. La caméra regarde droit vers le bas, sans perspective, comme un plan : le nord (-Z) est en haut de l'écran. Chaque glisser déplace le plan ; la molette ou un pincement zoome. Les outils marchent comme en 3D : on sélectionne, déplace et dimensionne les murs d'un niveau comme sur du papier quadrillé. **T** à nouveau, ou **3D View**, revient à la vue 3D.

## Tracer des murs

L'outil **Wall** (**B**, ou le crayon dans la barre d'outils) trace les murs d'un niveau, de préférence en vue de dessus (**T**). Passez le pointeur sur le sol : un cercle avec une croix marque où un mur commencerait, déjà aimanté, et une étiquette à côté du pointeur donne ses coordonnées (**X -6   Z 12**).

**Clic, clic.** Cliquez là où le mur commence, allez jusqu'à sa fin (un contour montre le mur, et l'étiquette ajoute sa longueur, **12 m**), puis cliquez à nouveau : le mur est créé, et le suivant commence à cet endroit. Cliquez à chaque coin d'une salle pour la tracer d'un trait. **Échap** arrête la chaîne.

**Ou glissez.** Appuyez là où le mur commence, glissez, et relâchez là où il finit : un seul mur, sans suite.

Un mur tracé est un cube avec un Collider, de 4 m de haut et 0,5 m d'épaisseur, posé sur le sol. Il dépasse d'une demi-épaisseur à chaque bout, pour que des murs tracés coin à coin ferment l'angle. Avec l'aimantation, ses extrémités s'arrêtent sur les quarts de mètre. Il prend la couleur du dernier mur tracé, et il est sélectionné pour changer sa couleur tout de suite. Chaque mur est une étape d'annulation (**⌘Z**).

Pour laisser une ouverture, appuyez sur **Échap** là où l'ouverture commence, et commencez une nouvelle chaîne là où elle finit. Sélectionnez ensuite les murs d'une salle et **⌘G** pour les grouper.

## Poser au sol

**Object › Drop to Ground**, ou **Fin** quand le viewport a le clavier : les objets sélectionnés descendent, ou remontent s'ils sont enfoncés, jusqu'à ce que leur point le plus bas touche la première surface en dessous. Le point le plus bas est celui de leur Collider (le bas de la capsule d'un personnage), sinon celui de ce qu'ils dessinent, enfants compris. Sans rien en dessous, ils se posent à la hauteur de la grille. C'est une seule étape : **⌘Z** les remet.

Seule la hauteur change. Un personnage ou un corps soumis à la gravité tombe aussi tout seul en Play ; Drop to Ground sert à la scène pendant qu'on la construit.

## L'aimantation

**View › Snap to Grid**, ou le bouton en forme de grille dans la barre d'outils. Elle est allumée par défaut. Pendant qu'on tire une poignée :

- un déplacement s'arrête sur les quarts de mètre le long des axes du monde (0,25, 0,5, 0,75…), ou avance par quarts de mètre le long d'un axe local ;
- une taille s'arrête sur les quarts d'unité de **Scale**, qui sont des mètres pour les formes simples ;
- une rotation s'arrête tous les 15 degrés.

Les murs d'un demi-mètre d'épaisseur s'alignent pile. Les valeurs tapées dans l'inspecteur ne sont jamais arrondies.

## Les valeurs exactes

Pour une position ou une taille précise, tapez-la dans le bloc **Transform** de l'inspecteur : Position en mètres, Rotation en degrés, Scale en multiples de la taille de départ.

## La grille

**View › Show Grid** / **Hide Grid**. La grille est un repère au sol, d'un mètre par case, alignée sur les mètres du monde. Elle suit la caméra : elle reste sous le point regardé, s'estompe vers ses bords, et s'étend quand on recule, pour couvrir la zone de travail quelle que soit la taille du niveau. Les objets ne s'y aimantent pas.

## L'interface du jeu

Les UI Text et les viseurs sont dessinés par-dessus la scène, tels qu'au début de la partie : voir [Afficher des informations à l'écran](../gameplay/game-interface.md). **View › Show Game Interface** les cache, puis les remontre.

## Unités

Hydro compte en **mètres** et en **secondes**. L'axe Y monte. Un personnage du template First Person mesure 1,8 m.
