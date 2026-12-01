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

On les trouve aussi dans la barre d'outils. Tirer une poignée modifie l'objet ; un seul ⌘Z annule tout le geste. Échap annule un geste en cours.

Les axes sont rouges pour X, verts pour Y (vers le haut) et bleus pour Z. Le bouton en forme de globe, dans la barre d'outils, fait suivre aux outils les axes du **monde** ou les axes **locaux** de l'objet (tourné avec lui).

## Les valeurs exactes

Pour une position ou une taille précise, tapez-la dans le bloc **Transform** de l'inspecteur : Position en mètres, Rotation en degrés, Scale en multiples de la taille de départ.

## La grille

**View › Show Grid** / **Hide Grid**. La grille est un repère au sol, d'un mètre par case. Les objets ne s'y aimantent pas.

## Unités

Hydro compte en **mètres** et en **secondes**. L'axe Y monte. Un personnage du template First Person mesure 1,8 m.
