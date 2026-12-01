# Your First Project

[Home](../../index.md) › Getting Started

## Choose a Template

In the Welcome window, or with **File › New Project…** (⇧⌘N), choose a **template** and click **Next**. Give the project a name, choose where to save it (**Choose…**) and click **Create**.

| Template | Contents |
| --- | --- |
| **Empty 3D** | A camera and a light. To start from scratch. |
| **First Person** | A first-person player in a test arena: walls, ramp, steps, door, tunnel. Ready to play. The arena is one group, **Test Arena**: select it and press ⌘⌫ to start your own level, keeping the floor, the player and the camera. |

The other templates (Third Person, Top Down, Platformer, Isometric) are shown as "Coming Soon" and cannot be chosen yet.

Studio creates a folder for the project and opens it. With First Person, the player is already selected.

## What Is in a Project

A project is an ordinary folder:

```text
My Game/
  project.json        the project name and its main scene
  scenes/
    Main.scene.json   the scene: its objects and their components
  assets/
    models/           the imported 3D models
  LICENSES/           the licenses of the content provided by the template
```

Everything is readable text. You can put the folder under Git.

## Play Right Away

With the First Person template, press **⌘R**, then click in the viewport to give the mouse to the game:

| Action | Keys |
| --- | --- |
| Move | W A S D, or Z Q S D on a French (AZERTY) keyboard |
| Look | the mouse |
| Jump | Space |
| Sprint | Shift |
| Crouch | C |
| Release the mouse | Esc |
| Stop the game | ⌘. |

Keys follow their position on the keyboard, not the letter printed on them. This is why Z Q S D works on a French (AZERTY) keyboard.

## Save

Studio saves by itself: every change, undo and redo included, is written to the scene file about a second after you make it. The window title shows "Edited" until then. Closing the project or quitting Studio writes what is left right away.

To save by hand instead, turn off **Save changes automatically** in **Hydro Studio › Settings…**. Then use **File › Save** (⌘S); when you close a modified project, Studio asks whether to save it.

Next: [The Studio Window](studio-window.md).
