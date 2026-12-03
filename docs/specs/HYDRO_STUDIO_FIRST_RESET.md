# Hydro — Studio-first architecture & development roadmap (RESET)

## 1. Mission

Faire évoluer Hydro vers un moteur de jeu 3D généraliste permettant de créer, configurer, tester et exporter des jeux complets depuis Hydro Studio, sans modifier le code source du moteur. Privilégier la création visuelle et permettre le scripting pour les besoins avancés. Ce document complète HECT.md ; il ne remplace pas ses tests de conformité.

Le reset architectural est explicitement décidé : repartir de zéro pour le gameplay et la démo, supprimer les composants et systèmes créés spécifiquement pour l'ancienne démo. Repartir d'un runtime généraliste propre et d'un projet de démonstration vide. Les fondations réellement génériques (rendu, physique, ECS, etc.) peuvent être réutilisées après audit ; ne pas réécrire inutilement une primitive saine. Aucune obligation de compatibilité avec les anciennes scènes de démo. Ce document prévaut sur HECT.md pour la stratégie de reconstruction.

## 2. Architecture cible

| Couche | Responsabilité |
|---|---|
| Hydro Engine | Runtime, scènes, composants, rendu, physique, audio, input, animation, événements, sérialisation, scripting |
| Hydro Studio | Création et édition de projets, scènes, assets, composants, logique, UI, tests et export |
| Hydro Kits | Composants de gameplay extensibles, prefabs, assets, comportements et templates réutilisables |
| Games & Demos | Contenu et règles propres à chaque jeu |

Le runtime ne dépend jamais du Studio, d'un kit ou d'une démo. Le Studio utilise les API publiques du runtime et les métadonnées des extensions. Les kits dépendent des API publiques, pas des détails internes du moteur. Un jeu exporté ne doit pas nécessiter le Studio.

Un composant spécialisé est acceptable dans un kit ou une extension : il n'est pas nécessaire de transformer chaque comportement en graphe visuel complexe. Une primitive générique appartient au moteur si elle répond à un besoin transversal et possède une sémantique claire.

## 3. Règle de développement : dogfooding sans surspécialisation

Pour chaque nouvelle mécanique demandée par une démo :

1. Vérifier si elle peut être créée avec les composants, scripts et outils existants.
2. Si oui, la construire dans le projet ou le kit, idéalement depuis Studio.
3. Sinon, identifier le manque générique : runtime, API, outil d'édition ou ergonomie.
4. Ajouter la plus petite primitive réutilisable qui résout ce manque, avec un test HECT.
5. Si le besoin est spécifique au genre, l'implémenter dans le kit via les API publiques.
6. Vérifier la réutilisation dans un second scénario lorsque pertinent.

Éviter les abstractions spéculatives. Le nettoyage initial du gameplay spécifique est volontairement radical ; ensuite travailler par petits lots. Ne pas confondre nombre de composants et maturité du moteur.

## 4. Reset initial obligatoire

Avant toute modification, inventorier les modules, dépendances, composants, formats de scènes, API de scripting, fonctionnalités du Studio, tests et processus d'export. Identifier les comportements spécifiques à la démo (portes, armes, zombies, barricades, pickups, vagues, etc.) sans supposer qu'ils sont actuellement mal placés.

Produire un inventaire : élément, emplacement, dépendances, justification de son caractère générique, action. Classer : conserver une fondation générique, reconstruire une primitive générique, supprimer un élément spécifique à la démo. Ne pas déplacer automatiquement les anciens composants de gameplay dans un kit : les futurs kits seront reconstruits à partir des nouvelles API.

Avant suppression, créer un point de restauration Git (branche ou tag) et documenter l'état initial. Supprimer du code actif les composants spécifiques à la démo (DoorComponent, zombies, barricades, armes, vagues, etc. lorsqu'ils sont effectivement spécifiques), leurs systèmes, registrations, panneaux Studio dédiés, références et tests obsolètes. Retirer l'ancienne démo du projet actif ; ne pas migrer ses scènes, prefabs ni règles. Ne pas supprimer les assets indépendants réutilisables sans nécessité. Vérifier la compilation, les tests des fondations, le lancement du Studio et la création d'un projet vide. Aucun adaptateur de compatibilité pour l'ancienne démo ne doit subsister.

