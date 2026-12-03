# Hydro Package System
## Cahier des charges pour Claude — Kits et distribution

## 1. Mission et périmètre
Créer un système de packages permettant de distribuer des prefabs, comportements Hydro Logic, assets, scènes, UI et documentation sous forme de kits réutilisables. Lire HYDRO_PREFAB_SYSTEM.md, HYDRO_LOGIC.md, HYDRO_STUDIO_FIRST_RESET.md et HECT.md. Auditer le dépôt et adapter les conventions proposées. Le moteur ne doit connaître aucun genre de jeu spécifique. Le premier scénario commercial sera Zombie Survival Kit, recréé depuis zéro via Studio. Le MVP est local/offline ; marketplace, paiement et DRM ne sont pas requis.

## 2. Principes
Un package est une unité de distribution versionnée, non une copie opaque d'un jeu. Il peut contenir des briques indépendantes et des scènes exemples. L'utilisateur peut configurer les paramètres, créer des variantes et modifier ses propres copies. Séparer contenu installé, contenu utilisateur et caches. Une mise à jour ne doit jamais écraser les modifications utilisateur silencieusement. Préférer les API publiques et contrats de paramètres aux références internes fragiles.

## 3. Format proposé
Archive ZIP avec extension .hydropack (choix indicatif, adapter aux conventions existantes). Manifest UTF-8 à la racine, ressources dans des chemins relatifs normalisés, documentation et licences incluses. Aucun exécutable natif dans le MVP. Exemple :

```text
manifest.json
assets/prefabs/
assets/logic/
assets/models/
assets/materials/
assets/audio/
assets/ui/
assets/scenes/
docs/README.md
licenses/
```

```json
{
  "schemaVersion": 1,
  "id": "hydro.zombie-survival",
  "name": "Zombie Survival Kit",
  "version": "1.0.0",
  "publisher": "Hydro",
  "engineCompatibility": ">=0.1.0 <0.2.0",
  "dependencies": [{"id":"hydro.fps-core","version":"^1.0.0"}],
  "entryPoints": [],
  "assets": [],
  "license": "LicenseRef-Hydro-Kit"
}
```

Versions et noms illustratifs, non versions réelles. Chaque entrée asset contient ID stable, type, chemin et hash SHA-256. Entry points déclarent templates/scènes de démonstration et ressources publiques. Déclarer capacités runtime requises et version des schémas. Documenter précisément la grammaire des plages de versions et les migrations supportées. Un hash vérifie l'intégrité, pas l'identité de l'éditeur.

## 4. Création de package dans Studio (P0)
Package Builder : choisir ressources publiques, nom, ID, version, description, auteur, icône, compatibilité, documentation et licence. Calculer la fermeture transitive des dépendances via le registre d'assets. Afficher les dépendances incluses, externes et manquantes, les tailles et conflits. Ne pas embarquer automatiquement tout le projet. Exclure caches, secrets, clés API Meshy, fichiers temporaires et données personnelles. Les ressources externes doivent être déclarées comme dépendances ou incluses si leur licence le permet. Valider les références, schémas et droits déclarés avant export ; les droits réels restent à vérifier par l'auteur. Produire une archive reproductible à contenu identique si possible (ordre et métadonnées normalisés).

## 5. Import local (P0)
Glisser-déposer ou Import Package. Prévisualiser contenu, version, éditeur déclaré, compatibilité, dépendances, conflits et licence. Installer uniquement après validation et confirmation. Extraire dans un staging isolé, vérifier manifest et hashes, résoudre références, puis commit atomique ; rollback complet si échec. Ne jamais écraser un asset utilisateur. Une installation répétée de même ID/version/hash est idempotente ; même ID/version avec contenu différent est un conflit. Ne pas exécuter de logique lors de l'import. Enregistrer l'installation dans le registre projet et le lockfile.

## 6. Identité et résolution des ressources
Utiliser identité canonique package ID + asset ID, indépendante du chemin local. Réutiliser le résolveur du système prefab. Les ressources projet ont leur propre namespace. Les copies éditables reçoivent de nouveaux IDs ; remapper les références internes du groupe copié et conserver les dépendances externes intentionnelles. Les instances liées conservent leurs overrides. Un asset supprimé dans une mise à jour ne doit pas être remplacé arbitrairement par un asset de même nom. Diagnostiquer toutes les références cassées avant commit.

## 7. Dépendances et versions (P0/P1)
Adopter SemVer pour les packages : major incompatible, minor ajout compatible, patch correction compatible. P0 : dépendances locales déjà disponibles, vérification de compatibilité et versions exactes verrouillées. P1 : résolution transitive des plages, choix déterministe, rapport de conflits et cycles. Une seule version par package et projet pour commencer. Le lockfile enregistre versions exactes, hashes et source ; il est partageable avec le projet. Aucun téléchargement implicite. Si une dépendance manque, proposer de sélectionner son archive. Les mises à jour du moteur et des packages sont des opérations distinctes. Refuser une incompatibilité plutôt que forcer silencieusement l'installation.

## 8. Package Manager dans Studio
Onglets Installed et Local Packages ; recherche, catégories, version, état de compatibilité, dépendances, documentation. Actions Import, Inspect, Open Assets, Update, Uninstall, Export. Asset Browser distingue contenu installé et contenu projet. Glisser un prefab installé dans la scène doit fonctionner comme un prefab local. Proposer Create Variant ou Copy to Project pour personnaliser ; contenu installé en lecture seule par défaut. Afficher clairement la provenance et les modifications locales. L'utilisateur n'a pas besoin de comprendre le manifest pour utiliser un kit.

