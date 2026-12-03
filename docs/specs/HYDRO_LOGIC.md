# Hydro Logic --- Spécification technique

## 1. Mission

Implémenter Hydro Logic, le système natif de programmation visuelle de Hydro Studio. Permettre de construire, tester, déboguer et exporter des comportements de jeu sans modifier le moteur ni écrire de code pour les scénarios courants.

Lire HECT.md et HYDRO_STUDIO_FIRST_RESET.md s'ils sont présents dans le dépôt. Auditer les fondations génériques existantes avant de choisir les interfaces techniques. Le reset du gameplay reste applicable : ne pas réintroduire DoorComponent, ZombieComponent, WeaponComponent ou autres composants spécifiques à l'ancienne démo. Conserver les fondations génériques valides. La nouvelle démo part d'un projet vide.

## 2. Principes non négociables

-   Studio-first : toute logique courante est éditable visuellement.
-   Architecture indépendante des genres de jeu.
-   Composition plutôt que multiplication de composants spécialisés.
-   Runtime indépendant du Studio ; fonctionnement identique dans un jeu exporté.
-   Données sérialisables, versionnées, inspectables et compatibles avec Git.
-   Aucun résultat simulé, bouton factice ou action silencieusement ignorée.
-   Réutiliser les systèmes existants via des adaptateurs plutôt que dupliquer la physique, l'audio ou l'ECS.
-   Prévoir une API d'extension pour les kits et les scripts avancés.

## 3. UX : Event Sheets

Choix proposé pour le MVP : feuilles d'événements lisibles, inspirées de GDevelop, plutôt qu'un graphe de nœuds. Une règle contient un événement déclencheur, zéro ou plusieurs conditions et une liste ordonnée d'actions. Les conditions sont combinées par AND par défaut ; les groupes OR et NOT sont explicites.

``` text
WHEN On Interact (Self)
IF   Self.IsOpen == false
DO   Animate Rotation (Self, Y, 90°, 0.5s)
     Play Sound (Self, DoorOpen)
     Set Variable (Self.IsOpen, true)
```

L'utilisateur choisit les opérations dans un catalogue searchable, configure leurs paramètres avec des champs typés et sélectionne les entités depuis la scène. Aucune syntaxe textuelle obligatoire.

Prévoir : onglet Logic, feuilles locales et de scène, groupes repliables, recherche, duplication, copier/coller, drag-and-drop, activation/désactivation, commentaires, undo/redo, erreurs inline, sélection des références, templates de règles. Réutiliser les conventions visuelles du Studio existant.

## 4. Modèle de données

Définir un format canonique indépendant de l'UI. Exemple indicatif (adapter au dépôt) :

``` json
{
  "schemaVersion": 1,
  "id": "door-logic",
  "variables": [{"id":"is-open","name":"IsOpen","type":"bool","default":false}],
  "rules": [{
    "id":"open-rule",
    "enabled":true,
    "event":{"type":"interaction.received","target":"self"},
    "conditions":{"op":"and","items":[{"type":"compare","left":{"variable":"is-open"},"operator":"eq","right":false}]},
    "actions":[{"type":"transform.tweenRotation","target":"self","axis":"y","degrees":90,"duration":0.5},{"type":"variable.set","variable":"is-open","value":true}]
  }]
}
```

Utiliser des identifiants stables pour règles, variables, entités et assets. Les noms sont des labels modifiables. Prévoir migrations, validation de schéma, références cassées visibles et sérialisation déterministe. Une opération inconnue doit produire un diagnostic explicite sans destruction des données.

## 5. Architecture

-   Logic Core : types, schéma, validation, expressions, registre des opérations.
-   Logic Runtime : dispatch des événements, évaluation des conditions, exécution des actions, timers, contexte et état par instance.
-   Engine Adapters : interfaces vers ECS, input, physique, animation, audio, UI, scènes et assets.
-   Logic Studio : édition, inspection, sélection, validation et debugger.
-   Logic Extensions : enregistrement versionné des opérations personnalisées et métadonnées d'édition.
-   Logic Tests : tests unitaires, intégration, export et scénarios HECT.

