# Les prefabs : réutiliser un objet

[Accueil](../../index.md) › Construire une scène

Un **prefab** est un objet enregistré avec tout ce qu'il contient, pour être reposé plus tard : un zombie avec son corps, une caisse, une lampe. C'est un fichier du projet, `assets/prefabs/<nom>.prefab.json`, listé dans le panneau **Assets**.

## Créer un prefab

1. Construisez l'objet dans la scène, avec ses enfants et ses composants.
2. Sélectionnez-le, puis **Object › Create Prefab** (aussi dans le menu du clic droit sur l'objet, dans la liste).

Le prefab prend le nom de l'objet : un « Walker » devient `assets/prefabs/Walker.prefab.json`. Si un prefab de ce nom existe, Studio demande avant de le remplacer.

Le prefab garde la rotation et la taille de l'objet, pas sa place : une copie va là où vous la posez.

## Poser une copie

Dans le panneau **Assets**, sélectionnez le prefab, puis **Add to Scene** (ou double-cliquez dessus). La copie apparaît là où regarde la caméra, sélectionnée. **⌘Z** la retire.

Une copie est un objet ordinaire : la modifier ne change ni le prefab ni les autres copies.

## Modifier un prefab

1. Modifiez une copie dans la scène (ou l'objet d'origine).
2. Sélectionnez-la, puis **Object › Update Prefab**.

Le prefab qui porte le nom de l'objet est remplacé. Ce qui sera créé à partir de lui suit ; les copies déjà dans la scène restent telles quelles. **Update Prefab** est disponible quand un prefab porte le nom de l'objet sélectionné.

## Ce qu'un prefab peut viser

Un prefab ne vise que ses propres objets. Une liaison peut demander une action à un enfant, comme l'Animator de son corps : dans chaque copie, ces références visent les objets de cette copie.

Une référence vers un objet extérieur au prefab (un Follow Target réglé sur le joueur, une liaison vers le Game Flow de la scène) est laissée vide dans le prefab. Studio les liste à l'enregistrement. L'objet de la scène n'est pas modifié.

Pour atteindre le joueur, laissez la référence vide quand le comportement le permet : Follow Target sans cible suit le joueur le plus proche.

## Renommer un prefab

Clic droit sur le prefab dans le tiroir **Assets**, puis **Rename…**, comme pour [un modèle](3d-models.fr.md#renommer-ou-deplacer-un-modele). Les Spawners qui l'utilisent, dans la scène et dans les autres prefabs, le suivent.

## Limites

- Une copie n'est pas liée à son prefab : modifier le prefab ne change pas les copies déjà posées.
- Un prefab ne peut pas contenir un autre prefab sous forme de lien ; il peut contenir sa copie, en objets ordinaires.
