# Hydro Prefab System
## Cahier des charges pour Claude — Studio-first

## 1. Mission
Implémenter un système générique de prefabs permettant de transformer toute hiérarchie d'entités en ressource réutilisable, configurable et distribuable. Lire HYDRO_STUDIO_FIRST_RESET.md, HYDRO_LOGIC.md et HECT.md dans le dépôt avant toute modification. Auditer les API existantes et adapter les noms et formats proposés ici. Ne pas réintroduire les composants spécifiques à l'ancienne démo. Conserver le socle générique validé. La nouvelle démo part d'un projet vide.

Un créateur doit pouvoir fabriquer un zombie, une porte, une arme, un ascenseur ou un véhicule depuis Studio, sans modifier le moteur. Les comportements spécialisés sont des ressources de projet ou de kit, pas des systèmes du cœur. Le scripting extensible reste possible pour les besoins avancés.

## 2. Modèle de données
Séparer définition de prefab, instance de scène et état runtime. Une définition contient une hiérarchie, des composants sérialisables, des références d'assets, des comportements Hydro Logic et un contrat de paramètres exposés. Utiliser des identifiants persistants indépendants des noms et chemins. Chaque entité interne et paramètre possède un identifiant stable. Chaque instance possède ses propres identifiants runtime et une table de correspondance des identifiants internes. Ne jamais sérialiser des handles runtime.

Exemple indicatif (adapter au format existant) :

```json
{
  "schemaVersion": 1,
  "assetId": "prefab-zombie-example",
  "rootId": "root",
  "entities": [{"id":"root","components":[]}],
  "parameters": [{"id":"speed","label":"Movement Speed","type":"float","default":2.5,"min":0,"binding":{"entity":"root","variable":"movementSpeed"}}],
  "dependencies": ["asset-zombie-mesh", "logic-zombie"]
}
```

Les identifiants ci-dessus sont illustratifs ; utiliser le générateur d'identifiants du projet. Le prefab réel contient les composants et comportements nécessaires. Le registre des composants définit types, valeurs par défaut, contraintes, sérialisation et migrations. Les références externes sont des références d'assets ou des slots explicites, jamais des pointeurs implicites vers une scène d'origine.

## 3. Workflow Studio (P0)
- Sélectionner une entité et ses descendants, puis Create Prefab ; choisir nom et destination ; proposer de remplacer la sélection par une instance liée sans changer son placement.
- Glisser un prefab depuis Asset Browser vers viewport ou hiérarchie ; prévisualiser le placement et instancier avec une transaction undo/redo.
- Double-cliquer pour ouvrir un mode d'édition isolé ; afficher clairement la ressource éditée et les modifications non sauvegardées.
- Inspecteur : afficher paramètres exposés en premier, composants avancés ensuite ; recherche, catégories, infobulles, valeurs par défaut et erreurs contextualisées.
- Actions : Open Source, Apply Selected Overrides, Revert Selected Overrides, Revert All, Unpack, Duplicate. Demander confirmation avant une modification globale ou destructive.
- Sauvegarder, fermer et rouvrir : les liens et overrides restent identiques. Play Mode ne modifie pas les assets sauf action explicite autorisée.

## 4. Instanciation et cycle de vie (P0)
Instancier en deux passes : créer toutes les entités puis résoudre les références internes et initialiser les composants. Appliquer paramètres et overrides avant les callbacks de démarrage. Définir un ordre stable compatible avec Hydro Logic. Les références obligatoires manquantes produisent un diagnostic ; aucune instance partiellement initialisée ne doit être publiée. Destruction : libérer abonnements, timers, navigation, physique et ressources possédées. Les assets immuables peuvent être partagés, jamais les variables mutables d'instance. Supporter spawn/despawn runtime depuis Hydro Logic et API de scripting. Le runtime exporté ne dépend pas de Studio.

## 5. Paramètres exposés (P0)
Types initiaux : bool, int, float, string, enum, vector, color, référence asset, référence entité/slot. Métadonnées : label, description, groupe, unité, valeur par défaut, bornes, visibilité et caractère obligatoire. Exposer une propriété de composant ou variable Hydro Logic par binding typé. Les valeurs invalides sont rejetées avec diagnostic ; pas de coercition silencieuse. Renommer un label ne casse pas les bindings. Les références d'entités externes sont assignées par instance. Les paramètres exposés constituent l'API publique du prefab ; les changements incompatibles doivent être détectés.