## 9. Mise à jour et désinstallation (P1)
Prévisualiser différences de versions, assets ajoutés/supprimés, paramètres modifiés, références affectées et dépendances. Vérifier les migrations de schéma et les overrides orphelins. Sauvegarder registre, lockfile et contenu affecté ; appliquer transactionnellement et permettre rollback. Conserver les copies utilisateur ; propager les changements compatibles aux instances liées. Désinstallation : calculer les dépendants et usages dans les scènes/logic/prefabs ; bloquer si requis ou proposer une migration/copie explicite. Ne jamais supprimer les ressources utilisateur. Les caches inutilisés peuvent être nettoyés séparément.

## 10. Sécurité et confiance
Traiter toute archive comme non fiable. Rejeter chemins absolus, traversées de répertoires, liens symboliques, fichiers spéciaux, doublons normalisés et collisions de casse ; limiter nombre de fichiers, taille décompressée et ratio de compression. Valider types, schémas et hashes avant publication. Ne pas charger de plugin natif ni lancer de script d'installation. Hydro Logic importé ne s'exécute qu'en Play/Runtime ; respecter les capacités autorisées et signaler les actions sensibles. Aucun accès arbitraire au système de fichiers, réseau ou processus depuis la logique non approuvée. Si le scripting avancé n'est pas isolé, l'exclure des packages non fiables du MVP. P2 : signatures vérifiables et registre de confiance ; ne pas présenter un auteur déclaré comme vérifié.

## 11. Export du jeu
Le runtime autonome ne dépend ni du Package Manager ni d'un compte marketplace. Résoudre la fermeture des assets nécessaires, y compris spawns dynamiques déclarés, et embarquer les licences requises. Exclure scènes exemples non utilisées, outils Studio et documentation non requise selon les règles de distribution. Tester sur environnement propre sans accès au dépôt ni au cache local. Les assets manquants ou incompatibles bloquent le build avec diagnostic. Les packages ne doivent pas imposer de connexion réseau au jeu exporté.

## 12. Exemple : Zombie Survival Kit
Structure cible : Characters (Zombie, Walker, Runner, Tank, Player), Weapons (Pistol, Shotgun), Interactables (Door, Barricade), Pickups (Health, Ammo), Systems (WaveManager.logic, ScoreManager.logic, GameManager.logic), UI (HUD, GameOver), Scenes (Demo, EmptyTemplate), documentation et licences. FPS Core peut devenir une dépendance distincte si réellement utile ; éviter la fragmentation prématurée. Tous les éléments de gameplay sont créés avec les primitives génériques, Hydro Logic et prefabs ; aucune logique zombie dans le cœur. Les modèles et sons doivent être distribuables selon leurs licences, y compris les assets générés via des services tiers.

## 13. Parcours d'acceptation commercial
Auteur : créer un prefab zombie depuis Studio, exposer health/speed/damage, créer des variantes, assembler le kit, exporter l'archive. Client : ouvrir un projet vide, importer le kit, résoudre les dépendances locales, dessiner une map, placer des zombies, modifier les paramètres, lancer Play, sauvegarder, rouvrir et exporter un jeu autonome. Aucun changement du code moteur ni accès au projet source de l'auteur. Refaire avec un kit non FPS pour valider la généralité. Si une primitive manque, l'ajouter génériquement et la tester avec HECT avant de poursuivre.

## 14. HECT et HCB
Tests automatisés : export/import round-trip ; fermeture des dépendances ; IDs stables ; remapping des copies ; installation idempotente ; conflit de version/hash ; dépendance manquante ; incompatibilité moteur ; rollback après échec ; archive corrompue ; traversée de chemin ; archive surdimensionnée ; absence d'exécution à l'import ; préservation des assets utilisateur ; export autonome ; mise à jour avec overrides ; désinstallation bloquée par dépendants ; cycles et conflits transitifs (P1). Vérifier également que les secrets et caches ne sont pas inclus. HCB : mesurer temps, clics, erreurs et assistance pour créer/importer/personnaliser un kit. Rapporter résultats réels, environnement et limites ; ne pas simuler PASS.

## 15. Roadmap
P0 : audit et contrat commun prefab/logic/assets ; manifest, registre, lockfile, validation et export/import transactionnels ; UI locale ; test projet vierge. P1 : résolution de versions, updates, uninstall, variantes, imbrication et diagnostics avancés ; premier kit complet. P2 : marketplace, catalogue distant, signatures, comptes, licences commerciales et paiements, après validation du produit. Ne pas construire le marketplace avant que les kits locaux soient fiables. Ne pas imposer de DRM au MVP.

## 16. Definition of Done et livrables
Fournir documentation utilisateur et développeur, schéma versionné, exemples minimaux, migrations, tests HECT et résultats réels. Documenter décisions d'architecture et limitations. Un package exporté depuis un projet doit pouvoir être installé dans un autre projet vierge et utilisé sans modification du moteur. L'installation et la mise à jour doivent préserver les données utilisateur. Les fonctionnalités absentes restent explicitement NOT_IMPLEMENTED. Commencer par un audit et une tranche verticale locale, puis étendre progressivement.
