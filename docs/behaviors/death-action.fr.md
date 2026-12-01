# Death Action

Identifiant : `hydro.death_action`, version 1. Catégorie : Combat.

Ce qui arrive à l'objet quand son Health tombe à zéro. Il a besoin de Health sur le même objet.

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Mode | `mode` | Disable | Disable, Destroy ou Respawn |
| Delay | `delay` | 0 s | 0 ou plus |

## Modes

- **Disable** : l'objet est caché et sorti de la simulation, et le joueur ne le pilote plus. Il existe toujours : ce qui le désigne reste valide.
- **Destroy** : l'objet est retiré du jeu avec tout ce qui est dessous. Les liaisons de son dernier événement tournent d'abord. Une action demandée ensuite à cet objet est ignorée.
- **Respawn** : une nouvelle vie avec le Health initial. Un personnage revient à son dernier checkpoint, ou à son départ. Un objet sans moteur de personnage revient où la scène le place.

## Dans le jeu

- Il se déclenche seul à la mort de son objet. Une seconde mort pendant le délai ne change rien.
- **Action :** Execute, qui le déclenche sans attendre une mort, après le délai.
- **Événement :** On Executed.
- Avec une Kill Zone en mode Kill, c'est lui qui décide de la suite : sans Death Action, un personnage tué reste mort sur place.

## Limites

- Un objet désactivé ne se réactive pas encore.
- Pas d'effet visuel ni sonore à la mort.
