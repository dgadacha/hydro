# Hydro Reference Game Benchmark (HRGB)

## Mission pour Claude
Construire un référentiel reproductible de capacités à partir de jeux réels. HRGB mesure la couverture fonctionnelle ; HECT mesure la conformité technique ; HCB mesure la facilité de création. Aucun de ces indicateurs ne remplace les autres.

Lire HECT.md, HYDRO_STUDIO_FIRST_RESET.md, HYDRO_LOGIC.md, HYDRO_PREFAB_SYSTEM.md et HYDRO_PACKAGE_SYSTEM.md. Respecter le reset : aucune récupération des composants spécifiques à l'ancienne démo. Conserver les fondations génériques valides. Recréer les démonstrations depuis des projets vierges.

## 1. Références et isolation
Commencer par Doom 3 (2004), https://github.com/id-Software/DOOM-3. Ne pas confondre avec BFG. Cloner dans un dossier externe au dépôt Hydro, en lecture seule pour l'analyse. Enregistrer URL, commit (`git rev-parse HEAD`), date, licence et périmètre. Ne jamais ajouter le dépôt de référence aux dépendances de compilation ou aux packages Hydro.

Le code GPL est une référence documentaire, pas une bibliothèque à intégrer. Ne copier ni traduire le code, les shaders, les scripts ou les données du jeu. Produire des spécifications comportementales indépendantes et des implémentations originales ; demander une revue juridique avant toute réutilisation de code GPL dans un produit propriétaire. Les ressources commerciales ne sont pas présumées libres. Utiliser des assets originaux ou licenciés. Ne pas redistribuer le jeu ni reproduire ses niveaux, personnages ou marques dans un kit commercial.

## 2. Protocole d'audit
1. Inventorier l'arborescence, les modules, les outils, les formats, les classes d'entités et les points d'entrée. Relever aussi les capacités pilotées par les données et scripts, qui peuvent être absents du dépôt.
2. Pour chaque sous-système, relever les comportements observables, entrées, sorties, états, dépendances, erreurs et cas limites. Documenter les chemins, symboles et lignes au commit fixé. Ne pas copier les implémentations.
3. Distinguer capacité générique, mécanique composée, contenu artistique et contrainte historique. Ne pas imposer les algorithmes ou formats historiques à Hydro.
4. Vérifier les comportements via documentation et, si disponible légalement, exécution du jeu. Marquer les éléments non vérifiables UNKNOWN ; ne pas inférer une couverture complète à partir des noms de fichiers.
5. Dédupliquer les capacités entre modules et références. Assigner un identifiant stable à chaque exigence. Relier chaque mécanique à plusieurs capacités si nécessaire.
6. Auditer Hydro après reset : code, API, Studio, sérialisation, runtime exporté, tests existants. Remplir HYDRO_CAPABILITY_MATRIX.md avec des preuves et non des estimations.
7. Prioriser les écarts par dépendances, valeur de réutilisation et blocage des scénarios. Implémenter par tranches verticales : primitive, outil Studio, test HECT, prefab de démonstration, export.

## 3. Architecture cible
- Engine : ECS, rendu, physique, navigation, audio, animation, événements, ressources, persistance.
- Studio : création, inspecteur, éditeurs, diagnostics, play mode, export.
- Hydro Logic : événements, conditions, actions, variables typées, états et comportements réutilisables.
- Prefabs : références stables, paramètres exposés, overrides, variantes et composition.
- Packages : distribution de ressources et dépendances, sans modification du moteur.
- Games : assemblage de contenus et comportements. Aucun DoorComponent, DemonComponent ou système de campagne codé en dur pour une référence.

Avant chaque ajout, démontrer pourquoi les primitives existantes ne suffisent pas et donner deux usages hors du jeu de référence. Préférer une extension générique à une API spécialisée. Ne pas sur-généraliser avant d'avoir un cas concret.

## 4. Fiche de capacité obligatoire
ID, domaine, description observable, source (commit/chemin/symbole/lignes), niveau de confiance, scénario minimal, préconditions, résultat attendu, cas négatifs, dépendances, primitive Hydro, parcours Studio, mode de réalisation (no-code / script projet / extension / modification moteur), test HECT, mesure HCB, preuve d'export, priorité, statut et blocages.

## 5. Niveaux HRGB
- L1 : toutes les primitives obligatoires du périmètre passent leurs tests runtime.
- L2 : toutes les mécaniques obligatoires sont reproductibles avec les API publiques, sans modifier le moteur.
- L3 : toutes les mécaniques du périmètre no-code sont réalisables dans Studio, sauvegardables et réutilisables.
- L4 : une tranche de jeu originale complète combine ces mécaniques et fonctionne en build autonome.
- L5 : un jeu original de portée fonctionnelle équivalente est créé, testé, exporté et rejoué par un tiers ; tous les scénarios obligatoires passent. Les exclusions sont publiées.

Un niveau exige les précédents. Aucun pourcentage moyen ne compense un blocage obligatoire. Ne jamais présenter HRGB comme certification officielle.

## 6. Mesures et preuves
Calculer séparément couverture runtime, Studio, no-code, export et tests. Dénominateur = exigences obligatoires applicables du périmètre versionné ; UNKNOWN et BLOCKED restent au dénominateur. N/A exige justification. Publier les nombres bruts et le commit Hydro. HCB mesure durée, étapes, erreurs et lignes de code projet sur des tâches comparables ; utiliser des testeurs externes, mêmes ressources et critères de réussite. Les objectifs de temps ne sont pas des résultats.

## 7. Livrables et automatisation
Produire HRGB_DOOM3.md enrichi, HYDRO_CAPABILITY_MATRIX.md complété, un inventaire machine-readable JSON/CSV (IDs stables), une roadmap ordonnée par dépendances et les tests HECT correspondants. Intégrer les rapports à la CI sans dépendre des assets commerciaux. Conserver les résultats historiques par commit ; une modification de périmètre doit être visible.

## 8. Diversification
Après la tranche Doom 3, analyser Quake III Arena (bots et réseau), puis une référence platformer et une référence course dont la licence et les sources sont vérifiées. Réutiliser les IDs existants. Ne pas considérer la couverture FPS comme preuve de polyvalence universelle.

## 9. Critères d'acceptation de l'audit
Chaque module du dépôt est classé analysé, hors périmètre justifié ou bloqué. Chaque capacité confirmée possède une preuve et un scénario. Chaque lacune Hydro possède une dépendance et un critère de réussite. Aucune couverture fictive. Présenter le rapport et le plan avant de lancer une refonte massive.
