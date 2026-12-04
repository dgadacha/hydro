# Game Flow

Identifiant : `hydro.game_flow`, version 1. Catégorie : Gameplay.

Termine, met en pause, ralentit et relance la partie. Il n'a pas de propriété : on le pilote par des liaisons, par exemple On Finished d'un Timer → Game Flow › End Game, puis → Game Flow › Restart.

- **Actions :**
  - **End Game** fige la partie : la physique, les comportements, les touches et la souris s'arrêtent. L'image et l'interface continuent, un texte de fin peut donc s'afficher (lien vers Show d'un UI Text). Ce n'est pas la Pause de Studio.
  - **Pause Game** fige la partie comme End Game, jusqu'à **Resume Game**. Resume Game ne lève pas End Game, et la reprise de Studio ne lève pas Pause Game. En pause, seuls les [Timers](timer.fr.md) en temps réel et un redémarrage continuent : un timer en Real Time peut reprendre la partie.
  - **Set Time Scale**, paramètre Scale : le temps de jeu va Scale fois plus vite (0,5 ralenti, 1 normal, jusqu'à 4). Gardé entre 0,1 et 4. Les timers en temps réel ne changent pas. Une image fait toujours au plus 4 pas de simulation : à 30 images par seconde, 2 est le plus rapide atteint.
  - **Restart**, paramètre Delay en secondes : relance la scène depuis le début, telle qu'elle était au lancement, avec les mêmes objets. Une seconde demande pendant l'attente est ignorée. La fin, la pause et l'échelle de temps sont levées au redémarrage.
- Le délai compte en temps de jeu : il continue pendant End Game et Pause Game, suit l'échelle de temps et s'arrête pendant la Pause de Studio.
- Pause Game prend effet après le pas de simulation qui la suit : les actions demandées avec elle ont lieu. Les actions demandées pendant la pause attendent Resume Game.
- La demande appartient au jeu, pas à l'objet : elle a lieu même si l'objet qui l'a faite est détruit entre-temps.
- Au redémarrage, les événements et actions en attente sont jetés : rien de l'ancienne partie n'atteint la nouvelle.
- Pendant Play, l'inspecteur affiche « Ended » et « Restart In ».

Limites :

- Pas encore d'événement de fin ni de redémarrage : pour enchaîner, lier le même événement à plusieurs actions.
- Les liaisons n'ont pas d'événement de touche. Les règles en ont un (Key Pressed sur la touche Pause, P), mais Studio ne sait pas encore modifier les règles : elles s'écrivent dans le fichier de scène. Depuis Studio, reprendre avec un timer en Real Time.
- Les animations continuent pendant la pause.
- Le pointeur reste capturé après End Game : Échap le rend.
- Un seul niveau : Restart relance la scène en cours, il n'y a pas de passage à une autre scène.
