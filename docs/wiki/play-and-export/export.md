# Exporting Your Game

[Home](../../index.md) › Play and Export

**File › Export Game…** (⇧⌘E) creates a standalone macOS application: it runs without Hydro Studio.

## Export

1. **File › Export Game…**
2. If the scene has unsaved changes, Studio offers **Save and Export**: the game is made from the saved files.
3. Choose the name and location of the application.
4. Studio tells you when the export is done; **Show in Finder** shows the application.

The export takes less than a second. The application is about 60 MB.

## What the Game Contains

- The Hydro engine, without the editor.
- The project folder: `project.json`, the scenes, the models, the licenses.

The game opens in a window, on the main scene.

## Share It

The game is **signed for this Mac only**. It runs here without a warning. To give it to someone else, you need an Apple Developer ID signature, which Studio does not do yet: on another Mac, macOS will block the first launch.

Exporting again to the same location replaces the old exported game. Studio refuses to overwrite anything other than an exported game.
