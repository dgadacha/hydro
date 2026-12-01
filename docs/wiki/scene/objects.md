# Objects and the Object List

[Home](../../index.md) › Building a Scene

A scene is made of **objects**: a wall, a crate, the player, a light, a text on screen. Each object has a name, a position in the world (its **Transform**) and **components** that say what it is and what it does.

## Create an Object

**Object › New**, or the **+** button at the top of the object list:

| Object | Contents |
| --- | --- |
| Empty | An empty object: only a position. Use it as a folder, or to hold a behavior (text on screen, Game Flow). |
| Cube, Sphere, Plane, Capsule, Cylinder | A simple visible shape. Add a Collider to make it solid. |
| Camera | A camera. The game needs an active camera to start. |
| Directional Light | A light like the sun, which lights the whole scene from one direction. |

**Object › New Child** creates an empty object under the selected object.

## Select

- Click an object in the list or in the viewport to select it.
- In the list, ⌘-click adds an object to the selection or removes it, and ⇧-click selects a range of objects.
- With several objects selected, the inspector shows the components they have in common. A value that differs from one object to another is shown as "—".
- Double-click an object in the list to center the view on it (like the F key in the viewport).

## Rename, Duplicate, Delete

| Action | How |
| --- | --- |
| Rename | **Object › Rename**, then type the name in the list and press Return (Esc cancels). Or use the name field at the top of the inspector. |
| Duplicate | ⌘D. The copy keeps all its components. Its links to its own children follow the copy. |
| Delete | ⌘⌫. The children are deleted with the object. |
| Undo, redo | ⌘Z, ⇧⌘Z. Each action is a single step. |

## Organize: the Hierarchy

An object can be placed **under** another one: it becomes its child and follows it when you move the parent. For example, the player in the First Person template has a child called **Body**, its visible shape.

- **Drag and drop** an object onto another to place it underneath. Drop it in the empty part of the list to move it back to the root.
- **Object › Move to Root** moves it back to the root.
- **Object › Move Up** / **Move Down** changes its place in the list.
- Placing an object under another does not move it in the world: it stays in the same place on screen.

### Group (⌘G)

Select several objects, then press **⌘G** (or **Object › Group**, or right-click › **Group**). They move under a new empty object, placed where the first one in the list is. Its name is ready to type right away: for example "Walls" for the walls, "HUD" for the interface. A single ⌘Z undoes the group.

Collapse a group with its arrow to keep the list short.

## List Icons

An object's icon tells you what it is for:

| Icon | Object |
| --- | --- |
| camera | a camera |
| sun | a light |
| walking figure | a character (First Person Controller, Character Motor) |
| Aa | a text on screen (UI Text) |
| crosshair | a crosshair (Crosshair) |
| checkered flag | Game Flow |
| heart | an object with health (Health) |
| star, flag, octagon, flame, hand | Collectible, Checkpoint, Kill Zone, Contact Damage, Interactable |
| timer, # | Timer, Score |
| cube | a visible object |
| dotted square | an invisible volume (Collider only) |
| folder | an empty object that contains other objects |
| dotted circle | an empty object |

## Activate, Deactivate

Use the **Active** checkbox at the top of the inspector, or **Object › Deactivate** / **Activate**. An inactive object, and everything under it, does not exist in the game. It stays in the scene, grayed out in the list.

## Filter

The **Filter objects** field keeps only the objects whose name contains the text you type, with their parents so you can see where they are.