Le runtime ne dépend jamais des modules UI. Ne pas imposer de langage ou de framework nouveau sans audit. Le même format de données doit être consommé par le Studio et le runtime exporté.

## 6. Variables et expressions

Types MVP : bool, int, float, string, Vector2, Vector3, EntityRef, AssetRef, enum. Ajouter listes et structures dans une phase ultérieure si nécessaire.

Scopes : local à une instance, scène, session de jeu ; persistance disque explicite uniquement. Les variables de prefab ont des valeurs par défaut et des overrides par instance. Ne jamais partager accidentellement un état mutable entre deux instances.

Expressions typées : littéraux, références de variables, propriétés exposées, payload d'événement, opérations arithmétiques, comparaisons, logique booléenne, clamp, distance, random avec seed contrôlable. Pas d'eval arbitraire. Détecter incompatibilités de types, division par zéro et références invalides.

## 7. Catalogue MVP

  --------------------------------------------------------------------------------------------------------------------------
  Domaine                 Événements                                 Conditions / actions
  ----------------------- ------------------------------------------ -------------------------------------------------------
  Lifecycle               On Start, On Update, On Destroy            Enable/Disable, Spawn, Destroy

  Input                   Pressed, Released, Held, Action            Is Action Down

  Interaction             On Interact, Custom Event                  Emit Event, Has Tag

  Physique                Trigger Enter/Exit, Collision Enter/Exit   Raycast, Apply Force, Set Velocity

  Transform               Tween Completed                            Set Position/Rotation/Scale, Translate, Rotate, Tween

  Variables               Variable Changed                           Compare, Set, Add, Subtract, Toggle

  Temps                   Timer Completed                            Start/Stop Timer, Wait

  Animation               Animation Completed                        Play, Stop, Set Parameter

  Audio                   Audio Completed si disponible              Play, Stop, Set Volume

  Scène                   Scene Loaded                               Load Scene, Restart Scene

  UI                      Button Clicked si disponible               Set Text, Set Visible

  Debug                   ---                                        Log, Assert
  --------------------------------------------------------------------------------------------------------------------------

Les opérations dépendant d'un système absent doivent être signalées comme indisponibles, jamais simulées. Priorité initiale : lifecycle, variables, événements, transform, input, triggers, timers et prefabs. Ajouter les autres adaptateurs selon les capacités réelles du moteur.

## 8. Sémantique du runtime

-   Ordre documenté : collecte des événements, évaluation, actions, application différée des mutations structurelles ECS aux points sûrs.
-   Ordre stable des règles et actions pour une même entrée ; ne pas promettre une déterminisme physique interplateforme non vérifié.
-   On Start une fois par activation selon une convention explicite ; On Update une fois par frame ; physique sur tick fixe si disponible.
-   Événements custom typés, payload accessible dans le contexte, cible explicite (self, entité, scène).
-   Les événements émis pendant une règle sont mis en file ; éviter la récursion synchrone incontrôlée.
-   Wait suspend uniquement la continuation de la règle, jamais le game loop. Capturer le contexte nécessaire et vérifier les références à la reprise.
-   Définir une politique de réentrée par règle : ignore, restart ou parallel borné. Valeur par défaut : ignore pour les règles suspendues.
-   Annuler timers et continuations lorsque leur propriétaire est détruit ou sa scène déchargée.
-   Distinguer temps de jeu et temps réel ; respecter pause et time scale.
-   Borner le nombre d'événements, actions et continuations par frame ; signaler les cycles et dépassements.
-   Une erreur doit identifier la règle et l'action, interrompre la branche fautive et préserver le reste du jeu autant que possible.

## 9. Prefabs et réutilisation

