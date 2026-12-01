# La fenêtre de Studio

[Accueil](../../index.md) › Prise en main

![La fenêtre de Hydro Studio](../images/studio-window.png)

La fenêtre d'un projet a cinq zones.

## 1. La barre d'outils, en haut

De gauche à droite :

- le nom du projet et de la scène, avec « Edited » s'il y a des changements non enregistrés, ou « Playing » pendant le jeu ;
- afficher ou cacher la liste d'objets ;
- **Play**, **Pause**, **Stop** ;
- les outils **Select**, **Move**, **Rotate**, **Scale** et **Wall** (touches Q, W, E, R et B dans le viewport) ;
- les axes **locaux** ou **globaux** pour les outils ;
- **Snap to Grid**, l'aimantation à la grille, allumée par défaut (dessinée dans la couleur d'accent quand elle est allumée) ;
- **Top View** / **3D View**, la vue de dessus (T dans le viewport) ;
- afficher ou cacher le tiroir du bas et l'inspecteur.

## 2. La liste d'objets, à gauche

Tous les objets de la scène, rangés en arbre. Le champ **Filter objects** filtre par nom. Voir [Les objets et la liste d'objets](../scene/objects.md).

## 3. Le viewport, au centre

La vue 3D de la scène. On y sélectionne, déplace, tourne et redimensionne les objets. Pendant Play, c'est l'écran du jeu. Voir [Se déplacer et éditer dans le viewport](../scene/viewport.md).

## 4. L'inspecteur, à droite

Les réglages de l'objet sélectionné : son nom, sa case **Active**, puis un bloc par composant. Voir [Les composants et l'inspecteur](../scene/components.md).

## 5. Le tiroir, en bas

- **Assets** : les modèles 3D du projet, **Import Model…** et **Add to Scene**.
- **Diagnostics** : l'état du moteur et ses mesures.

## Afficher et cacher les panneaux

| Panneau | Raccourci |
| --- | --- |
| Liste d'objets | ⌘0 |
| Inspecteur | ⌥⌘0 |
| Tiroir | ⇧⌘Y |

La disposition des panneaux est retenue pour chaque projet.

## La palette de commandes

**⌘K** ouvre une palette : tapez quelques lettres pour lancer une commande ou aller à un objet de la scène.

## Apparence

**View › Appearance** : clair, sombre ou comme le système. Les réglages de Studio sont dans **Hydro Studio › Settings…** (⌘,).
