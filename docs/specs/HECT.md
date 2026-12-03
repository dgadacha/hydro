# HECT --- Hydro Engine Conformance Test

## 1. Mission

Implémenter dans Hydro une suite de conformité automatisée, versionnée, reproductible et extensible, accompagnée d'un laboratoire interactif dans Hydro Studio. HECT doit mesurer les capacités réellement opérationnelles du moteur, et non la présence de classes, d'API ou de boutons. Il s'agit d'un référentiel interne, pas d'une certification industrielle officielle.

## 2. Audit préalable obligatoire

Avant toute modification, inspecter le dépôt : architecture runtime, ECS ou modèle d'entités, renderer, physique, scripting, assets, Studio, formats de scènes, export, plateformes et infrastructure de tests. Identifier les API publiques, les fonctionnalités existantes, partielles et absentes. Réutiliser les conventions et dépendances existantes. Ne pas présumer du langage, du backend graphique ou de l'architecture. Produire une matrice de couverture initiale et proposer un plan d'intégration. Ne pas réécrire le moteur pour satisfaire artificiellement les tests.

## 3. Architecture cible

Adapter cette organisation au dépôt réel :

``` text
hect/
  spec/                 # référentiel versionné et profils
  runner/               # orchestration, isolation, timeouts
  suites/               # tests par sous-système
  fixtures/             # assets minimaux, scènes, données
  baselines/            # références visuelles et performances
  lab/                  # projet Hydro Test Lab
  reports/              # schémas et générateurs de rapports
  docs/                 # exécution, extension, limites
```

Séparer les tests unitaires existants des tests de conformité. Le runner doit utiliser autant que possible les API publiques du moteur, comme un développeur de jeu. Prévoir des adaptateurs pour les capacités qui exigent une fenêtre, un GPU, un périphérique ou plusieurs processus. Le laboratoire et les tests automatisés doivent partager les mêmes fixtures lorsque pertinent.

### Contrat d'un test

Chaque test possède : identifiant stable (ex. `HECT-PHY-001`), catégorie, description, version de spécification, profils concernés, criticité, prérequis, fixture, étapes, assertions, tolérances, timeout, procédure de nettoyage et preuves produites. Un test doit pouvoir être exécuté isolément, sans dépendance à l'ordre d'exécution.

Statuts : PASS, FAIL, NOT_IMPLEMENTED, BLOCKED, SKIPPED, NOT_APPLICABLE, ERROR. Un test manuel reste PENDING_MANUAL tant qu'aucune preuve de validation n'est enregistrée. Un crash, timeout ou assertion absente ne peut jamais produire PASS. Une fonctionnalité absente mais obligatoire reste un échec de qualification, même si le test ne peut pas démarrer.

## 4. Référentiel fonctionnel

