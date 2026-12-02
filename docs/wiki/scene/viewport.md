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
| B | Wall | Drag on the ground to draw a wall (see below) |

You can also find them in the toolbar. Dragging a handle changes the object; a single ⌘Z undoes the whole gesture. Esc cancels a gesture in progress.

Axes are red for X, green for Y (up) and blue for Z. The globe button in the toolbar makes the tools follow the **world** axes or the object's **local** axes (which rotate with it).

## Top View

**View › Top View**, the map button in the toolbar, or **T** in the viewport. The camera looks straight down without perspective, like a plan: north (-Z) is up on the screen. Every drag pans the map; the scroll wheel or a pinch zooms. The tools work as in 3D: you can select, move and size the walls of a level as on graph paper. **T** again, or **3D View**, goes back to the 3D view.

## Drawing Walls

The **Wall** tool (**B**, or the pencil in the toolbar) draws the walls of a level, best in the top view (**T**). Move the pointer over the ground: a circle with a cross marks where a wall would start, already snapped, and a label next to the pointer gives its coordinates (**X -6   Z 12**).

**Click, click.** Click where the wall starts, move to where it ends (an outline shows the wall, and the label adds its length, **12 m**), then click again: the wall is made, and the next one starts right there. Click at each corner of a room to draw it in one go. **Escape** ends the chain.

**Or drag.** Press where the wall starts, drag, and release where it ends: one wall, and nothing else.

A drawn wall is a cube with a Collider, 4 m high and 0.5 m thick, standing on the ground. It goes half a thickness past each end, so that walls drawn corner to corner close the corner. With snapping on, its ends stop on quarter meters. It takes the color of the last wall drawn, and is selected so you can change its color right away. Each wall is one undo step (**⌘Z**).

To leave an opening, press **Escape** where the opening starts and begin a new chain where it ends. Then select the walls of a room and **⌘G** to group them.

## Drop to Ground

**Object › Drop to Ground**, or **End** while the viewport has the keyboard: the selected objects go down, or up when they are sunk, until their lowest point touches the first surface below them. The lowest point is that of their Collider (the bottom of a character's capsule), or else of what they draw, children included. With nothing below, they rest at the height of the grid. It is one step: **⌘Z** puts them back.

Only the height changes. A character or a body with gravity also falls by itself in Play; Drop to Ground is for the scene as you build it.

## Snapping

**View › Snap to Grid**, or the grid button in the toolbar. It is on by default. While you drag a handle:

- a move stops on quarter meters along the axes of the world (0.25, 0.5, 0.75…), or moves by quarter meters along a local axis;
- a size stops on quarter units of **Scale**, which are meters for the built-in shapes;
- a turn stops every 15 degrees.

Walls half a meter thick line up exactly. Values typed in the inspector are never rounded.

## Exact Values

For a precise position or size, type it in the **Transform** block of the inspector: Position in meters, Rotation in degrees, Scale in multiples of the original size.

## The Grid

**View › Show Grid** / **Hide Grid**. The grid is a guide on the ground, one meter per square, lined up with the meters of the world. It follows the camera: it stays under the point you look at, fades out toward its edges, and reaches farther when you zoom out, so it covers the area you work on whatever the size of the level. Objects do not snap to it.

## The Game Interface

UI Texts and crosshairs are drawn over the scene, as they look when the game starts: see [Showing Information on Screen](../gameplay/game-interface.md). **View › Show Game Interface** hides them, and shows them again.

## Units

Hydro uses **meters** and **seconds**. The Y axis points up. A character in the First Person template is 1.8 m tall.
