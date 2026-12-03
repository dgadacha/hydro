# Gagner, perdre et recommencer

[Accueil](../../index.md) › Donner vie au jeu

Une partie a une fin : le temps est écoulé, le joueur atteint la sortie. Le composant **Game Flow** termine la partie et la relance.

## Mettre en place

1. **Object › New › Empty**, nommez-le « Game ».
2. **Add Component › Gameplay › Game Flow**. Il n'a aucun réglage : on le pilote par des [liaisons](links.md).

## Les deux actions

| Action | Effet |
| --- | --- |
| **End Game** | Fige la partie : plus de physique, plus de comportements, plus de touches ni de souris. L'image et l'interface restent : un message de fin peut s'afficher. |
| **Restart** | Relance la scène depuis le début, telle qu'au lancement, après **Delay** secondes. |

## Exemple : la défaite

Ajoutez un **Timer** à « Game » (60 secondes par défaut). Sous **Timer › Events › On Finished** :

1. → Game › Game Flow › **End Game**
2. → Defeat Text › UI Text › **Show** (un texte « GAME OVER » caché au départ)
3. → Game › Game Flow › **Restart**, Delay 3

Le temps est écoulé, tout se fige, « GAME OVER » s'affiche, et la partie repart 3 secondes plus tard.

## Exemple : la victoire

Même chose, avec un texte de victoire, sur un Interactable placé à la sortie, en mode Trigger et avec un Collider : il annonce On Interact quand un personnage entre dedans.

## Bon à savoir

- Le délai continue pendant End Game, et s'arrête pendant la **Pause** de Studio.
- Une deuxième demande de Restart pendant l'attente est ignorée.
- Le redémarrage a lieu même si l'objet qui l'a demandé a été détruit entre-temps.
- Après End Game, la souris reste capturée : Échap la rend.
- Restart relance la scène en cours : le passage à un autre niveau n'existe pas encore.

Fiche détaillée : [Game Flow](../../behaviors/game-flow.md).
