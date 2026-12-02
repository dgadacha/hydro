# Liaisons événement → action

Quand un comportement d'un objet annonce un événement, une liaison demande une action à un comportement d'un autre objet. Exemple : quand cette pièce est ramassée, ajouter 1 au score de « Game ».

Ce n'est pas un langage visuel : une liaison relie un événement à une action, avec des paramètres fixes.

## Dans l'inspecteur

Chaque comportement qui annonce des événements a une section **Events**. Le bouton « + » à droite d'un événement ouvre la liste des objets qui ont au moins une action, puis leurs actions. Le lien apparaît sous l'événement, avec ses paramètres et un bouton « − » pour le retirer. Cliquer sur le lien lui-même rouvre la même liste : choisir une autre action le remplace sur place, en une étape d'annulation, en gardant les paramètres que la nouvelle action a aussi.

Les liaisons d'un même événement tournent de haut en bas. Au survol d'un lien, deux flèches le font monter ou descendre ; le clic droit propose aussi Move Up, Move Down et Remove Link. Un déplacement s'annule en une étape.

Un lien qui ne tournera pas porte un avertissement et dit pourquoi : cible supprimée, comportement retiré, action inconnue, paramètre manquant, comportement source éteint, boucle. Il n'est jamais supprimé à ta place et il n'empêche pas Play.

## Événements et actions disponibles

| Comportement | Événements | Actions |
| --- | --- | --- |
| Health | On Damaged, On Healed, On Died | Damage (amount), Heal (amount), Kill, Revive |
| Kill Zone | On Entered | |
| Checkpoint | On Reached | |
| Score | On Changed | Add (amount), Reset |
| Collectible | On Collected | |
| Timer | On Finished | Start, Stop, Reset |
| Death Action | On Executed | Execute |
| Interactable | On Interact | Enable, Disable |
| Purchasable | On Purchased, On Refused | Buy |
| Weapon | On Fired, On Hit, On Reloaded | Fire, Reload, Refill, Add Ammo |
| Contact Damage | On Hit | |
| Mover | On Opened, On Closed | Open, Close, Toggle |
| Spawner | On Spawned | Spawn |
| Wave Director | On Wave Started, On Wave Cleared, On Enemy Killed, On Victory | Start |
| Animator | On Finished | Attack, Hit |
| Game Flow | | End Game, Restart (delay) |
| UI Text | | Show, Hide |
| Tout objet (sur son Transform) | | Activate, Deactivate |

Un test compare cette liste à ce que le jeu annonce et exécute réellement, dans les deux sens.

## Dans le fichier de scène

Les liaisons d'un objet sont dans son composant `Bindings`, dans l'ordre où elles tournent. Ce composant n'est pas dans Add Component et disparaît quand l'objet n'a plus de liaison.

```json
"Bindings": {"links": [
  {"component": "Collectible", "event": "collected",
   "target": "<uuid>", "targetComponent": "Score", "action": "add",
   "parameters": {"amount": 1}}
]}
```

Tout est désigné par identifiant stable. Un identifiant que cette version du moteur ne connaît pas est conservé à la sauvegarde.

## Dans le jeu

- Les événements d'une image sont rassemblés à la fin de l'image ; leurs actions s'exécutent au pas de simulation suivant. Une liaison ne modifie donc jamais le monde pendant qu'un système le parcourt.
- Une action s'exécute exactement une fois par événement, quelle que soit la cadence d'affichage.
- Plusieurs liaisons sur le même événement tournent dans l'ordre de la liste.
- Une boucle de liaisons fait un tour par pas de simulation : le jeu ne se bloque pas. L'inspecteur la signale.
- Au plus 256 actions par image. Au-delà elles sont abandonnées et comptées, avec un seul message dans le journal.
- Cible absente, comportement cible éteint ou action inconnue : la liaison est ignorée, les suivantes tournent.

## Édition

- Retirer un comportement retire ses liaisons.
- Dupliquer un objet suit les cibles situées dans la copie et garde celles de l'extérieur.
- Supprimer la cible est permis ; Undo rend la liaison valide.
- Un paramètre se modifie comme une propriété, avec Undo.

## Limites

- Les paramètres sont des nombres fixes. La quantité portée par un événement (les dégâts reçus, par exemple) ne se transmet pas encore.
- Une liaison se fait sur un seul objet sélectionné à la fois.
- Kill passe par les dégâts : une invulnérabilité en cours le bloque.