Les éléments suivants constituent le catalogue cible. Leur caractère obligatoire dépend du profil versionné, jamais d'une détection automatique de ce que le moteur sait déjà faire.

  -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
  ID                      Domaine                 Scénarios et assertions minimales
  ----------------------- ----------------------- -------------------------------------------------------------------------------------------------------------------------------------------------------------------------
  CORE                    Runtime                 Initialisation, update, fixed update si applicable, arrêt propre ; ordre du lifecycle ; delta time cohérent ; pause/reprise ; absence de double initialisation.

  SCN                     Scènes et entités       Création, suppression, recherche, parentage, transformations locales/globales, changement de scène ; absence de références invalides après destruction.

  RND                     Rendu                   Afficher mesh et texture connus ; profondeur et occlusion ; transparence ; matériaux ; redimensionnement ; comparaison d'images de référence avec tolérance documentée.

  LGT                     Éclairage               Lumières supportées, ombres, environnement ; déplacement d'une lumière modifiant effectivement le rendu ; absence de valeurs non finies.

  PHY                     Physique                Chute, sol, collisions, rigidbodies, triggers, raycasts, layers, friction, restitution ; assertions numériques avec tolérances ; stabilité d'une pile d'objets.

  CHR                     Contrôleur              Déplacement, saut, gravité, pentes, marches, murs, plafond ; comportement comparable à plusieurs fréquences d'image.

  CAM                     Caméra                  Projection perspective/orthographique selon profil, suivi, orientation, changement de caméra, conversion écran/monde si exposée.

  INP                     Entrées                 Pressed/held/released, souris, actions, remapping, perte de focus ; manette si annoncée ; injection d'événements via interface de test.

  ANI                     Animation               Lecture, boucle, arrêt, animation squelettique, transitions, blending ; vérifier transformations et durée.

  AUD                     Audio                   Lecture, arrêt, boucle, volume, mixage, spatialisation ; vérifier état et signal lorsque possible ; écoute manuelle complémentaire.

  SCR                     Gameplay                Scripts/composants, événements, timers, communication, spawn/despawn, destruction ; erreurs isolées et diagnostiquées.

  AI                      Navigation              Chemin valide autour d'obstacles, destination inaccessible, poursuite, replanification si annoncée.

  UI                      Interface               Texte, boutons, HUD, menus, focus, clic, layout et résolution ; vérification des événements et du rendu.

  AST                     Assets                  Import GLB valide avec mesh, matériaux et animations selon profil ; textures et sons ; fichier corrompu ; ressources manquantes ; rechargement et libération.

  VFX                     Effets                  Émission de particules, durée de vie, arrêt, limites ; seed reproductible si disponible.

  SER                     Persistance             Sauvegarder puis recharger une scène ; comparer état sémantique, IDs, références et propriétés ; erreurs de format et compatibilité annoncée.

  PFB                     Prefabs                 Instanciation, duplication, overrides, indépendance des instances, références internes.

  NET                     Réseau                  Connexion, déconnexion, synchronisation, autorité, réplication et latence simulée si le multijoueur est annoncé.

  EDT                     Studio                  Sélection, gizmos, inspecteur, hiérarchie, undo/redo, sauvegarde, play/stop, restauration de l'état d'édition.

  MAP                     Éditeur de map          Création et modification de géométrie, placement, snapping, sauvegarde ; cohérence entre vue 2D et 3D si ces outils existent.

  BLD                     Build                   Export d'un projet minimal, lancement hors Studio, chargement des assets, interaction, fermeture propre, sur chaque cible annoncée.

  PRF                     Performance             Temps CPU/GPU, frame times, mémoire, chargement, stabilité, montée en charge et régressions.
  -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

Ne pas marquer une catégorie entière PASS parce qu'un seul scénario fonctionne. Décomposer chaque scénario en tests indépendants et vérifiables.

## 5. Profils de conformité et niveaux de maturité

Créer un manifeste versionné définissant les tests obligatoires, optionnels et hors périmètre. Profils initiaux proposés :

-   **Core 3D** : runtime, scènes, rendu minimal, caméra, input, gameplay, assets essentiels et lancement d'un projet.
-   **Hydro Studio 3D** : Core 3D + édition, sérialisation, prefabs, import et export, capacités 3D annoncées.
-   **FPS Modern** : Studio 3D + contrôleur FPS, collisions, raycasts, animation, audio, UI, IA et interactions nécessaires au preset Modern.
-   **Zombie Survival Kit** : FPS Modern + scénario d'intégration spécifique décrit ci-dessous.
-   **Multiplayer** : extension facultative tant que le réseau n'est pas une promesse produit.

Figer les exigences de chaque version de profil avant d'évaluer les résultats. Toute exclusion doit être motivée, visible et revue. Ne pas modifier un profil pour faire disparaître un échec.

Niveaux proposés :

1.  **Functional Engine** : tous les tests obligatoires Core 3D réussis.
2.  **Playable Engine** : un scénario jouable complet réussit, en plus du niveau 1.
3.  **Complete Engine** : tous les tests obligatoires du profil produit annoncé réussissent.
4.  **Production Ready** : niveau 3 + export, stabilité, budgets de performance et régressions validés sur les cibles déclarées.
5.  **Production Proven** : niveau 4 + preuves de jeux complets distribués et développés sans modifier le moteur pour contourner ses limitations. Validation humaine obligatoire.

Un niveau supérieur ne peut être attribué si un niveau inférieur échoue. Afficher le profil, sa version, la plateforme et le commit associés à toute qualification. Aucun pourcentage global ne remplace les critères bloquants.

## 6. Hydro Test Lab

Créer un véritable projet Hydro, ouvrable dans Studio et exportable comme un jeu autonome. Utiliser une esthétique de laboratoire technique sobre, lisible, avec géométrie simple et assets locaux. Ne pas dépendre de services externes ou de génération Meshy pour exécuter les tests.

