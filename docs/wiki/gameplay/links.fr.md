# Les liaisons : quand ceci arrive, faire cela

[Accueil](../../index.md) › Donner vie au jeu

Les comportements se parlent par des **liaisons**. Une liaison relie un **événement** d'un objet à une **action** d'un autre objet :

> Quand la **caisse** meurt (Health › On Died), **Game** termine la partie (Game Flow › End Game).

Pas de code, pas de graphe : chaque liaison est une ligne dans l'inspecteur.

![Trois liaisons sur la mort d'une caisse](../images/crate-links.png)

## Créer une liaison

1. Sélectionnez l'objet dont l'événement vous intéresse (la caisse).
2. Dans l'inspecteur, sous le comportement qui annonce l'événement (Health), ouvrez **Events**.
3. Cliquez sur **+** à droite de l'événement (On Died).
4. Une fenêtre s'ouvre. À gauche, choisissez l'objet cible ; ses actions apparaissent à droite, chacune avec ce qu'elle fait. Cliquez sur l'action (Game Flow › End Game).

Les objets sont listés en trois parties : **This Object** (celui qui porte la liaison, déjà choisi, pour une porte qui s'ouvre elle-même), **Behaviors** (les objets dont les comportements ont des actions propres : un Score, un Game Flow, un UI Text) et **All Objects**, avec leurs groupes, comme dans la liste d'objets. Tapez dans le champ de recherche pour trouver un objet par son nom, l'un de ses groupes ou l'un de ses comportements : « game », « win », « score ».

La liaison s'affiche sous l'événement : « Game ▸ Game Flow ▸ End Game ».

## Les paramètres

Certaines actions ont un nombre à régler : la quantité de points d'un **Add**, les dégâts d'un **Damage**, le délai d'un **Restart**. Il s'affiche sous la liaison. Il vaut 1 au départ.

## Plusieurs actions pour un événement

Un événement peut avoir autant de liaisons que nécessaire. Elles tournent **de haut en bas**.

- Pour changer l'ordre : survolez une liaison, puis les flèches ↑ ↓ ; ou clic droit › **Move Up** / **Move Down**.
- Pour remplacer l'action : cliquez sur le texte de la liaison et choisissez-en une autre.
- Pour la retirer : le bouton **−**, ou clic droit › **Remove Link**.

## Ce qui peut être relié

| Comportement | Événements | Actions |
| --- | --- | --- |
| Health | On Damaged, On Healed, On Died | Damage, Heal, Kill, Revive |
| Score | On Changed | Add, Reset |
| Timer | On Finished | Start, Stop, Reset |
| Weapon | On Fired, On Hit, On Reloaded | Fire, Reload, Refill, Add Ammo |
| Contact Damage | On Hit | |
| Death Action | On Executed | Execute |
| Collectible | On Collected | |
| Interactable | On Interact | Enable, Disable |
| Purchasable | On Purchased, On Refused | Buy |
| Kill Zone | On Entered | |
| Checkpoint | On Reached | |
| Mover | On Opened, On Closed | Open, Close, Toggle |
| Spawner | On Spawned | Spawn |
| Wave Director | On Wave Started, On Wave Cleared, On Enemy Killed, On Victory | Start |
| Animator | On Finished | Attack, Hit |
| Game Flow | | End Game, Restart |
| UI Text | | Show, Hide |
| Tout objet (sur son Transform) | | Activate, Deactivate |

## Quand une liaison ne marche pas

Une liaison qui ne pourra pas tourner porte un **triangle d'avertissement** ; le pointeur posé dessus dit pourquoi : cible supprimée, comportement retiré ou éteint, boucle de liaisons… Elle n'est jamais effacée à votre place et elle n'empêche pas de jouer : elle est simplement ignorée.

## Bon à savoir

- Une action se fait une seule fois par événement, quelle que soit la vitesse d'affichage.
- Une boucle (A déclenche B qui déclenche A) ne bloque pas le jeu : elle fait un tour par pas de simulation.
- Dupliquer un objet duplique ses liaisons.
- Retirer un comportement retire ses liaisons.

Pour le détail : la [fiche des liaisons](../../behaviors/links.md).
