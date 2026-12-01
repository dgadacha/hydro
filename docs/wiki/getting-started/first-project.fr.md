# Créer son premier projet

[Accueil](../../index.md) › Prise en main

## Choisir un template

Dans la fenêtre Welcome, ou par **File › New Project…** (⇧⌘N), choisissez un **template** puis **Next**, donnez un nom au projet, choisissez où l'enregistrer (**Choose…**) et cliquez sur **Create**.

| Template | Contenu |
| --- | --- |
| **Empty 3D** | Une caméra et une lumière. Pour partir de zéro. |
| **First Person** | Un joueur en vue subjective dans une arène de test : murs, rampe, marches, porte, tunnel. Prêt à jouer. L'arène est un seul groupe, **Test Arena** : sélectionnez-le et ⌘⌫ pour commencer votre propre niveau, en gardant le sol, le joueur et la caméra. |

Les autres templates (Third Person, Top Down, Platformer, Isometric) sont affichés « Coming Soon » et ne se choisissent pas encore.

Studio crée un dossier pour le projet et l'ouvre. Avec First Person, le joueur est déjà sélectionné.

## Ce qu'il y a dans un projet

Un projet est un dossier ordinaire :

```text
Mon Jeu/
  project.json        le nom du projet et sa scène principale
  scenes/
    Main.scene.json   la scène : ses objets et leurs composants
  assets/
    models/           les modèles 3D importés
  LICENSES/           les licences des contenus fournis par le template
```

Tout est en texte lisible. Vous pouvez mettre le dossier sous Git.

## Jouer tout de suite

Avec le template First Person, appuyez sur **⌘R**, puis cliquez dans le viewport pour donner la souris au jeu :

| Action | Touches |
| --- | --- |
| Se déplacer | W A S D, ou Z Q S D sur un clavier français |
| Regarder | la souris |
| Sauter | Espace |
| Sprinter | Maj |
| S'accroupir | C |
| Rendre la souris | Échap |
| Arrêter le jeu | ⌘. |

Les touches suivent leur place sur le clavier, pas la lettre écrite dessus : c'est pourquoi Z Q S D marche sur un clavier français.

## Enregistrer

Studio enregistre tout seul : chaque changement, annulations comprises, est écrit dans le fichier de la scène environ une seconde après. Le titre de la fenêtre indique « Edited » jusque-là. Fermer le projet ou quitter Studio écrit aussitôt ce qui reste.

Pour enregistrer à la main, décochez **Save changes automatically** dans **Hydro Studio › Settings…**. Utilisez alors **File › Save** (⌘S) ; fermer un projet modifié demande s'il faut enregistrer.

Suite : [La fenêtre de Studio](studio-window.md).