Zones : accueil avec état des suites, rendu/éclairage, physique/contrôleur, animation, audio, input/UI, navigation, scripting/interactions, particules, assets/persistance, stress test. Prévoir des panneaux explicatifs, boutons de lancement, résultat attendu, résultat observé et reset de chaque station. Ajouter une téléportation ou navigation simple entre zones.

Exemples : cubes empilés, rampes, objets à pousser, cibles raycast, matériaux de référence, porte interactive, mannequin animé, source sonore spatiale, parcours IA avec obstacle, menu HUD et sauvegarde/rechargement. Les stations doivent exercer les mêmes API que les projets utilisateurs. Ne pas coder une simulation factice spécifique au laboratoire.

Séparer les observations manuelles des assertions automatiques. Un bouton « test réussi » manuel ne valide pas un test automatisé en échec.

## 7. Scénario d'intégration Zombie Survival

Utiliser le premier kit commercial envisagé comme test de bout en bout, sans transformer HECT en kit commercial. Créer une petite scène reproductible utilisant le preset FPS Modern :

1.  Créer/charger le projet, apparaître avec un contrôleur FPS et un HUD.
2.  Se déplacer, franchir un obstacle et interagir avec une porte.
3.  Faire apparaître une vague de zombies ; vérifier leur navigation et leurs interactions avec le joueur.
4.  Utiliser une arme ; vérifier raycast ou projectile, dégâts, animation et audio selon les capacités annoncées.
5.  Construire une barricade ; vérifier coût, collision, destruction et adaptation de l'IA si prévue.
6.  Ramasser un power-up ; vérifier effet, durée et expiration.
7.  Terminer une vague ; vérifier progression, score, HUD et apparition de la suivante.
8.  Tester mort, redémarrage et nettoyage des entités/timers.
9.  Sauvegarder/recharger les données promises par le kit.
10. Exporter, lancer le build autonome et rejouer le scénario minimal.

Automatiser les entrées et assertions avec une seed fixe et des conditions contrôlées. Ne pas exiger une physique parfaitement déterministe entre architectures ; employer des tolérances justifiées. Prévoir également une session manuelle de gameplay. À terme, ajouter des projets indépendants platformer, top-down et racing pour vérifier que le moteur ne devient pas exclusivement FPS.

## 8. Runner et CLI

Proposer une interface équivalente aux commandes suivantes, adaptée aux outils réels du dépôt :

``` bash
hydro test --all
hydro test --suite physics
hydro test --id HECT-PHY-001
hydro test --profile fps-modern
hydro test --headless
hydro test --profile studio-3d --report json
hydro test --suite performance --seed 42
```

Prévoir listing, filtres, seed, timeout, répétitions, sélection de plateforme/backend et chemin de rapport. Headless ne doit pas simuler une réussite GPU/audio : utiliser un backend hors écran réel lorsque possible, sinon BLOCKED explicite. Isoler les tests susceptibles de faire crasher le moteur dans des processus dédiés. Capturer logs, stack traces et captures d'écran pertinentes. Nettoyer scènes, ressources et processus entre tests. Un retry ne doit pas masquer un échec initial ; signaler les tests instables.

Codes de sortie proposés : 0 qualification demandée réussie ; 1 échec de conformité ; 2 erreur d'infrastructure ou exécution invalide. Documenter le traitement des tests bloqués obligatoires (qualification impossible).

## 9. Rapports et intégration Studio

Ajouter une section HECT dans Studio après stabilisation du runner : sélection du profil, Run All, Run Suite, Run Test, annulation, progression réelle, résultats par catégorie, détail des assertions, logs, captures, historique et comparaison avec un commit précédent. Exécuter hors du thread UI et empêcher les exécutions concurrentes incompatibles.

Produire un rapport JSON machine-readable, un rapport HTML autonome et si possible JUnit XML pour CI. Inclure : version HECT, profil/version, commit moteur, build, OS, CPU/GPU, backend, seed, date, durée, liste des tests, statut, valeurs attendues/observées, tolérances, preuves et raisons de blocage. Ne jamais afficher de résultats fictifs comme des résultats réels.