## 6. Overrides (P0)
Stocker des patches ciblant identifiants stables de l'entité, du composant et du champ, non une copie intégrale. Priorité : défaut du composant < définition du prefab < variante (P1) < override d'instance. L'état runtime reste séparé. MVP : valeurs de champs et paramètres ; modifications structurelles via Unpack ou édition source, avec indication claire. Une mise à jour source propage uniquement les champs non surchargés. Un champ supprimé produit un override orphelin visible, jamais appliqué à un autre champ. Apply Selected modifie la source après aperçu des impacts et reste annulable. Revert restaure la valeur héritée. Tester renommages, déplacements, suppression de champs et conflits.

## 7. Variantes et imbrication (P1)
Une variante référence un prefab parent et contient des patches ; permettre Walker, Runner et Tank sans dupliquer la logique. Détecter cycles et parents manquants avant sauvegarde/import. Une instance imbriquée garde son identité, ses paramètres et son lien source ; les chemins d'identité traversent les frontières d'imbrication. Définir les limites d'édition et de propagation. Refuser les dépendances cycliques avec le chemin du cycle. Prévoir une profondeur maximale configurable. Les variantes structurelles avancées sont hors MVP.

## 8. Intégration Hydro Logic
Chaque instance possède ses variables locales et son état. Exposer les paramètres avant On Start. Actions génériques : Spawn Prefab (asset, transform, paramètres, parent optionnel, résultat entity), Destroy Entity, Set/Get Parameter si autorisé, Emit Event. Les références Self et enfants sont remappées ; les références externes utilisent des slots. Les événements entre objets passent par des contrats génériques documentés. Les erreurs de binding sont visibles dans l'éditeur et le debugger. Aucun événement On Zombie Killed dans le moteur : un kit peut déclarer un événement personnalisé équivalent.

## 9. Assets, sauvegarde et export
Index des dépendances transitives : meshes, textures, matériaux, animations, audio, logique, UI, prefabs. Les déplacements/renommages d'assets ne cassent pas les références. Versionner le schéma ; migrations testées et sauvegarde atomique. Les assets manquants apparaissent comme erreurs explicites ; bloquer l'export si une dépendance obligatoire manque. Le build inclut les ressources nécessaires aux spawns dynamiques déclarés. Pas de dépendance aux chemins absolus du poste de création. Définir les API de résolution et de validation partagées avec Hydro Package System.

## 10. Performance et diagnostics
Mesurer instanciation, destruction, allocations, mémoire et coût des comportements avec 1, 100 et 1000 instances sur une machine de référence documentée. Ne pas imposer de seuil arbitraire avant baseline ; fixer ensuite des budgets reproductibles. Pooling optionnel après profilage, avec réinitialisation intégrale de l'état. Inspecteur runtime : source, variante, overrides, variables, dépendances et erreurs. Aucun log par frame par défaut.

## 11. Scénarios de référence
P0 : porte interactive (transform, collider, logique), caisse de soins (trigger, variable, destruction), plateforme mobile (animation/transform), zombie simplifié (navigation, état, animation, dégâts via logique). Le zombie complet dépend de primitives réellement disponibles ; ne pas simuler celles qui manquent. P1 : variantes Walker/Runner/Tank et prefab arme imbriqué. Paramètres zombie proposés : health, speed, damage, detectionRange, attackRange, cooldown ; valeurs indicatives et modifiables. Tester dans un projet vierge, puis dans un genre non FPS.

## 12. HECT et HCB
Ajouter des tests automatisés avec assertions : création/round-trip ; remapping interne ; isolation de deux instances ; paramètres avant démarrage ; validation de type ; propagation source ; préservation/revert des overrides ; override orphelin ; undo/redo ; spawn/despawn ; références manquantes ; migration ; export autonome ; variantes et cycles (P1) ; imbrication (P1). Tester également l'absence de fuite d'abonnements après destruction. Les fonctionnalités non implémentées restent NOT_IMPLEMENTED ; les validations manuelles restent PENDING_MANUAL. HCB : mesurer temps et erreurs pour créer une porte, exposer un paramètre, instancier dix objets et créer une variante. Aucun temps inventé.

## 13. Roadmap et Definition of Done
P0 : audit, registre/format, instanciation, édition Studio, paramètres, overrides, Hydro Logic, export et tests. P1 : variantes, imbrication, intégration package et diagnostics avancés. P2 : pooling avancé, variantes structurelles, outils de masse. Chaque phase livre une tranche utilisable, documentée et testée. Critère final : créer depuis Studio un prefab réutilisable, le placer dans un projet vierge, modifier ses paramètres, jouer et exporter sans modification du moteur. Fournir liste des fichiers modifiés, résultats HECT réels, limites et prochaines étapes. Ne pas annoncer une fonctionnalité validée sans preuve.