Une Logic Sheet peut être attachée à une entité, à un prefab ou à une scène. Exposer des paramètres publics dans l'inspecteur : vitesse, durée, asset sonore, références, etc. Les références internes d'un prefab sont remappées lors de l'instanciation. Les instances possèdent des états indépendants.

Permettre la création de comportements réutilisables (Logic Behaviors) à partir d'une feuille. Les kits distribuent ces comportements et prefabs, pas des composants hardcodés dans le moteur. Prévoir des événements d'entrée/sortie et des paramètres typés pour composer les comportements.

## 10. Debugger

En Play Mode, afficher les règles déclenchées, conditions vraies/fausses, valeurs des variables, actions exécutées, timers actifs et erreurs. Ajouter historique borné, filtres par entité et règle, compteurs et durée d'exécution. MVP : traces et inspection live ; ensuite breakpoints, pause et step par règle. Les outils de debug ne doivent pas imposer de coût important en build release.

Les modifications effectuées pendant Play Mode ne sont pas persistées par défaut. Prévoir une action explicite pour appliquer les changements compatibles.

## 11. Scénarios de référence --- sans code spécifique

### Porte interactive

On Interact + état Closed → tween rotation relative au pivot, son, état Opening ; On Tween Completed → Open. Interactions inverses pour fermer. Empêcher les doubles déclenchements pendant la transition.

### Ascenseur

On Interact → déplacement interpolé vers un point exposé ; On Tween Completed → état Idle. Réutiliser les mêmes primitives que la porte.

### Pickup

On Trigger Enter + tag Player → modifier une variable du joueur, jouer un son, désactiver ou détruire l'objet. Vérifier que deux collisions simultanées ne donnent pas deux récompenses.

### Objet destructible

On Custom Event Damage(amount) → soustraire Health ; si Health \<= 0 → émettre Destroyed, instancier un effet, détruire l'objet. Aucun HealthComponent spécifique imposé.

### Spawner

On Timer Completed + ActiveCount \< MaxCount → instancier un prefab à un point exposé, incrémenter compteur ; On EnemyRemoved → décrémenter. Réinitialiser proprement au changement de scène.

### Plateforme mobile et checkpoint

Créer une plateforme oscillante avec tweens et événements de fin ; enregistrer une position de checkpoint via trigger et repositionner le joueur sur événement de respawn. Ces exemples non FPS prouvent la réutilisabilité.

## 12. HECT --- conformité

Ajouter un domaine Hydro Logic au référentiel existant. Chaque test doit exécuter le vrai runtime et vérifier des résultats observables. Adapter les identifiants et commandes à HECT existant.

  ----------------------------------------------------------------------------------------------------------
  ID proposé              Test                    Assertion
  ----------------------- ----------------------- ----------------------------------------------------------
  LOG-001                 Dispatch                Une règle déclenchée exactement une fois par événement

  LOG-002                 Conditions              AND/OR/NOT corrects ; aucune action si faux

  LOG-003                 Actions                 Ordre stable et mutations attendues

  LOG-004                 Typage                  Paramètre incompatible refusé avec diagnostic

  LOG-005                 Instances               Deux prefabs n'ont pas d'état partagé

  LOG-006                 Sérialisation           Round-trip sans perte de logique

  LOG-007                 Références              Renommage préserve les liens ; suppression diagnostiquée

  LOG-008                 Timers                  Pause, reprise, annulation et destruction correctes

  LOG-009                 Réentrée                Politique respectée et concurrence bornée

  LOG-010                 Cycles                  Boucle d'événements détectée et contenue

  LOG-011                 Undo/redo               Règle et paramètres restaurés correctement

  LOG-012                 Prefab                  Remapping et overrides corrects

  LOG-013                 Export                  Même scénario fonctionnel hors Studio

  LOG-014                 Porte/ascenseur         Scénarios créés uniquement depuis Studio

  LOG-015                 Performance             Mesures reproductibles de 100/1000 instances

  LOG-016                 Erreurs                 Opération inconnue et référence invalide diagnostiquées

  LOG-017                 Migrations              Ancien schéma migré sans perte
  ----------------------------------------------------------------------------------------------------------

