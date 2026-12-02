# Wave Director

Identifiant : `hydro.wave_director`, version 1. Catégorie : Gameplay.

Envoie des vagues d'ennemis par les [Spawners](spawner.md) actifs de la scène, chacune plus grosse que la précédente, avec une pause entre elles, puis annonce la victoire. Un seul par partie, sur un objet vide comme « Game ».

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Waves | `waves` | 3 | vagues à finir pour la victoire ; 0 : sans fin |
| First Wave | `firstWave` | 5 | ennemis de la première vague, 1 ou plus |
| Per Wave | `perWave` | 3 | ennemis ajoutés à chaque vague : 5 puis 3 donne 5, 8, 11 |
| Max Alive | `maxAlive` | 20 | ennemis d'une vague vivants en même temps, au plus |
| Spawn Interval | `spawnInterval` | 1,5 s | secondes entre deux ennemis |
| Break | `breakTime` | 10 s | secondes entre la fin d'une vague et la suivante |
| Start Delay | `startDelay` | 3 s | secondes avant la première vague |
| Auto Start | `autoStart` | oui | démarre avec la partie ; décoché, attend son action Start |

- **Spawners utilisés :** tous les Spawners de la scène actifs et dotés d'un prefab, à tour de rôle. Un Spawner rendu inactif (Deactivate, ou décoché dans la scène) est laissé de côté jusqu'à ce qu'il soit réactivé : les Spawners d'une salle qui s'ouvre plus tard.
- **Fin d'une vague :** tous les ennemis de la vague ont été créés, puis sont morts ou ont quitté le jeu. Un ennemi meurt quand sa Health tombe à zéro, sur la racine du prefab ou en dessous.
- **Événements :** On Wave Started, On Wave Cleared, On Enemy Killed (une fois par ennemi d'une vague), On Victory.
- **Action :** Start, quand Auto Start est décoché.
- **Valeurs en direct**, pour un UI Text : Wave (à partir de 1, 0 avant la première), Alive, Remaining (ennemis de la vague pas encore morts), Next Wave In (pendant le délai et les pauses).
- Seuls les ennemis qu'il a demandés comptent : une copie créée par un Spawner sur une liaison ne fait pas partie d'une vague.
- End Game l'arrête ; Restart le relance depuis le début.

## Exemple : trois vagues, un score et une victoire

Sur un objet **Game** : un Wave Director (3 vagues), un Score et un Game Flow. Liaisons :

- **Wave Director › On Enemy Killed** → **Game › Score › Add**, Amount 100.
- **Wave Director › On Victory** → un UI Text caché « YOU SURVIVED » › **Show**, et **Game › Game Flow › End Game**.

Un UI Text `WAVE {WaveDirector.wave}` avec la Source **Game** affiche la vague.

## Limites

- Un Spawner dont le prefab ne se lit pas fait attendre la vague : Play refuse de démarrer quand un prefab manque.
- Pas encore de composition par vague (des walkers, puis des runners) : un prefab par Spawner.
- Les ennemis vont tout droit vers le joueur : pas de navigation autour des murs.
