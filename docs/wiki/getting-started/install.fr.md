# Installer et lancer Hydro Studio

[Accueil](../../index.md) › Prise en main

## Ce qu'il faut

- Un Mac avec une puce Apple (M1 ou plus récent).
- macOS 14 Sonoma ou plus récent.

Hydro Studio est une application macOS. Les jeux exportés tournent eux aussi sur Mac. Windows viendra plus tard.

## Construire Studio depuis les sources

Pour l'instant, Studio se construit depuis le dépôt. Il faut Xcode et [rustup](https://rustup.rs) ; la bonne version de Rust s'installe toute seule.

```bash
scripts/build-studio.sh release
```

L'application est créée dans `dist/Hydro Studio.app`. Lancez-la par un double-clic, ou :

```bash
open "dist/Hydro Studio.app"
```

## Au premier lancement

Studio ouvre la fenêtre **Welcome to Hydro Studio**. Elle propose :

- **New Project…** pour créer un projet depuis un modèle de départ ;
- **Open Project…** pour ouvrir un dossier de projet existant ;
- la liste des projets ouverts récemment.

Suite : [Créer son premier projet](first-project.md).
