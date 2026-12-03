# Spawner

Identifiant : `hydro.spawner`, version 1. Catégorie : Gameplay.

Crée des copies d'un [prefab](../wiki/scene/prefabs.md) autour de son objet quand une [liaison](links.md) le demande. Posez-en un à chaque endroit d'où viennent les ennemis, sur un objet vide.

| Propriété | Clé | Défaut | Règle |
| --- | --- | --- | --- |
| Prefab | `prefab` | aucun | un prefab du projet, `prefabs/<nom>.prefab.json` sous `assets` ; obligatoire pour jouer |
| Radius | `radius` | 1 m | 0 ou plus : les copies apparaissent en un point au hasard à cette distance au plus, à la hauteur de l'objet |

- **Action :** Spawn, paramètre Count (1 s'il est laissé vide) : crée Count copies au pas fixe suivant.
- **Événement :** On Spawned, une fois par copie.
- Une copie reçoit tout ce que contient son prefab : enfants, comportements, liaisons entre ses propres objets. Elle est placée à la hauteur du spawner : posez le spawner là où doit être l'origine de la copie (pour un personnage, le centre de son collider, à environ 1 m du sol).
- Les places sont tirées au hasard, mais restent les mêmes d'une partie à l'autre.
- Les copies appartiennent au jeu : Restart les retire. Pendant Play, l'inspecteur affiche « Spawned », le nombre de copies créées.
- Play refuse de démarrer si le prefab n'est pas choisi, ou si son fichier manque ou ne se lit pas.

## Exemple : un zombie chaque fois qu'un bouton est pressé

Sur un objet vide **Spawn Point** : un **Spawner** avec Prefab **Walker**, Radius 2. Sur le bouton, nommé **Button** : un [Interactable](interactable.md) avec le Prompt `E  CALL`, et la liaison **Interactable › On Interact** → **Spawn Point › Spawner › Spawn**.

## Limites

- Aucune limite au nombre de copies vivantes.
- Les copies prennent la place du spawner, pas sa rotation.
- La place d'une copie n'est pas vérifiée : dans un mur, elle est poussée dehors par la physique ou reste coincée.
