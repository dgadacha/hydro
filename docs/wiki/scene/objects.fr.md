# Les objets et la liste d'objets

[Accueil](../../index.md) › Construire une scène

Une scène est faite d'**objets** : un mur, une caisse, le joueur, une lumière, un texte à l'écran. Chaque objet a un nom, une position dans le monde (son **Transform**) et des **composants** qui disent ce qu'il est et ce qu'il fait.

## Créer un objet

**Object › New**, ou le bouton **+** en haut de la liste d'objets :

| Objet | Contenu |
| --- | --- |
| Empty | Un objet vide : seulement une position. Sert de dossier, ou de support à un comportement (texte à l'écran, Game Flow). |
| Cube, Sphere, Plane, Capsule, Cylinder | Une forme simple, visible. Ajoutez un Collider pour qu'elle soit solide. |
| Camera | Une caméra. Le jeu a besoin d'une caméra active pour démarrer. |
| Directional Light | Une lumière comme le soleil, qui éclaire toute la scène dans une direction. |

**Object › New Child** crée un objet vide sous l'objet sélectionné.

## Sélectionner

- Un clic sur un objet dans la liste ou dans le viewport le sélectionne.
- Dans la liste, ⌘-clic ajoute ou retire un objet de la sélection, ⇧-clic sélectionne une suite d'objets.
- Avec plusieurs objets sélectionnés, l'inspecteur montre les composants qu'ils ont en commun. Une valeur différente d'un objet à l'autre s'affiche « — ».
- Un double-clic dans la liste centre la vue sur l'objet (comme la touche F dans le viewport).

## Renommer, dupliquer, supprimer

| Action | Comment |
| --- | --- |
| Renommer | **Object › Rename**, puis taper le nom dans la liste et Entrée (Échap annule). Ou dans le champ du nom, en haut de l'inspecteur. |
| Dupliquer | ⌘D. La copie garde tous les composants. Ses liaisons vers ses propres enfants suivent la copie. |
| Supprimer | ⌘⌫. Les enfants partent avec l'objet. |
| Annuler, rétablir | ⌘Z, ⇧⌘Z. Chaque action est une seule étape. |

## Ranger : la hiérarchie

Un objet peut être placé **sous** un autre : il devient son enfant et le suit quand on déplace le parent. Le joueur du template First Person, par exemple, a un enfant **Body**, sa forme visible.

- **Glisser-déposer** un objet sur un autre le range dessous. Le déposer dans le vide de la liste le remet à la racine.
- **Object › Move to Root** le remet à la racine.
- **Object › Move Up** / **Move Down** change sa place dans la liste.
- Ranger un objet ne le déplace pas dans le monde : il garde sa place à l'écran.

### Grouper (⌘G)

Sélectionnez plusieurs objets puis **⌘G** (ou **Object › Group**, ou clic droit › **Group**). Ils passent sous un nouvel objet vide, placé à l'endroit du premier dans la liste. Son nom est aussitôt prêt à être tapé : par exemple « Walls » pour les murs, « HUD » pour l'interface. Un seul ⌘Z défait le groupe.

Un groupe se replie avec sa flèche, ce qui garde la liste courte.

## Les icônes de la liste

L'icône d'un objet dit à quoi il sert :

| Icône | Objet |
| --- | --- |
| caméra | une caméra |
| soleil | une lumière |
| silhouette qui marche | un personnage (First Person Controller, Character Motor) |
| Aa | un texte à l'écran (UI Text) |
| viseur | un viseur (Crosshair) |
| drapeau à damier | Game Flow |
| cœur | un objet qui a de la santé (Health) |
| étoile, drapeau, octogone, flamme, main | Collectible, Checkpoint, Kill Zone, Contact Damage, Interactable |
| minuteur, # | Timer, Score |
| cube | un objet visible |
| carré pointillé | un volume invisible (Collider seul) |
| dossier | un objet vide qui contient d'autres objets |
| cercle pointillé | un objet vide |

## Activer, désactiver

La case **Active** en haut de l'inspecteur, ou **Object › Deactivate** / **Activate**. Un objet inactif, et tout ce qui est sous lui, n'existe pas dans le jeu. Il reste dans la scène, grisé dans la liste.

## Filtrer

Le champ **Filter objects** ne garde que les objets dont le nom contient le texte tapé, avec leurs parents pour voir où ils sont.
