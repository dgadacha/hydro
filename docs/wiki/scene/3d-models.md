# Importing 3D Models

[Home](../../index.md) › Building a Scene

Hydro displays models in **binary glTF (`.glb`)** format. A `.gltf` split into several files is rejected: export it as `.glb` from your 3D software (Blender: **File › Export › glTF 2.0**, format *glTF Binary*).

## Import

- **File › Import Model…** (⇧⌘I), or **Import Model…** in the **Assets** drawer;
- or drag a `.glb` or `.gltf` file from the Finder into the Assets drawer.

The file is copied into the project's `assets/models/` folder. If a file with the same name already exists, the copy is renamed ("gem 2.glb"): nothing is ever overwritten.

A `.gltf` is turned into a `.glb` on the way, with the same content: the project keeps one file per model. It must hold everything inside it, as the "glTF Embedded" export of Blender or the packs of Quaternius do. A `.gltf` that needs other files next to it (a `.bin`, separate images) is refused: export it as `.glb`.

## Place a Model in the Scene

Select the model in the **Assets** drawer, then click **Add to Scene**. Studio creates an object with a **Mesh Renderer** that shows this model.

You can also change the shape of an existing object: in its Mesh Renderer, the **Mesh** menu lists the simple shapes and the project's models.

## Animated Models

A model with a skeleton and animations (walk, attack, death…) plays them through an [Animator](../../behaviors/animator.md) on the same object: each clip is chosen from the list of the model's animations. Free animated characters in glTF, under the CC0 license, can be found at Quaternius, for example.

## Good to Know

- A model keeps its own materials: the Mesh Renderer's **Color** is grayed out.
- Hydro shows PNG textures only, for now. A model whose textures are JPEG or WebP, or that uses Draco or meshopt compression, stays invisible in the game. [Generate 3D Asset](generate-3d-models.md) checks this before importing.
- A model is not solid by itself. Add a **Collider** (a box, a sphere or a capsule) of the size you need.
- If a model file is deleted from the folder, the Mesh Renderer reports it.
- Remember licenses: if the model comes from somewhere else, keep its license in the project's `LICENSES/` folder.
