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

## L'écran « Powered by Hydro »

Le jeu exporté s'ouvre sur un écran noir avec « POWERED BY » au-dessus du logo Hydro Engine, affiché en entier deux secondes, entre un fondu d'entrée et un fondu de sortie. Le jeu se charge derrière et démarre pendant le fondu : rien ne se passe avant que le joueur voie le jeu. On ne peut pas le passer.

C'est un choix : la fenêtre d'export a une case **Open the game on a “Powered by Hydro” screen**, cochée par défaut. Hydro est gratuit et open source ; garder l'écran aide d'autres créateurs à le découvrir. Le choix est gardé dans `project.json` (`madeWithHydro`) pour les exports suivants. L'écran n'apparaît jamais pendant Play dans Studio.

## Le partager

Le jeu est **signé pour ce Mac seulement**. Il se lance ici sans avertissement. Pour le donner à quelqu'un d'autre, il faudra une signature Apple Developer ID, que Studio ne fait pas encore : sur un autre Mac, macOS bloquera le premier lancement.

Ré-exporter au même endroit remplace l'ancien jeu exporté. Studio refuse d'écraser autre chose qu'un jeu exporté.
