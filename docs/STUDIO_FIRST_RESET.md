# Studio-first reset: inventory and decisions

Source specifications, kept as written (French): [`specs/HYDRO_STUDIO_FIRST_RESET.md`](specs/HYDRO_STUDIO_FIRST_RESET.md), [`specs/HYDRO_LOGIC.md`](specs/HYDRO_LOGIC.md), [`specs/HECT.md`](specs/HECT.md).

Decided by the project owner on 2026-12-03. The LAST STAND demo (a zombie wave survival game built in a separate project folder) is abandoned and kept only as a historical reference: it is no longer a compatibility constraint nor a regression test. The new FPS demo will be built from an empty project, with Hydro Logic and generic primitives, once Hydro Logic is validated.

## Restore point

- Tag `pre-studio-first-reset` on commit `492e99d` ("Add Purchasable and navigation around walls"), the last state with the demo-specific gameplay. `git checkout pre-studio-first-reset` brings it back.
- Uncommitted work at that time (an Interactable "Hold" mode for the abandoned barricade) was saved as a patch outside the repository and dropped: Hydro Logic will offer held input as an event.

## Rule applied

An element stays in the engine when it answers a transversal need with a clear meaning (a primitive). It leaves the engine when it encodes the rules of the old demo (doors, weapons, health and damage, waves, pickups, economy). Removed gameplay is not moved into a kit: future kits are rebuilt on the new public APIs.

Generic elements that Hydro Logic will supersede (links, score, timer, game flow, kill zone, checkpoint, spawner) stay until Hydro Logic offers their replacement, so that the engine is never left without a way to build a game; they are then removed with a migration where data must survive (links become rules).

## Inventory

| Element | Location | Depends on / used by | Generic? | Action |
| --- | --- | --- | --- | --- |
| Transform, Mesh Renderer, Camera, Directional Light, Collider, Rigid Body | core `components`, runtime `scene` | everything | Foundation | Keep |
| Scene format, commands, undo/redo, prefabs, catalog, `.glb`/`.gltf` import, export, splash | core, editor-api, Studio | Studio, player | Foundation | Keep |
| Character Motor, Player Input, First Person Controller (Modern preset), cameras, Aim Controller | runtime `motor`, `input`, `first_person`, `cameras`, `aim` | templates | Primitives (character control) | Keep |
| Navigation grid, Follow Target | runtime `nav`, `follow` | Health (dead targets) | Primitive (AI movement) | Keep; a target is "gone" when inactive, no longer when its Health is zero |
| Animator | runtime `animator` | Health (death clip), Contact Damage (On Hit) | Primitive (animation) | Keep; Death becomes an action, no automatic Health link |
| Interactable (Press, Trigger, Enable/Disable, prompt) | runtime `gameplay`, `interface` | links | Primitive (interaction source) | Keep |
| UI Text, Crosshair | runtime `interface` | live values | Primitives (HUD) | Keep |
| Console, FPS counter, live values | runtime `console`, Studio | Play | Tooling | Keep |
| Links (Bindings) | core `bindings`, runtime `bindings`, Studio inspector | every behavior event and action | Generic, superseded | Keep until Hydro Logic; then migrate links to rules and remove |
| Score, Timer, Game Flow | runtime `gameplay`, `flow` | links, UI Text | Generic, superseded by Logic variables, timers and scene actions | Keep until Hydro Logic covers them, then remove |
| Kill Zone | runtime `world` | templates (respawn under the floor), Health (Kill mode) | Generic (Respawn mode); Kill mode is a health rule | Keep Respawn mode; remove Kill mode now; replace by a Logic rule later |
| Checkpoint | runtime `world` | Kill Zone | Generic, superseded by the checkpoint reference scenario of Hydro Logic | Keep until Hydro Logic covers it |
| Spawner | runtime `spawner` | Wave Director, prefabs | Generic mechanism (create a prefab at runtime) | Keep until the Logic Spawn action exists; the mechanism stays for it |
| Weapon | runtime `combat` | Health, links | Demo-specific (FPS rule: weapons) | Remove |
| Contact Damage | runtime `combat` | Health | Demo-specific (damage rule) | Remove |
| Health | runtime `health` | Weapon, Contact Damage, Death Action, Kill Zone, Follow Target, Animator, Wave Director, links | Demo-specific (FPS rule: health) | Remove; health becomes a Logic variable |
| Death Action | runtime `death` | Health | Demo-specific (death rule) | Remove |
| Wave Director | runtime `waves` | Spawner, Health | Demo-specific (waves) | Remove |
| Purchasable | runtime `gameplay` | Score | Demo-specific (economy) | Remove |
| Collectible | runtime `gameplay` | Score, links | Demo-specific (pickups) | Remove; a pickup becomes a trigger rule |
| Mover | runtime `mover` | links | Demo-specific (the door) | Remove; Logic tweens replace it |

Tests, manual pages, Studio icons and self-test checks of the removed elements go with them. The scripting crate (QuickJS, not connected to objects yet) stays.

## What the reset changes for users

- A scene that uses a removed component still opens: the removed component is now unknown to the engine, so it is kept untouched, shown read-only and does nothing in Play.
- A scene whose Kill Zone uses the removed `kill` mode opens, but it no longer validates: Kill Zone is still a known component and `kill` is no longer a valid value, so the scene cannot be saved. Set the mode to `respawn` in the scene file, or remove the Kill Zone.
- The manual's small FPS tutorial relied on Weapon and Health: it is withdrawn until it can be rewritten with Hydro Logic.
- Templates only use kept primitives (Kill Zone in Respawn mode under the floor): they are unchanged.
