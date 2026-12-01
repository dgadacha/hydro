# Moving Around and Editing in the Viewport

[Home](../../index.md) › Building a Scene

## Look at the Scene

| Gesture | Effect |
| --- | --- |
| Drag with the left button, on empty space | Orbit around the point you are looking at |
| Drag with the right or middle button | Pan |
| Scroll wheel, or two fingers on the trackpad | Move forward or back |
| Pinch on the trackpad | Move forward or back |
| F, or double-click in the list | Center the view on the selection |

## Select

Click an object to select it. Click on empty space to clear the selection. To select several objects, use the object list (⌘-click).

## Tools

| Key | Tool | Effect |
| --- | --- | --- |
| Q | Select | Select only |
| W | Move | Arrows to move along an axis |
| E | Rotate | Rings to rotate around an axis |
| R | Scale | Handles to stretch along an axis |

You can also find them in the toolbar. Dragging a handle changes the object; a single ⌘Z undoes the whole gesture. Esc cancels a gesture in progress.

Axes are red for X, green for Y (up) and blue for Z. The globe button in the toolbar makes the tools follow the **world** axes or the object's **local** axes (which rotate with it).

## Exact Values

For a precise position or size, type it in the **Transform** block of the inspector: Position in meters, Rotation in degrees, Scale in multiples of the original size.

## The Grid

**View › Show Grid** / **Hide Grid**. The grid is a guide on the ground, one meter per square. Objects do not snap to it.

## Units

Hydro uses **meters** and **seconds**. The Y axis points up. A character in the First Person template is 1.8 m tall.
