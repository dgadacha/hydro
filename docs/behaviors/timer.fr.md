# Timer

Identifiant : `hydro.timer`, version 1. Catégorie : Gameplay.

Compte le temps et annonce une fois qu'il a fini.

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Duration | `duration` | 60 s | plus grand que 0 |
| Mode | `mode` | Countdown | Countdown affiche le temps restant, Elapsed le temps écoulé |
| Auto Start | `autoStart` | oui | |
| Clock | `clock` | Game Time | Game Time ou Real Time |

- **Actions :** Start (démarre ou reprend), Stop (s'arrête et garde le temps), Reset (revient au début, à l'arrêt).
- **Événement :** On Finished, une fois par course. Un timer fini a besoin d'un Reset avant de repartir.
- **Game Time** compte au pas de simulation : même durée à toutes les cadences d'affichage. Il s'arrête quand la partie est en pause (Pause Game ou End Game) et pendant la Pause de Studio, et suit l'échelle de temps de [Game Flow](game-flow.fr.md).
- **Real Time** compte à chaque image : il continue quand la partie est en pause, terminée ou ralentie, par exemple pour reprendre une partie en pause au bout de quelques secondes. Il s'arrête pendant la Pause de Studio. Il peut finir une image plus tard qu'un timer en Game Time.
- Pendant Play, l'inspecteur affiche « Time » et « Running ».

Pour le montrer dans le jeu : un [UI Text](ui-text.md) avec la valeur Timer › Time.
