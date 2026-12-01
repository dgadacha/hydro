# Timer

Identifiant : `hydro.timer`, version 1. Catégorie : Gameplay.

Compte le temps de jeu et annonce une fois qu'il a fini.

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Duration | `duration` | 60 s | plus grand que 0 |
| Mode | `mode` | Countdown | Countdown affiche le temps restant, Elapsed le temps écoulé |
| Auto Start | `autoStart` | oui | |

- **Actions :** Start (démarre ou reprend), Stop (s'arrête et garde le temps), Reset (revient au début, à l'arrêt).
- **Événement :** On Finished, une fois par course. Un timer fini a besoin d'un Reset avant de repartir.
- Il compte au pas de simulation : même durée à toutes les cadences d'affichage, et il s'arrête pendant Pause.
- Pendant Play, l'inspecteur affiche « Time » et « Running ».

Pour le montrer dans le jeu : un [UI Text](ui-text.md) avec la valeur Timer › Time.
