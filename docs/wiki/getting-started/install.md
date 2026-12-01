# Install and Launch Hydro Studio

[Home](../../index.md) › Getting Started

## Requirements

- A Mac with Apple silicon (M1 or later).
- macOS 14 Sonoma or later.

Hydro Studio is a macOS application. Exported games also run on Mac. Windows will come later.

## Build Studio from Source

For now, you build Studio from the repository. You need Xcode and [rustup](https://rustup.rs); the right version of Rust installs itself.

```bash
scripts/build-studio.sh release
```

The application is created in `dist/Hydro Studio.app`. Launch it with a double-click, or:

```bash
open "dist/Hydro Studio.app"
```

## First Launch

Studio opens the **Welcome to Hydro Studio** window. It offers:

- **New Project…** to create a project from a starter template;
- **Open Project…** to open an existing project folder;
- the list of recently opened projects.

Next: [Your First Project](first-project.md).