## 5. Primitives génériques prioritaires

- Scènes, entités, hiérarchie, transforms locales/globales, activation et lifecycle.
- Rendu : meshes, matériaux, textures, lumières, caméras, visibilité.
- Physique : colliders, triggers, rigidbodies, raycasts, couches et masques.
- Input : actions nommées, bindings clavier/souris/manette, états pressé/maintenu/relâché.
- Animation : propriétés animables, clips, transitions, interpolation, événements de fin.
- Audio : sources, lecture, arrêt, spatialisation et groupes de volume.
- Logique : événements, conditions, actions, variables typées, références d'entités, timers.
- Prefabs : instances, overrides, duplication, mise à jour et références stables.
- UI : textes, images, boutons, layout, événements et liaison aux variables.
- Assets : import, références stables, validation et gestion des dépendances.
- Scripting/extensions : accès documenté aux API publiques et aux propriétés éditables.

Prioriser les primitives nécessaires au prochain scénario jouable. Ne pas implémenter simultanément tous les systèmes avancés.

## 6. Logique visuelle MVP

Commencer par un éditeur simple de règles Event → Conditions → Actions, plutôt qu'un clone complet des Blueprints. Les règles sont sérialisables, exécutables dans le runtime exporté et éditables depuis l'inspecteur.

### Événements

On Start, On Interact, On Trigger Enter/Exit, On Collision, On Input Action, On Timer, On Animation Finished, On Variable Changed, événement personnalisé. Les événements de gameplay spécialisés peuvent être fournis par les kits.

### Conditions et actions

Comparaisons typées, booléens, AND/OR, références valides. Modifier une variable, activer/désactiver une entité, déplacer/faire pivoter, jouer une animation ou un son, instancier/détruire un prefab, déclencher un événement, démarrer/arrêter un timer, changer de scène, mettre à jour une UI.

### Contrat technique

Définir un registre extensible des événements/conditions/actions avec identifiant stable, types des paramètres, valeurs par défaut et métadonnées d'inspecteur. Séparer définition sérialisée et état d'exécution par instance. Valider les références et types avant exécution. Définir l'ordre des actions, la gestion des erreurs, les événements réentrants et une limite d'exécution pour éviter les boucles infinies. Les actions asynchrones doivent avoir une sémantique explicite ; ne pas présumer qu'une animation est terminée dès son lancement.

Studio doit afficher les erreurs de validation, les événements déclenchés et les actions exécutées en Play Mode. Les règles doivent supporter undo/redo et sauvegarde/rechargement. Reporter les graphes complexes, sous-graphes et machines à états avancées après validation du MVP.

## 7. Cas de référence : porte interactive

Créer une porte depuis Studio : Transform, Mesh Renderer, Collider, interaction générique, animation ou interpolation, source audio, logique et variable booléenne IsOpen. Configurer le pivot et la cible de rotation. On Interact : si fermée et non occupée par une transition, lancer l'ouverture et le son ; sinon lancer la fermeture selon les conditions configurées. Utiliser un état de transition pour éviter les déclenchements concurrents. Le collider doit suivre le comportement physique attendu.

Enregistrer en prefab avec angle, durée, son et interaction configurables. Instancier deux portes avec états indépendants. Tester sauvegarde/rechargement, duplication, export et interactions répétées. Réutiliser les mêmes primitives pour un coffre et une plateforme mobile. Aucun changement du runtime spécifique à ces trois objets ne doit être nécessaire après disponibilité des primitives.

Supprimer l'ancien DoorComponent spécifique à la démo. La nouvelle porte doit être assemblée depuis Studio avec les primitives génériques, puis enregistrée comme prefab. Aucun adaptateur historique.

