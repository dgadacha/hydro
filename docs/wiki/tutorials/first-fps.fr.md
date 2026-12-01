# Tutoriel : un petit FPS

[Accueil](../../index.md) › Tutoriels

En 20 minutes, à partir du template First Person : une arme, un viseur, un compteur de munitions, une cible à détruire, un message de victoire, et la partie qui recommence.

Ce qu'il faut connaître avant : [la fenêtre de Studio](../getting-started/studio-window.md) et [les objets](../scene/objects.md).

## 1. Créer le projet

1. **File › New Project…**, template **First Person**, **Next**.
2. Nom : « Mon FPS ». **Create**.
3. **⌘R** pour essayer : cliquez dans le viewport, marchez avec W A S D (Z Q S D sur un clavier français), Échap puis **⌘.** pour arrêter.

Le joueur est l'objet **Player**. Sa caméra est l'objet **Camera**.

## 2. Donner une arme au joueur

1. Sélectionnez **Player**.
2. **Add Component › Combat › Weapon**.
3. **Aim** : **Camera**. Le tir part de la caméra, vers le centre de l'écran.

Les réglages par défaut conviennent : 25 de dégâts par tir, 4 tirs par seconde, 12 balles, rechargement en 1,2 s.

En jeu : clic gauche pour tirer, R pour recharger.

## 3. Une cible à détruire

1. Sélectionnez la caisse **Crate**.
2. **Add Component › Combat › Health** : 100 points de vie.
3. **Add Component › Combat › Death Action**, Mode **Disable** : la caisse disparaît à sa mort.

Essayez : quatre tirs, et la caisse disparaît. Dans la liste, son icône est devenue un cœur.

## 4. Le viseur

1. **Object › New › Empty**, renommez-le « Crosshair ».
2. **Add Component › Interface › Crosshair**.

## 5. Le compteur de munitions

1. **Object › New › Empty**, renommez-le « Ammo Text ».
2. **Add Component › Interface › UI Text**.
3. **Text** : `AMMO {value}` puis Entrée.
4. **Source** : **Player**.
5. **Value** : **Weapon › Ammo**.
6. **Anchor** : **Bottom Left**. **Size** : 32.

Essayez : le compteur descend à chaque tir et remonte après R.

## 6. Le message de victoire

1. **Object › New › Empty**, renommez-le « Win Text ».
2. **Add Component › Interface › UI Text**.
3. **Text** : `YOU WIN`. **Anchor** : **Center**. **Size** : 64.
4. Décochez **Visible at Start**.

## 7. Gagner et recommencer

1. **Object › New › Empty**, renommez-le « Game ».
2. **Add Component › Gameplay › Game Flow**.
3. Sélectionnez **Crate**. Dans **Health**, ouvrez **Events**. Sur **On Died**, ajoutez trois liaisons avec **+** :
   - **Game ▸ Game Flow ▸ End Game** ;
   - **Win Text ▸ UI Text ▸ Show** ;
   - **Game ▸ Game Flow ▸ Restart**, et mettez **Delay** à 3.

![Les trois liaisons de la caisse](../images/crate-links.png)

## 8. Jouer

**⌘R**. Détruisez la caisse : tout se fige, « YOU WIN » s'affiche, puis la partie repart du début 3 secondes plus tard.

## 9. Ranger

Sélectionnez Ammo Text, Crosshair et Win Text dans la liste (⌘-clic), puis **⌘G** et nommez le groupe « HUD ». Faites de même pour les murs : « Walls ».

## 10. Enregistrer et exporter

**⌘S**, puis **File › Export Game…** : votre jeu est une application.

## Pour aller plus loin

- Une défaite : donnez une Health au joueur, et liez son **On Died** à End Game, à un texte « GAME OVER » et à Restart.
- Un ennemi : un objet avec Character Motor, Collider, **Follow Target** et Contact Damage.
- Un chrono : un **Timer** affiché par un UI Text (Value : Timer › Time), dont **On Finished** termine la partie.
