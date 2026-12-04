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
- From the project folder, only what the game uses: `project.json`, the main scene, the models and prefabs it uses (and those its prefabs use), their `.meta.json` identity files, and the `LICENSES/` folder. Other scenes, unused models and your own notes stay out.

The game opens in a window, on the main scene.

## When the Export Is Refused

If the scene or one of its prefabs uses a model or a prefab that is not in the project, nothing is written. Studio names the object and the missing file, for example: *Mesh Renderer of “Gem”: its Model models/gem.glb is missing.* Put the file back, or choose another one in the inspector, then export again.

## The "Powered by Hydro" Screen

The exported game opens on a black screen with "POWERED BY" above the Hydro Engine logo, fully shown for two seconds between a fade in and a fade out. The game loads behind it and starts as it fades: nothing happens before the player sees the game. It cannot be skipped.

It is a choice: the export window has a box **Open the game on a “Powered by Hydro” screen**, checked by default. Hydro is free and open source; keeping the screen helps others find it. The choice is kept in `project.json` (`madeWithHydro`) for the next exports. It never shows during Play in Studio.

## Share It

The game is **signed for this Mac only**. It runs here without a warning. To give it to someone else, you need an Apple Developer ID signature, which Studio does not do yet: on another Mac, macOS will block the first launch.

Exporting again to the same location replaces the old exported game. Studio refuses to overwrite anything other than an exported game.
