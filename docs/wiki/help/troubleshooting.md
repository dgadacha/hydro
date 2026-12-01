# Troubleshooting

[Home](../../index.md) › Help

### Play does not start

Studio shows the reason. Most often: the scene has no **active camera**, or a behavior has an empty required reference (the camera of a First Person Controller). See [Playing in Studio](../play-and-export/play.md).

### A text on screen shows squares or missing letters

The default font only has unaccented ASCII letters. Write "CAFE" instead of "CAFÉ".

### A UI Text shows "-"

The value it follows does not exist: the **Source** does not have the behavior chosen in **Value**, or it was deleted. A warning triangle next to Value points this out.

### A link shows a warning triangle

Hover over it: it tells you why the link will not run (target deleted, behavior removed or turned off, loop). Fix the target or remove the link with **−**.

### The game no longer responds after a victory

This is **End Game**: the game is frozen on purpose. Add a link to **Restart** to start it again, or stop with ⌘.

### The mouse has disappeared

The game has captured it. **Esc** releases it.

### An object falls through the floor, or you walk through a wall

It is missing a **Collider**. A visible object (Mesh Renderer) is not solid without a Collider.

### A crate does not fall

It needs a **Rigid Body** set to **Dynamic**, in addition to its Collider.

### A 3D model is rejected

Only the `.glb` format is accepted. Export it as *glTF Binary* from your 3D software.

### The exported game does not open on another Mac

It is signed for your Mac only. See [Exporting Your Game](../play-and-export/export.md).
