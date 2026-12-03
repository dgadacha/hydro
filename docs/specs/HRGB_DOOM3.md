# HRGB — Doom 3 (2004)

## Statut et objectif
Inventaire initial à vérifier par Claude, pas un audit exécuté. Référence : https://github.com/id-Software/DOOM-3. Commit : À RELEVER. Recréer les capacités fonctionnelles du jeu de A à Z dans Hydro avec des contenus originaux. La fidélité pixel à pixel, les formats historiques et la copie des niveaux ne sont pas exigés. Le périmètre final inclut campagne, outils, sauvegarde et multijoueur ; la première tranche est solo. Toute exclusion doit être explicite.

## Audit du dépôt
Examiner notamment les zones game, renderer, physics, animation, sound, UI, framework, outils et bibliothèques communes ; confirmer les chemins réels dans le commit choisi. Rechercher les entités, événements de script, déclarations de ressources, systèmes de sauvegarde, réseau et éditeurs. Les scripts et assets commerciaux peuvent manquer : noter cette limite, compléter avec observation légale et documentation, sans inventer de preuve. Pour chaque ligne ci-dessous, ajouter chemin/symbole/lignes, comportement exact, dépendances, statut de confirmation et tests.

## Inventaire initial des capacités candidates
Les identifiants sont stables. Chaque ligne doit devenir une ou plusieurs exigences atomiques si nécessaire. Toutes sont initialement À VÉRIFIER, y compris les détails qui pourraient différer dans le jeu original.

