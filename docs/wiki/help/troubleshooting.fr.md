# Problèmes fréquents

[Accueil](../../index.md) › Aide

### Play ne démarre pas

Studio affiche la raison. Le plus souvent : la scène n'a pas de **caméra active**, ou un comportement a une référence obligatoire vide (la caméra d'un First Person Controller). Voir [Jouer dans Studio](../play-and-export/play.md).

### Un texte à l'écran affiche des carrés ou des lettres manquantes

La police fournie ne contient que les lettres sans accents. Écrivez « TERMINE » au lieu de « TERMINÉ ».

### Un UI Text affiche « - »

La valeur suivie n'existe pas : la **Source** n'a pas le comportement choisi dans **Value**, ou elle a été supprimée. Un triangle d'avertissement le signale à côté de Value.

### Une liaison porte un triangle d'avertissement

Posez le pointeur dessus : il dit pourquoi elle ne tournera pas (cible supprimée, comportement retiré ou éteint, boucle). Corrigez la cible ou retirez la liaison avec **−**.

### Le jeu ne réagit plus après la victoire

C'est **End Game** : la partie est figée exprès. Ajoutez une liaison vers **Restart** pour la relancer, ou arrêtez avec ⌘.

### La souris a disparu

Le jeu l'a capturée. **Échap** la rend.

### Un objet traverse le sol, ou on passe à travers un mur

Il lui manque un **Collider**. Un objet visible (Mesh Renderer) n'est pas solide sans Collider.

### Une caisse ne tombe pas

Elle a besoin d'un **Rigid Body** en **Dynamic**, en plus de son Collider.

### Un modèle 3D est refusé

Seul le format `.glb` est accepté. Exportez-le en *glTF Binary* depuis votre logiciel 3D.

### Le jeu exporté ne s'ouvre pas sur un autre Mac

Il est signé pour votre Mac seulement. Voir [Exporter son jeu](../play-and-export/export.md).
