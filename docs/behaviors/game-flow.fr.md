# Game Flow

Identifiant : `hydro.game_flow`, version 1. Catégorie : Gameplay.

Termine et relance la partie. Il n'a pas de propriété : on le pilote par des liaisons, par exemple Health du joueur › On Died → Game Flow › End Game, puis → Game Flow › Restart.

- **Actions :**
  - **End Game** fige la partie : la physique, les comportements, les touches et la souris s'arrêtent. L'image et l'interface continuent, un texte de fin peut donc s'afficher (lien vers Show d'un UI Text). Ce n'est pas la Pause de Studio.
  - **Restart**, paramètre Delay en secondes : relance la scène depuis le début, telle qu'elle était au lancement, avec les mêmes objets. Une seconde demande pendant l'attente est ignorée. La fin est levée au redémarrage.
- Le délai compte en temps de jeu : il continue pendant End Game et s'arrête pendant la Pause de Studio.
- La demande appartient au jeu, pas à l'objet : elle a lieu même si l'objet qui l'a faite est détruit entre-temps.
- Au redémarrage, les événements et actions en attente sont jetés : rien de l'ancienne partie n'atteint la nouvelle.
- Pendant Play, l'inspecteur affiche « Ended » et « Restart In ».

Limites :

- Pas encore d'événement de fin ni de redémarrage : pour enchaîner, lier le même événement à plusieurs actions.
- Le pointeur reste capturé après End Game : Échap le rend.
- Un seul niveau : Restart relance la scène en cours, il n'y a pas de passage à une autre scène.
