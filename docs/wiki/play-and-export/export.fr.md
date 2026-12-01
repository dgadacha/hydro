# Exporter son jeu

[Accueil](../../index.md) › Tester et publier

**File › Export Game…** (⇧⌘E) crée une application macOS autonome : elle se lance sans Hydro Studio.

## Exporter

1. **File › Export Game…**
2. Si la scène a des changements non enregistrés, Studio propose **Save and Export** : le jeu est fait à partir des fichiers enregistrés.
3. Choisissez le nom et l'emplacement de l'application.
4. Studio annonce la fin de l'export ; **Show in Finder** montre l'application.

L'export prend moins d'une seconde. L'application pèse environ 60 Mo.

## Ce que contient le jeu

- Le moteur Hydro, sans l'éditeur.
- Le dossier du projet : `project.json`, les scènes, les modèles, les licences.

Le jeu s'ouvre en fenêtre, sur la scène principale.

## Le partager

Le jeu est **signé pour ce Mac seulement**. Il se lance ici sans avertissement. Pour le donner à quelqu'un d'autre, il faudra une signature Apple Developer ID, que Studio ne fait pas encore : sur un autre Mac, macOS bloquera le premier lancement.

Ré-exporter au même endroit remplace l'ancien jeu exporté. Studio refuse d'écraser autre chose qu'un jeu exporté.