| ID | Capacité candidate | Scénario observable de validation |
|---|---|---|
| D3-CORE-01 | Boucle et temps | Pause, reprise, pas fixe et temps variable |
| D3-CORE-02 | Entités et hiérarchie | Créer, parent-er, supprimer et résoudre les références |
| D3-CORE-03 | Événements et timers | Déclencher, annuler et ordonner des événements |
| D3-CORE-04 | Ressources | Charger, libérer et signaler une ressource absente |
| D3-CORE-05 | Changement de scène | Transition avec état persistant |
| D3-CORE-06 | Entrées | Actions remappables et gestion du focus |
| D3-REND-01 | Matériaux et textures | Comparer surfaces normales, spéculaires et émissives |
| D3-REND-02 | Lumières dynamiques | Déplacer une lumière et observer la réponse |
| D3-REND-03 | Ombres | Occultation dynamique correcte |
| D3-REND-04 | Lumières projetées | Projeter un motif sur une surface |
| D3-REND-05 | Matériaux animés | Animer paramètres et UV |
| D3-REND-06 | Transparence | Superposer surfaces transparentes |
| D3-REND-07 | Decals | Projeter un impact sur une surface |
| D3-REND-08 | Particules | Émettre, arrêter et nettoyer un effet |
| D3-REND-09 | Brouillard | Traverser une zone volumétrique ou équivalente |
| D3-REND-10 | Distorsion | Afficher un effet de réfraction équivalent |
| D3-REND-11 | Visibilité | Ne pas rendre inutilement les zones occultées |
| D3-REND-12 | Caméras et rendu texture | Afficher une caméra secondaire sur un écran |
| D3-REND-13 | Post-traitement | Configurer exposition et effets visuels |
| D3-LEVEL-01 | Construction modulaire | Construire pièces, couloirs et étages dans Studio |
| D3-LEVEL-02 | Collisions de niveau | Générer et éditer les colliders |
| D3-LEVEL-03 | Triggers | Entrée, sortie, activation unique et répétée |
| D3-LEVEL-04 | Interactions | Cibler et activer une entité |
| D3-LEVEL-05 | Porte | Ouvrir, fermer, verrouiller et inverser |
| D3-LEVEL-06 | Ascenseur | Transporter le joueur entre étages |
| D3-LEVEL-07 | Plateforme | Déplacer un support avec passager |
| D3-LEVEL-08 | Objets destructibles | Changer état et collision après dégâts |
| D3-LEVEL-09 | Secrets | Déclencher un passage par condition |
| D3-LEVEL-10 | Spawn | Instancier un prefab avec paramètres |
| D3-LEVEL-11 | Transitions | Charger un autre niveau et conserver progression |
| D3-PHYS-01 | Rigidbodies | Chute, rebond, empilement |
| D3-PHYS-02 | Raycast et shape cast | Détecter le premier obstacle et filtrer les couches |
| D3-PHYS-03 | Character controller | Pentes, marches et obstacles |
| D3-PHYS-04 | Contraintes | Articuler deux corps |
| D3-PHYS-05 | Impulsions | Appliquer une force à un objet |
| D3-PHYS-06 | Ragdoll | Passer animation vers simulation |
| D3-PHYS-07 | Surfaces | Friction et propriétés selon matériau |
| D3-PHYS-08 | Objets manipulables | Déplacer un objet avec collision |
| D3-PLAY-01 | Contrôleur FPS | Marcher, courir, sauter, se baisser |
| D3-PLAY-02 | Caméra FPS | Visée, recul et mouvement de caméra |
| D3-PLAY-03 | Armes hitscan | Tirer sur cible et obstacle |
| D3-PLAY-04 | Projectiles | Trajectoire, impact et durée de vie |
| D3-PLAY-05 | Munitions | Consommer, recharger et limiter |
| D3-PLAY-06 | Inventaire | Acquérir, sélectionner et retirer un objet |
| D3-PLAY-07 | Santé et armure | Appliquer dégâts et soins avec bornes |
| D3-PLAY-08 | Dégâts localisés | Réagir selon zone touchée |
| D3-PLAY-09 | Lampe | Activer une lumière attachée au joueur |
| D3-PLAY-10 | Mort et respawn | Changer état et reprendre selon règles |
| D3-PLAY-11 | Pickups | Collecter une ressource une seule fois |
| D3-PLAY-12 | Explosion | Appliquer effet de zone et impulsion |
| D3-AI-01 | Navigation | Calculer chemin autour des obstacles |
| D3-AI-02 | Détection visuelle | Respecter distance, angle et occlusion |
| D3-AI-03 | Perception sonore | Réagir à un événement sonore |
| D3-AI-04 | Patrouille | Suivre points et attendre |
| D3-AI-05 | Poursuite | Recalculer chemin vers cible |
| D3-AI-06 | Attaque mêlée | Respecter portée et cooldown |
| D3-AI-07 | Attaque distante | Viser et déclencher projectile |
| D3-AI-08 | États | Transition idle/chase/attack/death |
| D3-AI-09 | Réactions | Interruption par dégâts et mort |
| D3-AI-10 | Obstacles dynamiques | Réagir à une porte fermée |
| D3-AI-11 | Spawn scénarisé | Activer un groupe selon trigger |
| D3-ANIM-01 | Squelettes | Importer et jouer une animation |
| D3-ANIM-02 | Blending | Transition marche/course sans rupture |
| D3-ANIM-03 | Couches | Combiner animation corps et action |
| D3-ANIM-04 | Événements animation | Déclencher action à une frame |
| D3-ANIM-05 | Attachements | Attacher objet à un os |
| D3-ANIM-06 | Animation procédurale | Orienter une partie du corps |
| D3-ANIM-07 | Cinématique | Synchroniser acteurs et caméra |
| D3-ANIM-08 | Root motion | Déplacer un acteur selon animation |
| D3-AUDIO-01 | Audio spatial | Atténuation et position |
| D3-AUDIO-02 | Ambiance | Boucles et zones |
| D3-AUDIO-03 | Occlusion | Atténuer derrière obstacle |
| D3-AUDIO-04 | Réverbération | Changer environnement acoustique |
| D3-AUDIO-05 | Sons de surface | Choisir son selon matériau |
| D3-AUDIO-06 | Dialogues | Jouer et interrompre une voix |
| D3-AUDIO-07 | Mixage | Volumes par bus et transitions |
| D3-AUDIO-08 | Musique | Changer ambiance selon état |
| D3-UI-01 | HUD | Afficher santé, munitions et état |
| D3-UI-02 | Menus | Navigation, pause et options |
| D3-UI-03 | UI monde 3D | Cliquer un terminal sur une surface |
| D3-UI-04 | Formulaires | Saisir un code et valider |
| D3-UI-05 | PDA équivalent | Consulter messages et données |
| D3-UI-06 | Sous-titres | Synchroniser texte et dialogue |
| D3-UI-07 | Focus | Basculer entre jeu et interface |
| D3-UI-08 | Liaison de données | Mettre à jour UI depuis variables |
| D3-GAME-01 | Objectifs | Activer, terminer et échouer un objectif |
| D3-GAME-02 | Campagne | Enchaîner niveaux et progression |
| D3-GAME-03 | Sauvegarde | Restaurer entités, états, timers et inventaire |
| D3-GAME-04 | Checkpoint | Reprendre à un point défini |
| D3-GAME-05 | Séquences | Orchestrer actions et conditions |
| D3-GAME-06 | Difficulté | Configurer paramètres par profil |
| D3-GAME-07 | Fin de partie | Afficher résultat et retour menu |
| D3-NET-01 | Session | Créer, rejoindre et quitter |
| D3-NET-02 | Réplication | Synchroniser entités et états |
| D3-NET-03 | Autorité | Valider actions côté serveur |
| D3-NET-04 | Prédiction | Réduire latence perçue |
| D3-NET-05 | Interpolation | Lisser entités distantes |
| D3-NET-06 | Modes | Configurer score, spawn et fin de match |
| D3-NET-07 | Déconnexion | Nettoyer session et entités |
| D3-STUDIO-01 | Inspecteur | Éditer paramètres typés et références |
| D3-STUDIO-02 | Map Builder | Construire et modifier une map sans code |
| D3-STUDIO-03 | Logic | Créer événements, conditions et actions |
| D3-STUDIO-04 | Prefab | Instancier, modifier et réutiliser |
| D3-STUDIO-05 | Package | Exporter et importer dans projet vierge |
| D3-STUDIO-06 | UI Editor | Construire HUD et terminal |
| D3-STUDIO-07 | Animation Editor | Configurer transitions et événements |
| D3-STUDIO-08 | Diagnostics | Identifier erreurs de références et logique |
| D3-STUDIO-09 | Build | Exporter et lancer sans Studio |
| D3-STUDIO-10 | Performance | Mesurer CPU, GPU, mémoire et stabilité |