## 8. Hydro Studio : expérience de création

Le parcours cible est : nouveau projet → importer/créer des assets → construire une scène → ajouter des composants → configurer les comportements → créer l'UI → Play Mode → corriger → exporter.

Priorités : hiérarchie, inspecteur généré à partir des métadonnées, gizmos, navigateur d'assets, prefabs, undo/redo, sauvegarde, Play/Stop, console et erreurs, logique visuelle MVP, éditeur de map 3D et vue 2D de dessus, édition UI, export.

Le Play Mode doit isoler les changements runtime des données d'édition sauf action explicite. Les opérations destructives doivent être réversibles lorsque possible. Les propriétés et références doivent être éditables sans modification manuelle de fichiers. Conserver une voie de scripting pour les comportements complexes.

## 9. FPS Sandbox : projet de référence

Créer une nouvelle démo FPS depuis un projet entièrement vide, sans importer les anciennes scènes, règles ou composants de gameplay. Créer une petite arène greybox, sans ambition commerciale ni direction artistique coûteuse. Utiliser le preset Modern déjà retenu pour le FPS si disponible. Le Sandbox doit être un projet consommateur du moteur, pas un module interne du runtime.

| Zone | Validation |
|---|---|
| Movement | Déplacement, saut, caméra FPS, collisions, pentes |
| Shooting | Arme de base, tir, raycast, dégâts, rechargement, cibles |
| Interaction | Porte, bouton, coffre, trigger, plateforme mobile |
| Pickups | Santé, munitions, bonus temporisé |
| AI | Bot simple, navigation, détection et comportement de base |
| Destruction | Objet destructible, événements, particules, audio |
| Game loop | Spawn, mort, respawn, score, HUD, menu et redémarrage |

Les règles FPS (armes, santé, dégâts, respawn) peuvent être des composants de FPS Kit. Ne pas intégrer de règles FPS au cœur du moteur. Le multijoueur, les classes complexes et les systèmes de progression ne sont pas des prérequis de ce MVP.

Critère de sortie : créer une nouvelle scène jouable depuis Studio, placer/configurer les prefabs, modifier les règles exposées, sauvegarder, relancer et exporter sans modification du runtime.

## 10. Kits et validation multi-genre

Transformer les nouveaux comportements FPS éprouvés en FPS Kit réutilisable : contrôleur, armes, santé/dégâts, pickups, spawn, HUD, prefabs et documentation. Les paramètres doivent être exposés dans Studio. Le Zombie Survival Kit étend ou compose le FPS Kit avec IA zombie, vagues, barricades, power-ups et conditions de victoire/défaite. Ne pas coupler le FPS Kit aux zombies.

Prévoir un second projet non-FPS minimal, par exemple un platformer 3D avec plateformes mobiles, checkpoints, collectibles et écran de victoire. Il doit réutiliser les primitives sans importer le FPS Kit. Ce test limite le risque de construire un moteur uniquement adapté aux shooters.

Les kits doivent être versionnés et déclarer leurs dépendances et compatibilités. Prévoir un mécanisme d'installation et de désinstallation sûr ; différer la marketplace jusqu'à validation du format de kit.

## 11. HECT et validation Studio-first

Conserver HECT comme référentiel de conformité technique. Ajouter une catégorie de tests de workflow Studio : création d'entités, ajout de composants, édition de propriétés, règles visuelles, prefabs, undo/redo, sauvegarde/rechargement, Play Mode et export.

Distinguer tests unitaires, intégration runtime, tests de sérialisation, tests de workflows Studio et validations manuelles. Ne jamais déclarer PASS sans assertion ou preuve d'exécution. Distinguer fonctionnalités absentes, bloquées, non applicables et non testées. Les tests critiques doivent être obligatoires pour le périmètre annoncé.

