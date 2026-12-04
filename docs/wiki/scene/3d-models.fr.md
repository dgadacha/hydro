# Importer des modèles 3D

[Accueil](../../index.md) › Construire une scène

Hydro affiche des modèles au format **glTF binaire (`.glb`)**. Un `.gltf` en plusieurs fichiers est refusé : exportez-le en `.glb` depuis votre logiciel 3D (Blender : **File › Export › glTF 2.0**, format *glTF Binary*).

## Importer

- **File › Import Model…** (⇧⌘I), ou **Import Model…** dans le tiroir **Assets** ;
- ou glissez un fichier `.glb` ou `.gltf` depuis le Finder dans le tiroir Assets.

Le fichier est copié dans le dossier `assets/models/` du projet. S'il existe déjà un fichier du même nom, la copie est renommée (« gem 2.glb ») : rien n'est jamais écrasé.

Un `.gltf` est transformé en `.glb` au passage, avec le même contenu : le projet garde un seul fichier par modèle. Il doit tout contenir, comme l'export « glTF Embedded » de Blender ou les packs de Quaternius. Un `.gltf` qui a besoin d'autres fichiers à côté (un `.bin`, des images séparées) est refusé : exportez-le en `.glb`.

## Placer un modèle dans la scène

Sélectionnez le modèle dans le tiroir **Assets** puis **Add to Scene**. Studio crée un objet avec un **Mesh Renderer** qui montre ce modèle.

On peut aussi changer la forme d'un objet existant : dans son Mesh Renderer, le menu **Mesh** liste les formes simples et les modèles du projet.

## Renommer ou déplacer un modèle

Clic droit sur le modèle dans le tiroir **Assets**, puis **Rename…**. Tapez son nouveau chemin dans `assets` : `props/boulder` déplace `models/rock.glb` vers `assets/props/boulder.glb` (l'extension reste). Chaque objet et chaque prefab qui utilise le modèle le suit, dans la scène ouverte comme dans les fichiers enregistrés : rien ne casse si vous fermez sans enregistrer.

Renommez les modèles dans Studio plutôt que dans le Finder. Chaque modèle a une identité, gardée dans un petit fichier à côté de lui (`rock.glb.meta.json`) que Studio écrit la première fois qu'une scène enregistrée utilise le modèle. Studio déplace les deux fichiers ensemble. Si vous déplacez un modèle dans le Finder, déplacez son fichier `.meta.json` avec lui.

Quand les identités ne sont pas bonnes, le haut du tiroir **Assets** le dit, et Studio ne répare rien tout seul :

- **un fichier `.meta.json` sans son modèle** : le modèle a été déplacé ou renommé dans le Finder sans lui ;
- **deux modèles qui partagent une identité** : un modèle a été copié dans le Finder avec son fichier `.meta.json`. Supprimez le fichier `.meta.json` de la copie : elle reçoit sa propre identité la prochaine fois qu'une scène enregistrée l'utilise.

## Les modèles animés

Un modèle avec un squelette et des animations (marche, attaque, mort…) les joue grâce à un [Animator](../../behaviors/animator.md) sur le même objet : chaque clip se choisit dans la liste des animations du modèle. On trouve des personnages animés gratuits en glTF, sous licence CC0, chez Quaternius par exemple.

## Ce qu'il faut savoir

- Un modèle garde ses propres matières : la **Color** du Mesh Renderer est grisée.
- Hydro n'affiche pour l'instant que les textures PNG. Un modèle dont les textures sont en JPEG ou en WebP, ou qui utilise la compression Draco ou meshopt, reste invisible dans le jeu. [Generate 3D Asset](generate-3d-models.md) le vérifie avant l'import.
- Un modèle n'est pas solide par lui-même. Ajoutez un **Collider** (une boîte, une sphère ou une capsule) de la taille voulue.
- Un fichier de modèle supprimé du dossier est signalé dans le Mesh Renderer, et [l'export](../play-and-export/export.fr.md) est refusé.
- Un modèle dont l'identité est perdue n'est jamais remplacé par un autre fichier du même nom : l'objet signale le modèle comme manquant.
- Pensez aux licences : si le modèle vient d'ailleurs, gardez sa licence dans le dossier `LICENSES/` du projet.