## Scénarios intégrés obligatoires
1. Laboratoire : une pièce originale, éclairage dynamique, porte verrouillée, terminal 3D, ascenseur, objet physique et sauvegarde pendant une transition.
2. Combat : joueur FPS, deux armes de comportements distincts, pickups, ennemi mêlée et distant, navigation, animation, effets et HUD. Tester mort, rechargement, obstacles et restauration.
3. Tranche narrative : trois zones originales reliées, objectifs, dialogue, embuscade, checkpoint, menu et fin de niveau. Exporter et rejouer sur machine propre.
4. Campagne : plusieurs niveaux, progression persistante, sauvegarde/chargement à différents états, options et crédits originaux.
5. Multijoueur : deux clients au minimum, session, règles, réplication, latence simulée et déconnexion. À traiter après le solo mais pas à masquer dans le périmètre final.

## Contraintes Studio-first
Créer chaque scénario depuis un projet vierge. Les portes, armes, ennemis et terminaux sont des prefabs et comportements Hydro Logic, non des classes spécifiques du moteur. Les systèmes génériques manquants sont développés avec HECT avant réutilisation. Mesurer séparément les scripts projet et les opérations nécessitant une modification du moteur. Les assets peuvent être créés hors Studio ; documenter ces étapes.

## Ordre proposé
P0 : core, rendu de base, physique, construction, Logic, prefabs, export. P1 : combat, IA, animation, audio, UI monde, sauvegarde et tranche narrative. P2 : campagne complète, réseau, optimisation avancée. Ajuster après audit et dépendances réelles. Aucun statut PASS sans preuve.