Ajouter un test de bout en bout : projet vide → scène → interaction → prefab → UI → boucle jouable → sauvegarde → export → lancement autonome. Automatiser via les API d'édition et compléter par des tests UI réels lorsque possible ; un test des API ne prouve pas à lui seul que l'interface fonctionne.

Mesurer : taux de conformité HECT, scénarios réalisables sans modification du runtime, scénarios réalisables uniquement depuis Studio, régressions, temps de création, nombre d'interventions manuelles dans les fichiers. Définir le catalogue et le dénominateur avant de calculer les taux. Ne pas confondre couverture des tests et conformité.

## 12. Roadmap incrémentale

| Phase | Livrable | Critère de sortie |
|---|---|---|
| 0 | Reset et nettoyage | Archive Git, composants spécifiques supprimés, Studio et runtime générique compilables, projet vide |
| 1 | Fondations + HECT | Tests critiques du périmètre initial exécutés |
| 2 | Studio-first MVP + Test Lab | Porte/coffre/plateforme créés et sauvegardés depuis Studio |
| 3 | FPS Sandbox | Boucle FPS générique jouable et exportable |
| 4 | FPS Kit | Réutilisation dans un nouveau projet sans patch runtime |
| 5 | Zombie Survival | Nouvelle démo créée de zéro depuis Studio avec les nouveaux kits |
| 6 | Zombie Survival Kit | Installation, personnalisation, documentation, export vérifiés |
| 7 | Projet non-FPS | Réutilisation des primitives sans dépendance FPS |

Ces phases sont des jalons, pas des silos : continuer le dogfooding et les tests à chaque lot. La démo zombie existante est abandonnée et archivée uniquement comme référence historique. Elle ne constitue plus une contrainte de compatibilité ni un test de non-régression. Ne pas attendre la complétude théorique du moteur pour créer des jeux.

## 13. Definition of Done

Pour chaque nouvelle fonctionnalité : couche propriétaire justifiée, API publique si nécessaire, propriétés exposées dans Studio lorsque pertinent, sérialisation et compatibilité vérifiées, tests HECT associés, documentation minimale, nouveaux scénarios de référence non cassés, export vérifié si concerné. Documenter les limites et résultats réels.

## 14. Instructions d'exécution pour Claude

Lire ce document et HECT.md. Commencer par inventorier le dépôt et créer le point de restauration Git. Présenter les fichiers/modules à supprimer ou conserver, puis effectuer le reset explicitement demandé. Vérifier le socle générique avant de reconstruire le Studio-first MVP et la nouvelle démo FPS depuis un projet vide. Exécuter les tests disponibles et fournir les résultats réels. Ne pas inventer de fonctionnalités existantes, de scores ou de tests réussis. Le reset du gameplay et de la démo est autorisé par ce document. Ne pas étendre les suppressions aux fondations génériques ou aux données sans rapport avec la démo. Adapter les noms et interfaces aux conventions du dépôt. À chaque lot, indiquer changements, tests, limites, risques et prochaine étape.

Objectif final : un utilisateur externe doit pouvoir créer un jeu complet depuis un projet vide, en combinant les outils de Studio, les composants, les kits et éventuellement ses propres scripts, sans modifier Hydro Engine. La facilité de création doit être mesurée par des scénarios concrets, pas par le nombre de fonctionnalités annoncées.

## 15. Critères de sortie du reset

- Aucun composant spécifique à l’ancienne démo enregistré dans le runtime ou le Studio.
- Aucun import ni dépendance du moteur vers une démo ou un kit.
- Projet vierge créé et lancé depuis Studio.
- HECT conserve les tests génériques ; les anciens tests de gameplay sont retirés ou remplacés par des tests des nouveaux kits.
- Nouvelle démo FPS construite depuis Studio, avec les nouvelles primitives et extensions publiques.
- Aucun ancien gameplay restauré pour accélérer artificiellement la nouvelle démo.
- Si une mécanique manque, développer une primitive générique ou une extension de kit, jamais un raccourci spécifique dans le runtime.
