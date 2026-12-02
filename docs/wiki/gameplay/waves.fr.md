# Des vagues d'ennemis

[Accueil](../../index.md) › Donner vie au jeu

Un jeu de survie envoie les ennemis par vagues : quelques-uns d'abord, davantage à chaque fois, avec une pause entre deux. Trois pièces s'en chargent : un [prefab](../scene/prefabs.md) de l'ennemi, des **Spawners** là où ils apparaissent, et un **Wave Director** qui mène les vagues.

## 1. L'ennemi, en prefab

Construisez un ennemi dans la scène : pour un zombie, un personnage avec un Collider sur le layer **Enemy**, un Character Motor, un Follow Target sans cible, une Health et une Death Action en mode **Destroy**. Puis **Object › Create Prefab**, et supprimez-le de la scène.

## 2. Là où ils apparaissent

Pour chaque endroit d'où viennent les ennemis :

1. Un objet vide, à environ 1 m du sol (le centre de l'ennemi).
2. **Add Component › Spawner**, **Prefab** : votre ennemi, **Radius** : 1 ou 2 m.

## 3. Les vagues

1. Un objet vide « Game », puis **Add Component › Wave Director**.
2. **Waves** : combien en finir ; **First Wave** et **Per Wave** : combien d'ennemis, 5 puis 3 donne 5, 8, 11.
3. **Break** entre deux vagues, **Start Delay** avant la première.

Lancez Play : après le délai, les ennemis sortent des spawners à tour de rôle, un toutes les **Spawn Interval**. Quand le dernier d'une vague est mort, la pause commence, puis la vague suivante.

## Un score, la vague à l'écran, une victoire

- Sur **Game** : **Add Component › Score**, puis la liaison **Wave Director › On Enemy Killed** → **Game › Score › Add**, Amount 100.
- Un [UI Text](game-interface.md) avec la Source **Game** : `WAVE {WaveDirector.wave}   SCORE {Score.value}`.
- Un UI Text « YOU SURVIVED », **Visible at Start** décoché, puis les liaisons **Wave Director › On Victory** → son **Show**, et → **Game Flow › End Game** (voir [Gagner, perdre et recommencer](game-flow.md)).

## Une salle qui s'ouvre plus tard

Un Spawner inactif n'est pas utilisé. Décochez **Active** sur les spawners d'une salle fermée ; quand sa porte s'ouvre, une liaison vers leur action **Activate** les ajoute aux vagues.

## Fiches détaillées

- [Spawner](../../behaviors/spawner.md)
- [Wave Director](../../behaviors/wave-director.md)
