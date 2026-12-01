# Les composants et l'inspecteur

[Accueil](../../index.md) › Construire une scène

Un objet ne fait rien par lui-même. Ce sont ses **composants** qui disent ce qu'il est (visible, solide, une caméra) et ce qu'il fait (marcher, tirer, compter des points). On les règle dans l'**inspecteur**, à droite.

## Ajouter un composant

**Add Component**, en bas de l'inspecteur, ouvre la liste des composants, rangés par catégorie. Tapez un mot pour chercher : le nom, ou un mot proche (« coin » trouve Collectible, « hud » trouve UI Text).

- Un objet n'a qu'un exemplaire de chaque composant.
- Certains composants en demandent d'autres : ils sont ajoutés avec. Un Rigid Body ajoute un Collider s'il en manque un.
- Certains ne vont pas ensemble : Studio refuse et dit pourquoi. Un objet ne peut pas être à la fois mené par le joueur (Player Input) et par l'ordinateur (Follow Target).

## Régler un composant

Chaque composant est un bloc. Cliquez sur son titre pour le plier ou le déplier.

- **Nombres** : tapez la valeur puis Entrée, ou passez au champ suivant. L'unité est affichée à droite (m, s, °). Une valeur refusée entoure le champ de rouge ; le pointeur posé dessus dit pourquoi.
- **Couleurs** : un clic sur la pastille ouvre le sélecteur de couleurs de macOS. On peut aussi taper un code hexadécimal dans le champ à côté, par exemple `#5A2A22` (ou `#5A2A2280` avec l'opacité, quand la couleur en a une), puis Entrée. `#F80` est la forme courte de `#FF8800`.
- **Choix** : un menu. Une option marquée « Coming Soon » est visible mais ne se choisit pas encore.
- **Objets** : un clic ouvre une fenêtre avec un champ de recherche, **None**, puis les objets de la scène avec leurs groupes, comme dans la liste d'objets. Tapez une partie d'un nom, d'un groupe ou d'un comportement pour en trouver un. Un objet supprimé depuis s'affiche « Missing object », avec un triangle d'avertissement.
- **Aide** : posez le pointeur sur le nom d'un réglage pour lire à quoi il sert.

Un réglage grisé ne compte pas dans la situation actuelle (par exemple la couleur d'un modèle 3D, qui garde ses propres matières). Il garde sa valeur pour plus tard.

Les gros composants rangent leurs réglages en **sections** (Movement, Jump & Gravity, Camera…). La première est ouverte, les autres sont pliées.

Certains composants affichent des **valeurs calculées**, en lecture seule : la hauteur et la durée d'un saut, par exemple, calculées à partir de la vitesse de saut et de la gravité.

## Allumer, éteindre, réinitialiser, retirer

- La case à cocher d'un comportement l'éteint sans perdre ses réglages : il est absent du jeu.
- Le menu **⋯** d'un composant propose **Reset to Defaults** (revenir aux valeurs de départ) et **Remove Component**. Le Transform ne se retire pas.
- Un composant à **presets** (le First Person Controller) propose aussi **Reset to** le preset de départ.

## Pendant Play

Les réglages se figent pendant le jeu : on modifie la scène, pas la partie en cours. En haut de chaque bloc, l'inspecteur affiche les **valeurs en direct** du jeu : la santé actuelle, les munitions, le temps d'un Timer, le texte affiché par un UI Text…

## Les événements

Un comportement qui annonce des choses (Health annonce On Damaged, On Healed, On Died) a une section **Events**. C'est là qu'on crée des **liaisons** : voir [Les liaisons](../gameplay/links.md).

## La liste complète

Voir la [Référence des composants](../reference/components.md).
