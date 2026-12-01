# Jouer dans Studio

[Accueil](../../index.md) › Tester et publier

## Play, Pause, Stop

| Commande | Raccourci | Effet |
| --- | --- | --- |
| **Play** | ⌘R | Lance le jeu dans le viewport |
| **Pause** | ⌃⌘Y | Fige le jeu ; Play (alors nommé **Resume**) le reprend |
| **Stop** | ⌘. | Arrête le jeu et revient à l'édition |

Pendant le jeu, le titre de la fenêtre indique « Playing » et le viewport est entouré d'un cadre de couleur.

## La scène n'est jamais touchée

Le jeu tourne sur une **copie** de la scène. Ce qui se passe pendant la partie (une caisse détruite, un joueur déplacé, un score) disparaît au Stop : la scène revient exactement comme avant.

Pour la même raison, l'inspecteur est en lecture seule pendant le jeu. Il affiche en haut de chaque composant les **valeurs en direct** : santé, munitions, vitesse, temps d'un Timer, texte d'un UI Text…

Une valeur tapée dans un champ juste avant ⌘R est enregistrée avant que le jeu démarre.

## La souris et le clavier

- Un **clic dans le viewport** donne la souris au jeu (pour un jeu à la première personne). Le pointeur disparaît.
- **Échap** rend la souris. Elle est aussi rendue quand on met en pause, qu'on arrête, ou qu'on passe à une autre fenêtre.
- Le clavier va au jeu tant que le viewport a le focus. Les raccourcis avec ⌘ restent à Studio : ⌘. arrête toujours le jeu.

## Quand Play refuse de démarrer

Studio dit pourquoi, et quoi faire :

- **Pas de caméra active** : ajoutez une Camera, ou activez-en une.
- **Une référence obligatoire est vide ou supprimée** : par exemple la caméra d'un First Person Controller. Choisissez un objet dans l'inspecteur.

Les liaisons en erreur, elles, n'empêchent pas de jouer : elles sont ignorées.