Utiliser les statuts HECT réels ; les tests non exécutés ne sont pas PASS. Les tests manuels d'ergonomie restent distincts des assertions automatisées. Enregistrer version, plateforme, matériel et mesures. Fixer les budgets de performance après mesure de référence, pas arbitrairement.

## 13. Hydro Creation Benchmark

Mesurer la facilité de création, séparément de HECT. Objectifs indicatifs à valider avec des utilisateurs : porte interactive en moins de 2 minutes, pickup en moins de 2 minutes, plateforme mobile en moins de 5 minutes. Zéro ligne de code pour ces scénarios.

Mesurer temps jusqu'au résultat jouable, nombre d'interactions, erreurs, recours à la documentation et modifications du moteur. Comparer éventuellement à Godot avec des tâches, assets, niveau d'expérience et critères de réussite équivalents. Ne pas publier de promesse de supériorité sans mesures.

## 14. Extensions futures --- hors MVP

Machines à états visuelles, fonctions réutilisables, listes, boucles bornées, sous-feuilles, événements UI avancés, navigation, scripts personnalisés, graphe de nœuds optionnel, réseau et réplication explicite. Hydro AI pourra générer des feuilles via le même schéma validé, avec aperçu et undo ; aucune dépendance IA pour exécuter un jeu.

Ne pas implémenter ces éléments avant validation du MVP, sauf dépendance déjà existante et nécessaire.

## 15. Roadmap d'implémentation

1.  Audit : cartographier ECS, événements, sérialisation, inspector, undo/redo, Play Mode et export ; identifier les primitives manquantes.
2.  Core : schéma, registre typé, validation, runtime minimal et tests unitaires.
3.  Studio : édition de règles, variables, sélecteurs, sauvegarde, undo/redo et Play Mode.
4.  Adaptateurs : input, transform, trigger, timer, prefab et événements custom.
5.  Debugger : traces, inspection des variables, diagnostics et limites d'exécution.
6.  Test Lab : créer les scénarios de référence depuis Studio ; automatiser les assertions HECT.
7.  Export : vérifier les mêmes comportements dans un build autonome.
8.  FPS Sandbox : partir d'un projet vide ; utiliser Hydro Logic et les primitives génériques. Toute lacune doit être analysée avant ajout au moteur.

À chaque phase, fournir fichiers modifiés, décisions architecturales, tests exécutés, résultats réels, limites et prochaine étape. Ne pas déclarer une phase terminée si ses critères échouent.

## 16. Definition of Done

-   Un utilisateur crée, modifie, sauvegarde et réutilise une règle sans code.
-   Les six scénarios de référence fonctionnent depuis Studio sans modification du moteur spécifique au scénario.
-   Les comportements restent éditables après fermeture/réouverture et fonctionnent dans un build autonome.
-   Les erreurs sont compréhensibles et les boucles incontrôlées contenues.
-   Les tests HECT obligatoires passent réellement ; les limites restantes sont documentées.
-   Aucun composant de gameplay de l'ancienne démo n'est réintroduit dans le core.

## 17. Consigne finale à Claude

Commence par l'audit et propose un plan de fichiers adapté au dépôt, puis implémente les phases incrémentalement. Ne crée pas une seconde architecture parallèle si les primitives existantes conviennent. Ne développe pas la nouvelle démo avant que le socle Logic soit validé. Documente les arbitrages et ne simule aucun résultat.

Hydro Logic doit être assez simple pour un débutant, assez extensible pour un développeur, et suffisamment générique pour créer des jeux de genres différents. La réussite se mesure aux mécaniques réalisables depuis Studio, pas au nombre de composants ajoutés au moteur.
