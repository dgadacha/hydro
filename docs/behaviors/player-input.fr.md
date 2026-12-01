# Player Input

Identifiant : `hydro.player_input`, version 1. Catégorie : Movement.

Laisse le joueur piloter le Character Motor du même objet. Il n'a aucun réglage.

| Action | Touches |
| --- | --- |
| Avancer, reculer, gauche, droite | W A S D, ou les flèches |
| Sauter | Espace |
| Sprinter | Maj (gauche ou droite) |
| S'accroupir | C ou Contrôle (seul le First Person Controller s'en sert) |
| Utiliser | E (Interactable) |
| Tirer | bouton gauche de la souris (Weapon) |
| Recharger | R (Weapon) |

Les touches sont désignées par leur position sur le clavier, pas par leur lettre : sur un clavier français, ce sont Z Q S D, sans réglage.

Le déplacement est relatif à la caméra active du jeu : « avancer » va là où la caméra regarde, à plat sur le sol.

## Limites

- La table des touches n'est pas encore modifiable dans Studio.
- Pas de manette.
- Les actions Fire et Interact du document de référence arriveront avec les comportements qui s'en servent.
