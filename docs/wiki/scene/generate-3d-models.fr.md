# Générer des modèles 3D avec Meshy

[Accueil](../../index.md) › Construire une scène

Hydro Studio peut demander à [Meshy](https://www.meshy.ai) de fabriquer un modèle 3D à partir d'une courte description. Vous utilisez votre propre compte Meshy et vos propres crédits : pas de compte Hydro, pas d'abonnement. Le modèle obtenu est un `.glb` ordinaire dans votre projet, utilisable hors ligne comme n'importe quel [modèle importé](3d-models.md).

!!! note "Première version"
    Cette première version fabrique des modèles à partir d'un texte seulement, avec le modèle le moins cher de Meshy (meshy-6-lite). Image to 3D, un aperçu interactif et plus de réglages viendront ensuite.

## Ajouter votre clé Meshy

1. Obtenez une clé d'API chez Meshy. L'API de Meshy demande un **plan payant** : un compte gratuit ne peut pas créer de clé. Voir [comment obtenir une clé](https://docs.meshy.ai/en/api/quick-start).
2. Ouvrez **Hydro Studio › Settings…** (⌘,), section **Integrations › Meshy**.
3. Collez la clé et cliquez sur **Save**. Studio la teste aussitôt en lisant votre solde de crédits, ce qui ne coûte rien : l'état affiche **Connected** avec le nombre de crédits.

La clé est gardée uniquement dans le trousseau de macOS. Elle n'est jamais écrite dans un projet, un journal ou un jeu exporté. **Replace…** la change, **Remove** la supprime du trousseau.

!!! tip
    Après une nouvelle version de Hydro Studio, macOS peut demander une fois si Studio a le droit d'utiliser la clé : répondez **Toujours autoriser**.

## Générer un modèle

1. **File › Generate 3D Asset…**, ou **Generate…** dans le tiroir **Assets**.
2. Décrivez le modèle en anglais, en 800 caractères au plus : « a rusty metal barrel », « a wooden crate ».
3. Laissez **Textures** activé pour un modèle en couleurs. Sans, le modèle est une forme grise.
4. Cliquez sur **Generate…**. Studio affiche le coût et vous demande de confirmer : rien n'est payé avant.

| Étape | Crédits (tarifs Meshy du 2026-12-01) |
| --- | --- |
| La forme | 5 |
| Ses textures | 10 de plus |

Meshy ne donne aucune estimation avant une requête : ces prix viennent de sa documentation et peuvent changer. Les crédits vraiment dépensés s'affichent une fois le modèle prêt.

Vous pouvez fermer la fenêtre et continuer à travailler : la génération continue, et son état revient quand vous rouvrez la fenêtre. Les états sont **Queued**, **Generating the shape**, **Texturing**, **Downloading**, puis le résultat, ou **Failed**. Une tâche échouée est remboursée par Meshy.

**Stop Following** arrête seulement l'attente de Studio. Une tâche déjà lancée chez Meshy va jusqu'au bout et ses crédits sont dépensés : Meshy ne rembourse qu'une tâche pas encore commencée.

## Importer le résultat

Quand le modèle est prêt, Studio lit le fichier et affiche son nombre de triangles, sa taille en mètres et ses textures. Donnez-lui un nom et cliquez sur **Import to Assets** : le modèle est copié dans `assets/models/`, puis vous le placez avec **Add to Scene** comme d'habitude.

Si Studio signale un problème (par exemple des textures dans un format que Hydro ne sait pas encore afficher), **Import to Assets** reste grisé : le modèle serait invisible dans le jeu. **Show in Finder** vous donne quand même le fichier.

## Droits

Avec un plan Meshy payant, les modèles que vous générez vous appartiennent. Lisez les [conditions d'utilisation de Meshy](https://www.meshy.ai/terms-of-use) pour le détail. Meshy ne garde les fichiers générés que quelques jours sur ses serveurs : Studio les télécharge dès qu'ils sont prêts.
