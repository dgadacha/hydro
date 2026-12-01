# Generating 3D Models with Meshy

[Home](../../index.md) › Building a Scene

Hydro Studio can ask [Meshy](https://www.meshy.ai) to make a 3D model from a short description. You use your own Meshy account and credits: there is no Hydro account and no subscription. The model you get is an ordinary `.glb` in your project, usable offline like any [imported model](3d-models.md).

!!! note "First version"
    This first version makes models from text only, with Meshy's cheapest model (meshy-6-lite). Image to 3D, an interactive preview and more settings come next.

## Add Your Meshy Key

1. Get an API key from Meshy. The Meshy API needs a **paid plan**: a Free account cannot create keys. See [how to get a key](https://docs.meshy.ai/en/api/quick-start).
2. Open **Hydro Studio › Settings…** (⌘,), section **Integrations › Meshy**.
3. Paste the key and click **Save**. Studio tests it right away by reading your credit balance, which costs nothing: the status shows **Connected** with the number of credits.

The key is kept in the macOS Keychain only. It is never written in a project, a log or an exported game. **Replace…** changes it, **Remove** deletes it from the Keychain.

!!! tip
    After a new build of Hydro Studio, macOS may ask once whether Studio can use the key: answer **Always Allow**.

## Generate a Model

1. **File › Generate 3D Asset…**, or **Generate…** in the **Assets** drawer.
2. Describe the model in English, in 800 characters at most: "a rusty metal barrel", "a wooden crate".
3. Keep **Textures** on for a colored model. Without it, the model is a plain gray shape.
4. Click **Generate…**. Studio shows what it will cost and asks you to confirm: nothing is paid before that.

| Step | Credits (Meshy prices of 2026-12-01) |
| --- | --- |
| The shape | 5 |
| Its textures | 10 more |

Meshy gives no estimate before a request: these prices come from its documentation and may change. The credits really spent show once the model is done.

You can close the window and keep working: the generation goes on, and its state comes back when you open the window again. The states are **Queued**, **Generating the shape**, **Texturing**, **Downloading**, then the result, or **Failed**. A failed task is refunded by Meshy.

**Stop Following** only stops Studio from waiting. A task already running at Meshy still finishes and its credits are spent: Meshy only refunds a task that has not started.

## Import the Result

When the model is ready, Studio reads the file and shows its number of triangles, its size in meters and its textures. Give it a name and click **Import to Assets**: the model is copied into `assets/models/`, then you place it with **Add to Scene** as usual.

If Studio lists a problem (for example textures in a format Hydro cannot show yet), **Import to Assets** stays grayed out: the model would be invisible in the game. **Show in Finder** still gives you the file.

## Rights

With a paid Meshy plan, the models you generate belong to you. Read [Meshy's terms of use](https://www.meshy.ai/terms-of-use) for the details. Meshy keeps generated files on its servers for a few days only: Studio downloads them as soon as they are ready.
