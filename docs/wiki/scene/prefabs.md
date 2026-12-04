# Prefabs: Reusing an Object

[Home](../../index.md) › Building a Scene

A **prefab** is an object saved with everything below it, to be placed again later: a zombie with its body, a crate, a lamp. It is a file of the project, `assets/prefabs/<name>.prefab.json`, listed in the **Assets** panel.

## Create a Prefab

1. Build the object in the scene, with its children and components.
2. Select it, then **Object › Create Prefab** (also in the menu of a right click on the object in the list).

The prefab takes the name of the object: a "Walker" becomes `assets/prefabs/Walker.prefab.json`. If a prefab of that name exists, Studio asks before replacing it.

The prefab keeps the rotation and the size of the object, not its place: a copy goes where you put it.

## Place a Copy

In the **Assets** panel, select the prefab, then **Add to Scene** (or double-click it). The copy appears where the camera looks, selected. **⌘Z** takes it away.

A copy is an ordinary object: changing it does not change the prefab or the other copies.

## Change a Prefab

1. Change a copy in the scene (or the original object).
2. Select it, then **Object › Update Prefab**.

The prefab with the name of the object is replaced. What is created from it from then on follows; the copies already in the scene stay as they are. **Update Prefab** is available when a prefab has the name of the selected object.

## What a Prefab Can Point At

A prefab only points at its own objects. A link can ask an action of a child, such as the Animator of its body: in each copy, these references point at the objects of that copy.

A reference to an object outside the prefab (a Follow Target aimed at the player, a link toward the Game Flow of the scene) is left empty in the prefab. Studio lists them when it saves. The object in the scene is not changed.

To reach the player, leave the reference empty where the behavior allows it: Follow Target without a target follows the nearest player.

## Rename a Prefab

Right-click the prefab in the **Assets** drawer, then **Rename…**, as for [a model](3d-models.md#rename-or-move-a-model). Spawners that use it, in the scene and in other prefabs, follow it.

## Limitations

- A copy is not linked to its prefab: changing the prefab does not change the copies already placed.
- A prefab cannot contain another prefab as a link; it can contain its copy, as ordinary objects.