Indicateurs : couverture d'exécution = tests obligatoires effectivement évalués / total obligatoire ; conformité = tests obligatoires PASS / total obligatoire ; réussite des tests exécutés = PASS / (PASS + FAIL + ERROR). Afficher séparément NOT_IMPLEMENTED, BLOCKED, SKIPPED, PENDING_MANUAL et NOT_APPLICABLE. Les tests hors périmètre ne comptent pas dans le total obligatoire. Si le dénominateur est nul, afficher N/A. Qualification seulement si tous les tests obligatoires sont PASS, y compris les validations manuelles requises dûment attestées.

## 10. Performance et stabilité

Créer des scènes de charge paramétrables (entités, meshes, lumières, rigidbodies, particules, agents). Mesurer frame time médian, p95/p99, CPU/GPU si instrumentés, mémoire et durée de chargement. Inclure warmup, plusieurs répétitions et conditions d'exécution documentées. Ajouter un test prolongé avec cycles spawn/despawn, changement de scène et rechargement pour détecter les fuites et crashes.

Ne pas imposer un seuil FPS universel. Définir des budgets par plateforme, résolution, qualité, matériel et profil après mesure initiale. Comparer les performances uniquement entre configurations comparables. Les seuils provisoires doivent être identifiés comme tels. Ne jamais mettre à jour automatiquement une baseline pour faire passer une régression.

## 11. CI et non-régression

Intégrer progressivement : smoke tests rapides à chaque changement ; suite fonctionnelle complète avant fusion selon coût ; tests GPU et builds sur runners adaptés ; stress et endurance périodiques. Archiver rapports et preuves. Bloquer une release si un test obligatoire du profil publié échoue ou reste non validé. Une fonctionnalité encore en développement peut rester NOT_IMPLEMENTED sans bloquer toutes les contributions, mais ne peut pas être annoncée conforme.

Tester HECT lui-même : assertions volontairement fausses, crash simulé, timeout, fixture absente, rapport incomplet, profil inconnu et annulation. Vérifier que chacun produit le statut et code de sortie attendus. Ajouter au moins un contrôle négatif par famille critique afin de démontrer que le test détecte réellement une panne.

## 12. Ordre d'implémentation

-   Phase 0 : audit, matrice des capacités et définition des profils.
-   Phase 1 : manifeste, runner, statuts, assertions, fixtures, CLI et rapports JSON ; tests du runner.
-   Phase 2 : suites Core 3D, tests de rendu/physique/input/assets et export minimal selon capacités réelles.
-   Phase 3 : Hydro Test Lab et suites Studio, animation, audio, UI, scripting, IA, particules et persistance.
-   Phase 4 : scénario Zombie Survival, tests de performance et intégration CI.
-   Phase 5 : interface Studio, rapports HTML, historique et documentation publique du référentiel.

Livrer par incréments fonctionnels. Ne pas attendre que toutes les fonctionnalités du moteur existent pour mettre HECT en service. Ne pas ajouter des systèmes moteur entiers uniquement pour obtenir un rapport vert ; enregistrer les lacunes et proposer des tickets séparés.

## 13. Critères d'acceptation de la première livraison

-   HECT s'exécute depuis le dépôt avec une commande documentée.
-   Le profil Core 3D est explicite et versionné, avec couverture réelle des domaines critiques existants et lacunes visibles.
-   Les tests sont isolés, répétables et comportent des assertions observables.
-   Une assertion volontairement incorrecte provoque un échec réel et un code de sortie non nul.
-   Le rapport contient les preuves et ne confond pas fonctionnalité absente et réussite.
-   Les tests existants de Hydro continuent de fonctionner ; aucune régression introduite n'est dissimulée.
-   Les commandes exécutées, résultats réellement observés, fichiers modifiés, limitations et prochaines étapes sont documentés.

## 14. Consigne finale à Claude

Commence par analyser le dépôt, puis implémente la phase 1 et les premiers tests Core 3D réellement exécutables. Ne te limite pas à rédiger une proposition d'architecture. Lance les tests disponibles, corrige les défauts du runner, puis présente le rapport initial réel. Poursuis les phases suivantes par incréments en respectant l'architecture existante. Si une capacité ou une plateforme est inaccessible, documente précisément le blocage au lieu d'inventer un résultat. HECT doit devenir la source de vérité de ce que Hydro sait effectivement faire, avec un périmètre clair et des preuves reproductibles.
