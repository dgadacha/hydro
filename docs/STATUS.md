# Verification status

This file lists only what has actually been run. What could not be run is stated as such.

Machine: MacBook Pro Apple M3 Pro, macOS 26.6.2, built-in Retina 120 Hz display, Metal backend. Tools: rustc 1.100.1, Xcode 26.2, Swift 6.2.3. Date: 2026-11-30.

## Commands

From the repository root:

| Purpose | Command |
| --- | --- |
| Build D2O Studio (debug) | `scripts/build-studio.sh` |
| Build D2O Studio (release) | `scripts/build-studio.sh release` |
| Launch Studio | `open "dist/Hydro Studio.app"` |
| Open Studio on the example | `"dist/Hydro Studio.app/Contents/MacOS/HydroStudio" --project examples/basic-scene` |
| Studio self-test | `"dist/Hydro Studio.app/Contents/MacOS/HydroStudio" --project examples/basic-scene --self-test "$PWD/artifacts/studio-selftest.json"` |
| Swift tests | `scripts/build-studio.sh test` |
| Rust tests | `cargo test --workspace` |
| HECT conformance (Core 3D) | `cargo build -p hect -p player && target/debug/hect --profile core-3d` |
| HECT runner self-checks | `cargo test -p hect` |
| Studio memory by category | `scripts/measure-memory.sh [project]` |
| Runtime alone | `cargo run -p player` |
| Runtime smoke test | `cargo run -p player -- --smoke-frames 240 --screenshot artifacts/player.png` |

## Run on macOS ARM64

| Check | Result |
| --- | --- |
| `cargo fmt --all --check` | OK |
| Level editing tools for INFERNO (2026-12-02) | Editable hex color field; ground grid that follows the camera; top view (T, orthographic, every drag pans); snapping (0.25 m, 0.25 scale, 15 degrees, on by default); Wall tool (B): click-click chains or drag, 4 × 0.5 m walls with a collider, snapped, with a cursor marker and an X/Z and length label next to the pointer; Activate and Deactivate actions on any object's Transform (catalog version 11); action picker turned into a searchable window (This Object, Behaviors, All Objects with groups). ABI version 8. Tests: 235 Rust, 106 Swift. The user drew the whole INFERNO level with the Wall tool in the top view. Self-test not run on this state. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | OK, no warnings |
| `cargo test --workspace --locked` | 215 tests, 215 passed (2026-12-01, after the refocus) |
| Swift tests (`scripts/build-studio.sh test`) | 85 tests, 85 passed (2026-12-01, after the refocus) |
| CI of commit `1d674eb` (B5a) | macOS ARM64 and Windows x64: success |
| Studio self-test, release, `examples/basic-scene` | 134 checks out of 134 (2026-12-01, after the refocus: the 13 Third Person and Top Down checks are turned off). Reference run just before, same code minus the refocus: 145 out of 147, both failures with Studio not in the foreground at the start (window hidden, palette not opened). Runs made while the Mac is in use fail this way, which the test itself reports. |
| Studio self-test, release, `benchmarks/cubes-1000` | 60 out of 61: the palette did not open, since Studio was no longer the active application (see the limitations). The editing checks specific to the example are skipped there. |
| `git status` on `examples/`, `benchmarks/`, `templates/` after the runs | clean: the self-test only edits temporary copies |
| Shipped scenes in the exact form Save writes (test `shipped_scenes_are_stored_as_save_writes_them`) | OK after rewrite: opening then saving no longer reorders anything |
| Player smoke test on `examples/basic-scene` and on `templates/empty-3d/project` | 4 checks out of 4 each |
| Phase 1, room built by hand by the user from Empty 3D (2026-12-01) | Passed. New Project window: only Empty 3D and First Person selectable, the four others in Coming Soon. Floor and four walls as cubes (input in the inspector, ⌘D, Rename), camera and sun set up, `.glb` gem imported then added to the scene, Play and Stop, save, close and reopen identical, export then launch of `Salle.app` by double-click in the Finder: no macOS warning, same image, ⌘Q quits. The user reported no friction. |
| Navigation, phase 5 step 2 (2026-12-02) | Follow Target › Navigate Around Walls (on by default, catalog version 20): a grid of 25 cm cells built from the solid Rapier colliders at the height of the characters (blocked within 40 cm), built again when a solid thing moves or is switched on or off, at most 4 times a second; A* with 8 directions and no corner cut, path reduced to its turns, found again twice a second. One floor only. Characters, what they carry and dynamic bodies are not walls. Tests: 278 Rust (5 on the grid; in physics, a zombie goes round a wall that stops it without navigation, waits behind a closed door and comes through once it opens). |
| Purchasable, phase 5 step 1 (2026-12-02) | `hydro.purchasable` (catalog version 19): Price, Wallet (the object whose Score is spent), Once; Buy takes the price and announces On Purchased in one step, or takes nothing and announces On Refused; requests handled one after the other, so two purchases cannot spend the same points. Interactable: Enable and Disable actions (disabled: not usable, no prompt). Tests: 271 Rust (5 on purchases: once, refusal, two at once, again and again, disabled prompt), 113 Swift. Tried by the user on 2026-12-03 in LAST STAND: a door of 1000 points in the corridor between two rooms opens, its prompt goes, the spawners of the second room wake up and their zombies come through. |
| Dead characters stop (2026-12-02) | Found by the user with the animated zombie: during the Delay of its Death Action, a dead zombie kept walking (Follow Target) and biting (Contact Damage). Now a dead follower stops, and a Contact Damage whose carrier (itself or a parent with Health) is dead hurts no more. Tests: a zombie killed while walking stops (5 m of slide without the fix), a dead zombie next to the player bites no more. |
| Drop to Ground (2026-12-02) | Object › Drop to Ground, End in the viewport, right-click menu: the selected roots go down, or up when sunk, until their lowest point (collider shape, or else the drawn boxes of their subtree) touches the first drawn surface under their top; without one, height 0; one undo step (`d2o_editor_drop_to_ground`, ABI 13). Also: a half turn shows as 180, never -180 (Studio and engine). Tests: 266 Rust (surface under a point: floor, crate, sunk, tilted, nothing), 113 Swift (cube and ball dropped on the ground of the example scene, undone). Used by the user the same day to put the zombie on the ground. |
| Animator (2026-12-02) | `hydro.animator` (catalog version 18, new field kind `clip`): Idle, Walk, Run, Attack, Hit, Death chosen among the animations of the object's model (names read from the glTF by `engine-core` `model`, `d2o_model_animations_json`, ABI 12); Walk plays at the real speed over Walk Speed; priorities death, asked clip, moving, idle; fades of Blend seconds through Bevy's AnimationTransitions; On Finished; actions Attack and Hit. Contact Damage announces On Hit. Tests: 265 Rust (clip choice, glTF names, On Hit), 110 Swift. Import of self-contained `.gltf` files, packed into `.glb` by Studio (`GltfConverter`; a `.gltf` that needs other files is refused with their names); 112 Swift tests. Tried by the user the same day in LAST STAND with Zombie_Basic of the Quaternius Zombie Apocalypse Kit (CC0, 16 clips): walks, punches on On Hit, flinches on Health › On Damaged → Hit (a link, the user's choice), falls on death. |
| Powered by Hydro screen (2026-12-02) | Exported games open on "POWERED BY" above the Hydro Engine logo, on black (`engine-runtime` `splash`, logo embedded, Bevy feature `png`): fade in 0.4 s, 2 s fully shown, fade out 0.4 s, not skippable; game time held until the fade out. Only the exported game (RuntimePlugin, not during a self-check), never Play in Studio. Project option `madeWithHydro` (on when absent), set by a box of the export window. Tests: 260 Rust (the option read), Swift (the option written without touching the other keys). "POWERED BY" lettered like "ENGINE" (`tools/gen_brand.py`, `hydro-powered-by.png`). Seen by the user the same day on the exported LAST STAND, changed at their request (text, 2 s, black), then approved. |
| Console and FPS (2026-12-02) | Console of the game (`engine-runtime` `console`): every behavior event as `Object › Component › Event` with the catalog's words, plus engine warnings and errors through a logging layer given to `LogPlugin`; 1000 entries kept; read by `d2o_play_console_json` (ABI 11), kept after Stop, emptied by the next Play. Studio: Console tab of the bottom panel (filters, search, Clear), frames per second over the viewport during Play (View › Show FPS). Also: UI Text opens its Style section by default (catalog `openSections`, version 17). Tests: 260 Rust (2 on the console), 109 Swift (console through the bridge). Used by the user the same day while playing the waves. |
| Wave Director, phase 4 step 3 (2026-12-02) | `hydro.wave_director` (catalog version 16): Waves, First Wave, Per Wave, Max Alive, Spawn Interval, Break, Start Delay, Auto Start. Uses every active Spawner with a prefab, in turn; counts only the enemies it asked for; an enemy leaves its wave when its Health (root or below) dies or when it is gone. Events On Wave Started, On Wave Cleared, On Enemy Killed, On Victory; action Start; live values Wave, Alive, Remaining, Next Wave In. Tests: 258 Rust (4 on the waves: three growing waves then victory, Max Alive and turns, inactive spawner left out, Start and copies made by links). Manual page Waves of Enemies. Tried by the user the same day on LAST STAND: two spawn points, three waves, score per kill, wave and score on screen, victory text and End Game. |
| Spawner, phase 4 step 2 (2026-12-02) | `hydro.spawner` (catalog version 15, new field kind `asset`): Prefab and Radius; Spawn action (Count), On Spawned event, live value Spawned. Copies go through `spawn_scene`, so they get every behavior of the prefab and their own internal links; placed at random within Radius, the same from one game to the next; Restart takes them away; End Game stops them (no fixed step). Play refuses a Spawner without prefab or with a missing or unreadable one. Tests: 254 Rust (4 on the Spawner), 108 Swift. Tried by the user the same day on LAST STAND: each hit on the target creates a Walker near the spawn point, which chases the player. |
| Prefabs, phase 4 step 1 (2026-12-02) | Format `assets/prefabs/<name>.prefab.json` (engine-core `prefab`, own `schemaVersion` 1, newer files refused): the object and everything below it, root first, placed at the origin; references to objects outside the prefab emptied and listed. Scene command `AddObjects` (one undo step, roots selected); duplication and prefab copies share `copies_with_new_ids`. Studio: Object › Create Prefab (asks before replacing), Object › Update Prefab (the prefab named after the object), Assets panel lists prefabs and places a copy where the camera looks. ABI 10 (`d2o_prefab_target`, `d2o_prefab_save`, `d2o_prefab_add`); also in the right-click menu of an object. Tests: 250 Rust (5 on prefabs), 108 Swift. Tried by the user the same day on LAST STAND: the Walker saved as a prefab, a copy placed from Assets chases and bites like the original. |
| Game interface previewed in the editor (2026-12-02) | The edit view draws UI Texts and crosshairs as they look when the game starts (`InterfaceDrawingPlugin`, `InterfacePreview`); a text hidden at start shows while its object is selected; **View › Show Game Interface** (ABI 9, `d2o_editor_set_show_interface`). Also: `{Component.key}` placeholders in a UI Text, filled from the source, and a **{ }** menu that inserts them (catalog version 14, Text field `valuesFrom`); Source listed before Text. Tests: 244 Rust (one on the preview: starting values, hidden text revealed by the selection, switch off for texts and crosshairs), 107 Swift (the switch in the editor state). Memory on a copy of LAST STAND, two runs each, Mac in use: 544 and 577 MB without the preview, 554 and 588 MB with it, about +10 MB, the same order as the gap between two runs. Not yet tried by the user. |
| Color grayed out for a model (2026-12-01) | Catalog rule `enabledBy` with `present` (catalog version 7). Tests: 216 Rust, 86 Swift, including the rule alone and the engine's real catalog. Checked on screen by the user: Color grayed out on the gem with its explanation, active on a wall. CI of `a6d1d63` green (macOS and Windows). Reference self-test on `a6d1d63`, two runs: 131 then 133 out of 134. All failures with Studio not in the foreground (window hidden: black viewport image; keys released on loss of focus during sprint and crouch), the Mac being in use during the runs. |
| Feedback from the P2b trial (2026-12-01, not committed) | Fixed: a text shown by the same event as End Game stayed hidden at 120 Hz (End Game moves to the fixed step, test that reproduced the case); a field typed without Enter was lost on Play or Save (Play and Save first commit the field being edited). Tried again by the user, everything works. Requested additions: links of an event reordered (arrows on hover, right-click, one Undo); titles of collapsible blocks clickable; Group (⌘G, Object menu and right-click) which puts the selection under an empty object without moving anything, renamed right away in the list; one icon per role in the list (character, text, crosshair, Game Flow, health, zones…, folder for an empty object that has children). Tests: 229 Rust, 91 Swift. Self-test: 138 out of 138. |
| Meshy, increment 1 (2026-12-01, not committed) | Settings › Integrations › Meshy and Generate 3D Asset (Text to 3D). Tests: 103 Swift, including 9 for Meshy against a fake server (no credit spent): bearer key, the documented errors 401, 402, 403, 404, 429 with Retry-After, 5xx; a paid request without an answer is reported as ambiguous and never sent twice; preview then refine body; a textured generation through every state down to the downloaded file; no request without a key; a failed task stops before the refine; GLB inspector (gem: 8 triangles, 1 × 1.6 × 1 m; node transforms; JPEG, Draco and external textures reported); real Keychain under a test service (skipped on CI). Self-test: 138 out of 139, the generator window opens idle with no key (the self-test uses a key store in memory, never the Keychain); the failure is the frame-cost check, with the Mac on battery at 10 %. Captures of Settings and of the generator window looked at. Not run: a real generation (it costs credits: the user runs it). |
| End of game and restart, P2b (2026-12-01, not committed) | Game Flow (catalog version 10): End Game stops the fixed loop and the mouse, the frame and the interface continue; Restart recreates the scene from the document during Update, before Rapier forgets the old bodies in PostUpdate. Tests: 228 Rust (including 4 on Game Flow: freeze with frames that continue, restart with the same identifiers and as many colliders as at the start, second request ignored and delay held by Pause, carrier destroyed), 87 Swift. Self-test: 138 out of 138; the dummy's death freezes the game through a link, then Restart (2 s) brings it back to life, "HP 100" displayed. Play at 247 ms. |
| Game interface, P2a (2026-12-01, not committed) | UI Text and Crosshair (catalog version 9), Bevy features `bevy_ui`, `bevy_ui_render`, `bevy_text`, `default_font`, turned off in the editing world. Tests: 224 Rust (including 6 on the interface: followed value, Show and Hide, absent value, inactive object, nodes removed with the object), 87 Swift (Text and Value fields, suggested values). Player on a copy of the First Person template: text and crosshair drawn, sharp on Retina. Self-test: 136 out of 136, including "a UI Text shows the health of the dummy as it changes" (HP 75 after a shot); engine screenshot in Studio (`artifacts/studio-combat-game.png`): text bottom left at 24 pt, crosshair at the exact center of the viewport. First run at 130 out of 136 with the window hidden (Play at 1055 ms): A/B the same day, Mac idle, with and without the interface in the game world: Play 326 versus 248 ms, memory before the cycles 723 versus 705 MiB, a difference of the same order as the noise between two runs. Without the sprite plugins, Play crashes: `bevy_ui` needs them. Tried by the user in Studio the same day (Test FPS project: Crosshair, UI Text "AMMO {value}" on Weapon › Ammo bottom left): everything works. |
| Presets reduced to Modern (2026-12-01) | Choice option `comingSoon` (catalog version 8), refused by the engine. Tests: 218 Rust, 86 Swift. Self-test: 129 out of 135, the three preset checks passed (Arena refused with its reason, Custom, back to Modern with Undo); the six failures with the window invisible from launch (screen locked or window covered). Menu checked on screen by the user: four presets grayed out "Coming Soon", Modern selectable. |

Rust tests per crate: `engine-core` 48 (scene format, commands, history, catalog, atomic write, behavior enabling), `engine-runtime` 43 (Health; the character in a real physics world: walk, sprint, diagonal, jump, steps, slopes, walls, sensors, display rate from 20 to 240 Hz; first-person camera), `engine-scripting` 7, `engine-editor-api` 12 (camera, picking and gizmo geometry), `engine-ffi` 6.

Swift tests of the bridge, against the real Rust library: catalog, edit then undo and redo, refused transaction without effect, save then identical reopen, numbers written without noise (`0.1` stays `0.1`), selection and tools, 50 edits then 50 undos with no extra object.

### What the Studio self-test covers

The application drives its real windows through the same commands as the user, then quits with an error code if a check fails. It uses its own settings (`com.deedoolabs.d2o.studio.selftest`) and does not touch the user's recents.

Viewport (M0): Metal layer, geometry after each resize, continuous resize, mouse and scroll wheel, frame presented, 20 detach/attach cycles, minimize, full screen, per-frame cost.

Shell (M1):

1. Studio is the active application;
2. the navigator lists the objects that the engine announces, at the same scene revision;
3. selecting an object feeds the inspector; the window carries the name of the project and the scene;
4. at 1024 × 640, each panel keeps its minimum size, without overlap, and the viewport stays at least 320 × 240;
5. each panel hides and comes back to its size through its command, whose title switches from "Hide" to "Show";
6. hiding panels never recreates the viewport surface;
7. each command of the registry has a menu item and vice versa; no duplicate shortcut; menu enabling follows the command;
8. the palette finds and runs a command, selects a scene object, shows nothing for a nonsense search;
9. dark, light, system appearance;
10. Tab leaves the viewport (filter, object list) and comes back to it;
11. closing the project shows Welcome with the project at the top of the recents; the layout (hidden panel, width) is restored on reopening;
12. New Project opens its sheet, Settings opens its window;
13. a folder without `project.json` is refused with a message, the open project stays open;
14. a project is created from the embedded template and opens; recreating at the same place is refused;
15. a recent whose folder has disappeared stays listed, marked unavailable;
16. a project whose scene is refused by the engine, opened while another is open: message, back to Welcome, never zero windows;
17. closing the project window like the user (`performClose`) closes the project and shows Welcome;
18. creating a project with the New Project sheet open closes the sheet and Welcome.

Editing (M2), in a temporary copy of the project:

19. an edit (command, world rebuild, new snapshot) takes less than 100 ms; undoing each step makes the scene unmodified;
20. New Cube creates and selects the object; the window marks the scene modified and the menu shows "Undo New Cube";
21. rename, change a single position axis and a single rotation angle, without touching the other values;
22. an invalid value is refused with its reason, the scene does not change;
23. Add Component also adds what the component needs; removing a needed component is refused;
24. duplicate, delete, undo, redo;
25. reparent, refusal of a cycle, Move to Root, Move Up;
26. an edit on two selected objects forms a single undo step;
27. a click in the viewport selects the object under the pointer; a click in empty space deselects;
28. dragging a move handle moves the object on that axis only, in one step; Escape cancels the drag; the camera does not turn meanwhile;
29. Q, W, E, R change tool in the viewport and stay text in a field; ⌘Z undoes the text there;
30. a `.glb` model is copied into the project and placed in the scene; another format is refused with an explanation;
31. Save writes the file and removes the modification mark;
32. closing with changes asks the question; Cancel keeps everything, Don't Save discards the change, Save saves before closing;
33. **M2 gate**: the reopened scene is exactly the one that was saved, with the hierarchy, the GLB model and a component unknown to Studio;
34. the embedded templates are all valid; exactly Empty 3D and First Person are available, the four others announced without being selectable; the created project keeps a record of its template and does not contain `template.json`;
35. **Play**: the game starts in under one second in the same viewport; the window shows it, the editing commands are turned off;
36. the game simulates (a body falls) and runs Health with the value set in the editor, unsaved; the edited scene does not move;
37. the game image comes from the scene's camera; an edit attempted during the game is refused with its reason;
38. Pause freezes the simulation and keeps drawing; Resume resumes; Stop gives back the viewport and the scene is identical, history included;
39. Play without an active camera is refused with what to do; 20 Play/Stop cycles without error, stable memory; closing the project during the game stops the game;
40. **Export**: `Export Game` saves the scene, builds an application; moved elsewhere and launched, it loads the scene, simulates, and carries Health with the value set;
41. **First Person**: a project created from the template opens with its player selected; in Play the game takes the keyboard and requests the pointer;
42. through real events sent to the viewport, on the First Person Controller in the Modern preset: W moves forward at 5 m/s, Shift sprints at 7.5 m/s, C crouches at 2 m/s and releasing it stands back up, Space jumps 0.74 m (0.76 expected, read every 20 ms) and the player falls back;
43. a click captures the pointer and the mouse turns the view (a quarter turn, then W goes in the new direction); Escape gives back the pointer and releases the keys; Stop gives it back too;
44. choosing a preset announced as "Coming Soon" (Arena) is refused without changing anything; going back to Modern writes its values and keeps the camera, a single Undo gives back the old ones; a value changed by hand switches the preset to Custom; this speed is the game's speed at the next Play; Play is refused if the controller's camera has been deleted.

Last run: 134 checks out of 134, release build, 2026-12-01. This numbered list dates from B2a; the checks added since are described with each batch in the limitations below.

Images produced in `artifacts/` and looked at: viewport (lit scene with shadows), viewport with grid, selection outline and move handles, workspace in dark and in light, editable inspector and Assets tab, Welcome with the icon, New Project sheet, Settings, palette.

## Measurements (release)

| Measurement | Value | Target |
| --- | --- | --- |
| Cost of `tick` on the main thread, median | 0.9 ms (8 objects), 0.9 to 1.1 ms (1000 cubes) | — |
| Cost of `tick`, p95 | 1.4 to 1.9 ms | half a frame: 4.2 ms |
| Cost of `tick` at the last run (B2a) | median 2.5 ms, p95 2.9 ms: higher than the usual 0.9 ms, not explained, to be measured again with the Mac idle | — |
| Cost of `tick`, worst of the last 240 frames | 1.6 to 6.0 ms | 8.33 ms at 120 Hz |
| Rate | 114 to 122 ticks/s on a 120 Hz display | — |
| One edit end to end, 9 objects | median 0.6 ms, worst 1.8 ms | < 100 ms |
| One edit end to end, 1002 objects | median 60 to 64 ms, worst 73 to 79 ms | < 100 ms |
| Opening a project (session creation) | 38 to 52 ms | — |
| Create a project from Empty 3D and open it | 420 ms | < 10 s |
| First frame after attaching the viewport | 118 to 135 ms | — |
| Play: from the click to the first game frame | 200 to 310 ms; 254 to 326 ms with the game interface (P2a), about 80 ms more | < 1 s |
| Exporting a game | 240 to 260 ms | — |
| Exported game (example scene) | 53 MiB; 62 MiB with the game interface (P2a) | empty runtime < 30 MB |
| `D2O Studio.app` | 134 MiB, of which 53 is runtime; `Hydro Studio.app` 159 MB with the game interface (P2a), binary 100.5 MB instead of 85.3, player 65.6 MB instead of 56.4 | < 100 MB |
| Idle memory footprint, Studio open on the example | 348 MB | < 300 MB |

**An edit on 1000 objects is close to the limit.** After each command, the world is rebuilt in full from the document and Studio reads the whole scene again. It is simple and safe; at 1000 objects it costs 60 ms. We will have to rebuild only what changed before aiming at larger scenes.

**Main thread.** The viewport presents without vertical sync (`PresentMode::AutoNoVsync`): the rate is that of the display link that calls `tick`. Before this setting, the p95 was around 7 ms.

**Memory over 60 Play/Stop cycles** (self-test, release): 787 MiB before, 815 after 20 cycles, 778 after 40, 805 after 60. A plateau with noise of about 20 MiB, not a slope: no leak from the game world. The check's 5 % threshold is close to this noise and failed once (754.6 → 796.9).

**Memory.** Idle, Studio open on the example: 348 MB at the end of B1, as after M1 (343 to 349). During Play, the self-test records a peak of 110 to 200 MiB above the editor alone: two worlds coexist.

**Two memory regimes, cause unknown.** During M2, the same measurement gave 535 to 595 MB, and the rebuilt M1 build then gave 523 to 621 MB: M2 was not the cause. I had assumed that two external displays were the reason. That is contradicted: the 348 MB at the end of B1 were measured with these two displays still plugged in. So there are two regimes, around 350 and 550 MB, and I do not know what makes it switch from one to the other.

M1 memory trials, built-in display only: editor shadows at 1024 instead of 2048, from 395 to 337 MB (reproducible, kept). The MSAA and render scale trials are inconclusive: I did not check that these settings were applied, and two results contradict each other. About 195 MB of graphics memory remain of unidentified origin.

## Not run

- **Real clicks in the interface.** The self-test goes through the commands and the models. Nobody has clicked a toolbar button, a menu item, a recents row or the Create button. Keyboard shortcuts are not typed: only their presence and uniqueness in the menus are checked.
- **VoiceOver, Full Keyboard Access, Increase Contrast, Reduce Motion**: labels and settings written, no trial.
- **Trackpad** (pinch, two-finger scroll): code present, no real event.
- **Second display** and display change.
- **Moving the dividers with the mouse**: the positions are set by the test, not dragged.
- **Toolbar**: in the window images, its buttons appear as white pills (the system material is not rendered off screen). Their icons and position have not been seen.
- **Screen tearing**: presentation without vertical sync is validated by numbers only.
- **Look of the viewport next to the panels**: the window images do not contain the Metal rendering; it is checked separately.
- **Play/Stop**: does not exist yet (M3).
- **Windows**: no local run. CI compiles and tests the Rust code there, in a reduced and non-blocking job since 2026-11-30 (ADR 0003): a Windows failure no longer turns `main` red, so this job must be looked at from time to time.
- **M2 CI**: nothing from M2 has run in CI yet, nor the fix for the M1 failure.
- **Drag and drop** in the navigator (reparenting) and from the Finder to Assets: the code exists, only the commands it triggers are tested.
- **Inline renaming** in the navigator, color picker, Add Component popover, context menus: written, never handled.
- **Rotate and scale handles**: the geometry is tested and they share the move code, but only move has been dragged end to end.
- **M2 memory with the built-in display only.**
- **Real click on a navigator row.** The rows are also drag-and-drop sources; I have not checked that a simple click always selects.
- **Frame that follows an edit.** The world is recreated: I have not looked at whether a GLB model disappears for one frame while it reloads, or whether the handles jump.
- **History memory** after many edits on a large scene: bounded by calculation (128 MB estimated), not measured.

### To check by hand

0. Run `scripts/measure-memory.sh` at several times of the day and note what differs when the measurement goes from 350 to 550 MB.
1. `open "dist/Hydro Studio.app"`: Welcome appears with the icon. Create a project with New Project…, then reopen it from the recents by double-click.
2. Look at the toolbar: three buttons with readable icons. Click each one, then each item of the File and View menus.
3. ⌘K, type a few letters, up and down arrows, Enter, Escape.
4. ⌘0, ⌥⌘0, ⇧⌘Y, ⇧⌘N, ⌘O, ⇧⌘W, ⌘,.
5. Drag the dividers to their stops; shrink the window to the minimum.
6. Drag in the viewport, right-click drag, scroll wheel, pinch. Look for tearing during orbit, resize and in full screen.
7. VoiceOver on the navigator and the inspector; Full Keyboard Access with Tab.
8. Light and dark appearance from Settings.
9. Move the window to another display.
10. Editing: drag an object onto another in the navigator, rename with Rename, change a color, Add Component, context menu.
11. Tools: W, E, R then drag each handle; Escape during a drag; F to frame; click an object, then empty space.
12. Drop a `.glb` from the Finder onto the Assets tab, then double-click it.
13. Play (⌘R), Pause, Resume, Stop (⌘.); add Health to an object, uncheck it, check it again; watch the "Current" value during Play.
14. ~~File > Export Game…, then double-click the exported application.~~ Done by the user on 2026-12-01 (phase 1): launched from the Finder without a warning, ⌘Q quits.
15. Leave the Mac idle during a full self-test run.
16. Done by the user on 2026-12-01 (guided trial, Modern preset): movement, vertical mouse direction, ramp, step, low wall, door, crouch tunnel; weapon in Aim Camera on a crate with Health and Death Action (damage, disappearance, continuous fire, R, crate given back on Stop): everything works. Rest of the original list: **First Person**: create a First Person project, ⌘R, click in the viewport to capture the mouse. Check: the vertical mouse direction (only horizontal is tested), smoothness at 120 Hz, ZQSD on a French keyboard, the ramp, the step, the low wall to jump over, the door, the low tunnel to pass while crouched (C), then the four other presets from the inspector. Escape must give back the cursor.
17. Export this project and launch it by double-click: mouse capture on click, Escape, then ⌘Q to quit.

## Known anomalies and limitations

- **Memory over budget**, and M2 measurement to be redone without an external display. See the measurements.
- **An edit on 1000 objects costs 60 to 80 ms**: full world rebuild and full scene re-read.
- **The self-test requires Studio to stay the active application.** Otherwise the palette and the screenshot fail: this is what made a palette check fail on a 1000-cube run.
- **The editing viewport no longer simulates anything** (ADR 0005): a dynamic body stays where the document puts it. Simulation runs in Play mode.
- **Picking by bounding box**, not by triangle: a click near a sphere, inside its box, selects it. Cameras, lights and empty objects can only be selected in the navigator.
- **Gizmos**: per-axis handles only. No plane, no uniform scale, no snapping, no orthographic view, no fly mode.
- **Reparenting keeps the place in the world**, except under a parent with non-uniform scale that is rotated, where the shear is lost.
- **History**: 200 steps at most, each keeping a copy of the scene, within an estimated budget of 128 MB. A scene of 1000 objects therefore keeps about forty steps.
- **Numeric fields**: keyboard input only, no dragging to adjust, no per-property reset (reset is per component).
- **Assets**: only `.glb` models import and are used. Images and sounds are listed if they are in the folder, nothing uses them. No thumbnails, no asset identifier: a scene designates a model by its path, so renaming the file breaks the reference.
- **Materials**: one color per object. No textures or shared material.
- **Console**: absent. The bottom panel has Assets and Diagnostics.
- **No automatic recovery save** and no restore after a crash.
- **Play on a large scene**: not measured. The Play checks only run on the example.
- **Component versions**: declared, but no migration code exists yet.
- **Input**: keyboard and mouse only. The key table cannot be edited in Studio. No gamepad. The input path through the ABI is covered only by the local self-test, not by CI.
- **Character**: no moving platforms. Crouch exists in the First Person Controller only.
- **First Person Controller** (`docs/behaviors/first-person-controller.md`): five presets and Custom. Tested in the engine by 27 tests (speeds of each preset, jumps, coyote time, buffer, bunny hop, Arena momentum, crouch under a low ceiling, Kill Zone, steps, slopes, 30 to 144 frames per second, camera effects). In Studio, the self-test only plays the Modern preset. The camera effects (bob, tilt, landing dip, sprint FOV) and the feel of the five presets have never been looked at while playing. The inspector was looked at on a screenshot: Preset menu, Camera, Movement section open, four sections collapsed; long labels are truncated there ("Backward Mult…") and the full name appears only in a tooltip. Stamina, slide, fall damage and prefabs do not exist. The First Person template preview predates the low tunnel.
- **Character stutter, fixed.** Two self-test runs had read abnormal speeds (3.10 m/s when sprinting, 0.81 m/s when walking). Cause found: on the ground, the motor pushed slightly downward at each step, and the physics controller then lost a whole movement step, two to four times in five seconds. The push is removed; a test checks five seconds of walking without a single lost step, at four display rates. The jump read at 0.76 m in a debug run is not explained by this defect and has not been reproduced.
- **Behaviors**: Health, First Person Controller, Character Motor, Player Input, First Person Camera, Third Person Camera, Top Down Camera, Aim Controller, Score, Collectible, Timer, Death Action, Interactable, Weapon, Contact Damage, Kill Zone, Checkpoint. Sheets in `docs/behaviors/`.
- **B5a: Follow Target** (2026-12-01). Engine: 9 tests in a real physics world (speed and stop, detection radius, named target, nearest player, dead target then brought back to life, vanished target, speed capped by the motor, display rate, live value). Horde measurements in release (`--example horde`): see the sheet; 100 tightly packed pursuers cost 9 to 11 ms per step. No Studio self-test check for this behavior.
- **CI red on `db0a65a`.** The Rust accent test opened a real editor session, and on CI the macOS event loop cannot be created off the main thread (panic in winit, macOS and Windows). Rewritten at the level of the editor tools; local fix.
- **Hydro and native palette** (2026-12-01). Public name Hydro (app, executable, identifier, menus, welcome, logos), public identifiers `hydro.*` with reading of the old `d2o.*`, carry-over of D2O Studio settings, exported games with the new identifier and the old marker recognized. Interface in macOS semantic colors, accent chosen in macOS, viewport selection outline in that accent (ABI 6). Tests: 205 Rust, 85 Swift, including the contrast of the resolved tokens in light, dark and increased contrast. Self-test: 147 out of 147 on the built-in display, after a run at 144 out of 147 where keyboard and mouse events had been lost (the detail of these three checks does not give the state of the window). Before and after screenshots looked at, including in increased contrast forced in the app. Not checked: a system accent other than the default blue, the Mac's real accessibility settings, the app launched normally (the settings carry-over does not run during the self-test). Deviations noted on the screenshots: the welcome window no longer has two distinct backgrounds, and the selection outline is almost the same blue as the Z axis. Runs on a 60 Hz external display make the rate checks fail: same result with the old B4, due to the display.
- **B4: Weapon, Contact Damage** (2026-12-01). Engine: 11 tests in a real physics world (4 hits per second at 30, 60, 120 and 144 frames per second, damage category and source, magazine emptied then reloaded automatically, R, range, wall, layers, Health of a parent, turret fired through a link, click that takes the pointer without firing, camera aiming that follows the view, Contact Damage on entry then once per second at the four rates, spared layer, live values). Studio self-test: 3 checks with real clicks, in a Top Down project until 2026-12-01, then in an Empty 3D project where the self-test builds the player (one hit, 100 → 75 and 11 ammo, pointer free; button held until the dummy dies; scene intact after Stop). Two runs in release: 139 then 143 out of 143; the first with Studio not in the foreground ("Studio active: false"), which makes the keyboard checks fail. A defect found by a test added afterwards: a click pressed and released in the same frame did not fire; the press is now kept until the next step, tested at the four rates. The self-test also clicks in First Person with a weapon in Aim Camera (the capture click does not fire, the next one does). The weapon has not been tried by hand. In the exported game, firing is not checked.
- **First Person jump read at 0.43 and 0.44 m** (two runs out of five). Cause found by calculation, not observed: since the crouch step was added, W stays pressed about 2.6 s in the self-test and the player stops around z = −2.25, under the door lintel (bottom at 2.2 m). The head then has only 0.4 m to rise. The self-test now moves the player back into the room before jumping, and the check's detail gives the position: 0.76 m at z = 0.56 in the next run.
- **B3b: Death Action, Interactable, layers** (2026-11-30). Engine: 10 tests in a real physics world (character killed by a zone and brought back to life at its start, disabling after its delay, destruction after the links of its last event, Execute without death, E key once per press at 30, 60, 120 and 144 frames per second, the nearest thing only, volume crossed counted at each entry, six combinations of layer and filter, checkpoint of another layer ignored). Swift: a link replaced in place by the real engine, with its Undo. Studio self-test, three runs in release: 138, 139, then 138 out of 139. First failure: the First Person jump read at 0.43 m instead of 0.76, not reproduced in the next two runs (0.72 and 0.75) and not explained; the engine tests on this jump pass. Second failure: the 5 % memory check described above as noisy (757.1 → 796.7 MiB). Nothing from this batch is played by the self-test or has been tried by hand in Studio: not the E key, not Death Action, not the link replacement menu.
- **Links, Score, Collectible, Timer** (2026-11-30). Engine: 8 format tests (add, remove, undo, target deleted then restored, duplication, loop reported, unknown identifiers kept) and 11 tests in a real physics world (an action run exactly once per event at 30, 60, 120 and 144 frames per second, several links in order, chain of links, loop that runs without growing, 300 actions requested of which 44 dropped and counted, absent target ignored). One test compares the catalog and the game in both directions. Swift: a link created by the real engine, modified, broken, restored. Studio self-test: 139 checks out of 139 in release, full run, including a Timer → Score link played in Studio. The inspector was looked at on two screenshots (valid link, link whose target is deleted). The menu to add a link was tried by hand by the user on 2026-11-30 (Third Person, Collectible on the crate, On Collected to the floor's Score ▸ Add, value read during Play): it works. In the standalone game links are not checked, only scene loading is.
- **Third Person and Top Down** (2026-11-30, set aside on 2026-12-01: their 13 self-test checks are turned off by `setAsideTemplateChecks`, the engine tests stay active). A full self-test run then passed (139 out of 139), with their 12 checks. Engine: 9 tests in a real physics world (camera 4 m behind the target, orbit with the mouse and limits, wall behind that brings the camera closer without ever going through it, follow from above, orthographic view, aiming by movement and by the camera) and 5 unit tests. The standalone game loads both scenes. Studio self-test: three runs, 129, 129 then 128 out of 135, all with Studio not in the foreground from the first check ("window visible: false"), which makes the keyboard checks fail. The 12 checks of the two templates passed in at least one of the three runs, including pointer aiming (right -90°, up 0°, left 90°) and mouse orbit; no fully green run was obtained with these templates. Pointer aiming is tested only in Studio, not in the engine alone. During its self-check (`--smoke-frames`), the standalone game no longer takes the mouse.
- **Kill Zone and Checkpoint** are tested in the engine (respawn at the start, at the checkpoint, Kill mode with Health, disabled zone). They are not played in Studio by the self-test: the First Person arena is closed, you cannot fall there.
- **Health** is linked through links: a Kill Zone or a Collectible can damage or heal it. So can a Weapon or a Contact Damage volume.
- **Only one instance of a behavior per object.**
- **Export**: ad hoc signing, valid on this Mac only. No Developer ID, no notarization, no icon or window settings for the game.
- **Size**: Studio weighs 134 MiB and an exported game 53 MiB, above the targets.
- **Black screenshot when the window is hidden.** If Studio goes to the background during the self-test, macOS no longer presents a frame and the viewport screenshots are black. Checked on seven screenshots: all the black ones were taken with the window hidden and Studio inactive, all the good ones with the window visible. It is not a rendering regression, but the self-test can only be validated on a Mac left idle.
- **Non-localizable texts**: hard-coded strings, in English.
- **Templates**: since 2026-12-01, only Empty 3D and First Person are available. Third Person and Top Down are set back to "Coming Soon" with Platformer and Isometric; their projects and previews stay embedded, without being offered. The three gameplay templates have their preview, rendered from their scene by the standalone game; Empty 3D has none and shows an icon. The New Project window presents the six cards in a grid, then asks for the name and location; arrows and double-click are written there but never handled by hand.
- **No LICENSE file at the repository root**, while `Cargo.toml` declares MIT. Each template embeds its license.
- **A fully hidden window is not drawn**, and a screenshot requested at that moment is black.
- The script VM is not linked to any object. It is not a security sandbox.
- Missing models do not have a magenta placeholder yet.

## Run of 2026-12-04 (after the Studio-first reset)

- `cargo test --workspace`: 252 passed, 0 failed (HECT included). `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `scripts/build-studio.sh test`: 113 passed, 0 failed.
- Studio self-test (release): 138 of 138 checks passed, after two out-of-date checks were updated (the move-handle drag now turns snapping off; the CAMetalLayer check accepts the labels' sublayers). Frame cost p95 1.30 ms with the Mac idle. An earlier run that day failed 5 checks: Studio had lost the foreground (palette, viewport, sprint, crouch), and the frame cost measured 4.58 ms on a charging battery.
- HECT `--profile core-3d` 1.0.0, 29 mandatory tests: 14 have code, 15 have none yet (NOT_IMPLEMENTED). The exit code is 1, as expected while requirements have no test.
  - First full run: 14 PASS.
  - One run gave HECT-REN-001 FAIL with an all-black picture: the player window was covered, and macOS does not draw a covered window. Fixed: during a self-check (`--smoke-frames`) the player window stays on top, and the player prints `SMOKE window occluded=true|false`; HECT-REN-001 is BLOCKED when it was hidden. Checked by hiding the window during a run: `occluded=true`, black picture, BLOCKED; visible: PASS.
  - Last run: 14 PASS. `--profile fps-modern` 0.1.0 (draft): 28 PASS, 21 NOT_IMPLEMENTED.
  - Studio self-test after this change, three runs:
    - 135 of 138: Studio's window was hidden at launch ("visible: false, active: false"), which failed the visible-window check and the viewport picture.
    - 137 of 138, then 138 of 138 on an idle Mac.
    - The three export checks passed every time. They run the exported game with `--smoke-frames 120`, so with its window on top.
  - The move-handle drag failed in the first two runs and passed in the third. The move was the same every time (X 0 → 0.11851404), so another condition failed (drag started, one revision, "Move" undo label, drag ended). The cause is not established; the check now prints each condition.
  - Report: `artifacts/hect/report.json`.
- HECT checked against broken fixtures (a copy, through `HECT_DIR`): every test with code turned to FAIL or ERROR, except TIM-001 and TIM-002. A fixture cannot break those, nor the focus loss of INP-002. A runner whose verdict ignored failed assertions and timeouts failed 3 of its own tests.
- `mkdocs build --strict`: no warning.
- Evidence summary per capability: `docs/hrgb/runs/2026-12-04.json`, used by `docs/hrgb/HYDRO_CAPABILITY_MATRIX.md`.

## Lot L2 (2026-12-04): identity, value types, asset references

Decisions in `docs/adr/0007-identity-values-and-asset-references.md`.

- Value types (`engine-core` `values`): one set (bool, int, float, text, vector2, vector3, rotation, color, choice, object, asset, variant) reads every catalog field and every link parameter. A link parameter of the wrong type is refused with what was expected and found; one this build does not declare is kept as it is.
- Asset identity: a sidecar `<file>.meta.json` next to each asset. References are written `{"asset": id, "path": hint}`; a plain path is still read. The hint is never a fallback: a lost identity is not replaced by a file of the same name. Duplicates, sidecars without their file and unreadable sidecars are reported, never repaired, at the top of Studio's Assets panel.
- Scenes and prefabs: schema version 2, written only by the editor's save, which gives the used assets their identity. Unknown fields of a scene, an object or a prefab survive a save. Version 1 files still load. The shipped scenes, the example and the templates are stored in version 2 (templates 1.0.1 / 1.1.1, `requires.sceneSchemaVersion` 2).
- Rename: **Rename…** in the Assets panel moves the file and its sidecar through Rust (`d2o_asset_rename`). Every scene and prefab file that names the asset is rewritten at once (in version 2), and the open scene and its undo history follow: closing without saving breaks nothing.
- Export: the files to ship are computed in Rust (`export::closure`, `d2o_project_closure_json`): project file, main scene, the assets it uses through its prefabs, their sidecars, `LICENSES/`. A missing asset stops the export and is named with what uses it.
- Prefab copies: the objects of a copy get `UUIDv5(copy root, prefab object ID as text)`, so the same copy gives the same IDs after a reload.
- ABI version 14: `d2o_project_closure_json`, `d2o_asset_rename`, `d2o_asset_problems_json`.

Run on the final state:

- `cargo fmt --all --check`: OK. `cargo clippy --workspace --all-targets --locked -- -D warnings`: clean. `cargo test --workspace --locked`: 276 passed, 0 failed (one runtime test: a Spawner reaches its prefab by identity after a rename, with a stale path as hint).
- `scripts/build-studio.sh test`: 118 passed, 0 failed (rename on a version 1 project, then closed without saving: the files on disk follow).
- Studio self-test (release, idle Mac): 142 of 142. New checks: a renamed model keeps its identity and its users; a sidecar without its file is reported and kept; Save writes version 2 with IDs; Export refuses a game whose model is missing and names it; the exported game holds exactly the closure. An earlier run of the same day gave 134 of 139: the screen was locked, the window was not visible (window, viewport and game pictures, active application).
- HECT `--profile core-3d` 1.0.0 (frozen, unchanged): 14 PASS, 15 NOT_IMPLEMENTED. `--profile fps-modern` 0.1.0 (draft): 34 PASS, 21 NOT_IMPLEMENTED. New tests: HECT-ID-001, ID-002, ID-003, AST-010, AST-011, AST-012, on the `asset-library` fixture and on files they write. Each was shown to fail on a deliberate break of the code it covers (alpha dropped from colors, parameter types not checked, rename not followed, missing asset not reported, sidecars not shipped, random instance IDs), then the code was put back.
- HRGB: collect, check (0 problems) and render. D3-CORE-04 is PASS on the five axes; D3-STUDIO-01 and D3-STUDIO-09 have HECT evidence (D3-STUDIO-09 stays PARTIAL on HECT: no clean machine).
- `mkdocs build --strict`: no warning. Manual: renaming models and prefabs, identity problems, what the export contains and when it is refused (English and French).

Not done in L2: a command to give a copied asset a new identity (the manual says to delete the copy's sidecar); textures and sounds are not referenced by ID yet; the Assets panel reads the folder again only on its own actions, not when Studio comes back to the foreground.

## Lot L3, first slice (2026-12-04): logic sheets

Decisions in `docs/adr/0008-logic-sheets-core.md`. Primitive P-LOGIC-CORE.

- `engine-core` `logic`: a `Logic` component holds an object's sheet, with typed variables (the value types of L2) and rules: an event, an optional condition, an ordered list of actions. Expressions are literals, variables and the four calculations.
- One registry of operations (`logic::operations`): behavior event and action, compare, all, any, not, set and add to a variable, add, subtract, multiply, divide.
- A broken shape refuses the file, as for other components. What a user can fix is kept and reported in words with its rule and place (`logic::problems`): an operation or a type this version does not know, a deleted object or variable, a wrong type, a division by zero. A literal is read by the type of what it is compared with or given to.
- Links convert into rules (one per link, same order, IDs derived from the object) and back (`rules_from_links`, `links_from_rules`). The conversion is not applied on load or save yet: it waits for the rule editor (L4).
- A prefab copy points its rules at its own objects; a target outside the prefab is emptied.
- Nothing changes in Studio, the runtime, the FFI or the files the editor writes. `Logic` is not in the catalog yet, so the inspector does not show it.

Run on the final state:

- `cargo fmt --all --check`: OK. `cargo clippy --workspace --all-targets --locked -- -D warnings`: clean. `cargo test --workspace --locked`: 284 passed, 0 failed (8 new tests in `logic`).
- Swift tests and the Studio self-test were not run again: nothing in Studio or the FFI changed. HRGB uses the L2 logs for them.
- HECT `--profile core-3d` 1.0.0 (frozen, unchanged) and `--profile fps-modern` 0.1.0 (draft): core-3d 13 PASS, 1 FAIL, 15 NOT_IMPLEMENTED; fps-modern 36 PASS, 1 FAIL, 21 NOT_IMPLEMENTED. The FAIL is HECT-REN-001 in both: the screen was locked, the player's picture was black (the same cause as the first L2 self-test). Nothing in rendering changed; it is to run again on an unlocked Mac. New tests on the `logic-sheets` fixture: HECT-LOG-002 (an unknown operation kept through a save and reported), LOG-003 (the links of a scene convert into one rule each and back), LOG-004 (a sheet round-trips through a save byte for byte). LOG-002 and LOG-003 were shown to fail on a break of the code they cover (unknown operations not reported, links given back in the wrong order); LOG-004 on a fixture changed by one space. The code and the fixture were put back.
- HRGB: collect, check (0 problems) and render. `mkdocs build --strict`: no warning. The matrix moved on the HECT axis only: D3-LEVEL-09 has T PARTIAL with LOG-002 to 004 (conditions are written and checked; no rule runs yet).
- No manual change: there is nothing a user can do with sheets yet.

## Lot L3, second slice (2026-12-04): rules run

Decisions in `docs/adr/0009-logic-runtime.md`. Primitive P-LOGIC-RUNTIME.

- `engine-runtime` `behaviors::logic`: an object with a `Logic` sheet gets its rules compiled at spawn, with its own variables (a Spawner copy too). A rule with a problem is skipped whole, counted and reported; the others run.
- Order: events in the order they came; for one event, sheets in the order their objects were spawned, then rules, then actions. Links run before rules. A variable written by an action is seen by the actions and rules after it.
- Wait (`wait`): the rest of the rule is kept on its owner and runs after that much game time, counted at the physics step like timers. The game never waits. A despawn or a restart of the game drops it. While a rule waits, a new event for it is ignored and counted.
- Custom events: a sheet declares the events it receives (`events`, an ID and a name); `event.send` sends one to an object, `event.received` starts a rule. No payload yet.
- Limits: at most 256 custom events sent by rules per frame; a loop of custom events is cut there (waits that end and events of behaviors are never dropped) and the rule that sent it is reported once with a count. A run-time error (division by zero, a whole number past its limits, a wrong type, a negative Wait) stops the rest of its rule only, and is reported with the object, the rule and the action (`LogicReport`, `LogicStats`, a warning in the log).
- `engine-core` `logic`: the operations `wait`, `event.send` and `event.received`, the `events` list, a check that names a variable of an unknown type inside the rule that uses it, and the evaluator `logic::Values`.
- Studio does not show rules yet (L4). Play and the exported game use the same runtime; no exported game with rules has been run yet. A scene with rules opens in the editor, plays and keeps its sheet through a save (a Swift test).

Run on the final state:

- `cargo fmt --all --check`: OK. `cargo clippy --workspace --all-targets --locked -- -D warnings`: clean. `cargo test --workspace --locked`: 296 passed, 0 failed (8 runtime tests in `logic_tests`, 2 more in `engine-core` `logic`, one in `spawner_tests`: each Spawner copy has its own rule variables, one in `scene`: a scene with rules opens in a world without the game, as the editor's; one test checks that the runtime runs exactly the operations of the registry).
- `scripts/build-studio.sh test`: 119 passed, 0 failed (Studio Play embeds the runtime, so it was run again; new: a scene with rules opens, plays and keeps its sheet through a save).
- Studio self-test (release, final build): 142 of 142. Runs of the same day that did not pass every check: 139 of 142 with the window not visible (viewport pictures, command palette), and 140 of 142 with a handle drag that did not start and memory growth of 5.0 % across Play/Stop (787 to 827 MiB); the next run of the same build passed every check (815 to 819 MiB).
- HECT: core-3d 1.0.0 (frozen, unchanged) 14 PASS, 15 NOT_IMPLEMENTED; fps-modern 0.1.0 (draft) 40 PASS, 21 NOT_IMPLEMENTED. HECT-REN-001 passes again on an unlocked Mac. New tests on the `logic-order`, `logic-loop` and `logic-wait` fixtures: HECT-LOG-010 (rules run in a stable order at 30, 60 and 144 frames per second), LOG-012 (a loop of custom events is cut and reported, the game goes on), LOG-013 (Wait does not block the game and ends with its owner). Each was shown to fail on a break of the runtime: sheets run in reverse order, the cut not reported, waits counted four times too fast. The code was put back. Cancellation itself rests on the waits living in the owner's component, so no break of code short of moving them out can show it; the cargo test of a restart during a Wait covers the same path.
- HRGB: collect, check (0 problems) and render. D3-CORE-03 gets runtime and HECT evidence and stays PARTIAL: custom events carry no payload.
- `mkdocs build --strict`: no warning. No manual change: rules cannot be made in Studio yet.

## Lot L3, third slice (2026-12-04): On Start, triggers, unavailable operations

Decisions in `docs/adr/0010-logic-adapters.md`. Primitive P-LOGIC-ADAPTERS, first part.

- On Start (`object.started`): runs once for each sheet spawned (scene load, each Spawner copy, again after a restart), inactive objects included, before the events of its frame.
- Trigger Enter and Exit (`trigger.entered`, `trigger.exited`, on `self` or another object): the source must be a sensor Collider, otherwise the checks report it. What enters is an object of a moving body that is not itself a sensor; the floor a zone rests on never enters, nor does a Collider without a body. The runtime keeps what is inside each trigger, so a crossing gives one Enter and one Exit. Exit also fires when what is inside is deactivated or destroyed; nothing fires once the trigger itself is switched off (a pickup that deactivates itself gets no Exit).
- Unavailable operations: the registry can mark an operation unavailable with its reason. The first is Play Sound (`audio.play`, no audio yet). Its use is reported and its rule skipped; the other rules run.
- Restart clears the trigger messages and what was inside the triggers.
- Out of this slice: setting a component property from a rule, collisions between solid bodies, a layer filter on rule triggers.

Run on the final state:

- `cargo fmt --all --check`: OK. `cargo clippy --workspace --all-targets --locked -- -D warnings`: clean. `cargo test --workspace --locked`: 307 passed, 0 failed (8 runtime tests in `logic_adapter_tests`: Enter and Exit once each per crossing at 30, 60 and 144 frames per second, a rule on another object's trigger whichever is spawned first, a pickup that deactivates itself gets no Exit, what is destroyed or deactivated inside leaves once, what never entered never leaves, On Start once per spawn and again after a restart, an unavailable operation skips its rule; two in `spawner_tests`: each copy runs its On Start once, a copy listens to its own trigger; one in `engine-core` `logic` for the new checks).
- `scripts/build-studio.sh test`: 119 passed, 0 failed (Studio Play embeds the runtime).
- Studio self-test (release, final build): 142 of 142, at the first run.
- HECT: core-3d 1.0.0 (frozen, unchanged) 14 PASS, 15 NOT_IMPLEMENTED; fps-modern 0.1.0 (draft) 42 PASS, 21 NOT_IMPLEMENTED. New tests on the `logic-unavailable` and `logic-trigger` fixtures: HECT-LOG-021 (an unavailable operation is reported and its rule skipped, the others run) and LOG-022 (Trigger Enter and Exit fire once each at 30, 60 and 144 frames per second; the floor under the zone does not enter it; standing inside adds nothing). LOG-022 was shown to fail when static objects may enter (and the cargo test `what_never_entered_never_leaves` when the runtime forgets what is inside), LOG-021 when the checks do not report unavailable operations. The code was put back.
- HRGB: collect, check (0 problems) and render. D3-LEVEL-03 gets runtime and HECT evidence for Enter and Exit and stays PARTIAL (no once mode). D3-PLAY-11 (pickups) moves from NOT_IMPLEMENTED to PARTIAL on the runtime axis: nothing restores a pickup after a load.
- `mkdocs build --strict`: no warning. No manual change: rules cannot be made in Studio yet.

## Lot L3, fourth slice (2026-12-04): tags

Decisions in `docs/adr/0011-tags.md`. Primitive P-TAGS, first part.

- `engine-core` `tags`: a `Tags` component (`{"names": [...]}`) on any object, a prefab object too. A name is 1 to 64 characters without spaces at its ends, compared exactly; a broken shape refuses the file.
- A rule's `component.action` may target a tag (`{"tag": "enemy"}`). The tag is resolved when the action runs: every object of the tag at that moment gets the request, inactive ones and Spawner copies included, in spawn order. An object of the tag without the component ignores it. That no object has the tag is not a problem. Such a rule has no link form.
- `engine-runtime`: a `Tagged` component at spawn, with the spawn order. A switched-off `Tags` component gives no tags.
- Out of this slice: sending a custom event to a tag, filtering triggers by tag, counting the objects of a tag, a Has Tag condition. Studio has no tag field yet (L4).

Run on the final state:

- `cargo fmt --all --check`: OK. `cargo clippy --workspace --all-targets --locked -- -D warnings`: clean. `cargo test --workspace --locked`: 314 passed, 0 failed (in `engine-core`: tags checked and read, a tag target checked without an object and with no link form, a prefab keeping tags and tag targets; in `engine-runtime`: an action on a tag reaches every object of the tag and only them, a tag resolved when the action runs (after a Wait, an object destroyed meanwhile gets nothing, one without the component ignores it), objects of a tag in spawn order, and in `spawner_tests` the copies spawned since are reached).
- `scripts/build-studio.sh test`: 119 passed, 0 failed.
- Studio self-test (release, final build): 142 of 142, at the first run.
- HECT: core-3d 1.0.0 (frozen, unchanged) 14 PASS, 15 NOT_IMPLEMENTED; fps-modern 0.1.0 (draft) 43 PASS, 21 NOT_IMPLEMENTED. A first fps-modern run of the final build had HECT-REN-001 BLOCKED (macOS hid the player window while it drew); the profile run again passed it. New test on the `tags-wake` fixture: HECT-TAG-001 (the player enters a trigger, its rule wakes every hidden object of the tag and reaches a Spawner copy carrying it, at 30, 60 and 144 frames per second; an object without tags and one of another tag stay hidden). It was shown to fail when `wave-2` is read as `wave`; the code was put back.
- HRGB: collect, check (0 problems) and render. D3-AI-11 (a trigger wakes a group) gets runtime evidence and HECT PARTIAL: tags and rules are not made in Studio yet.
- `mkdocs build --strict`: no warning. No manual change: tags cannot be set in Studio yet.

## Lot L3, fifth slice (2026-12-04): game time

Decisions in `docs/adr/0012-game-time.md`. Primitive P-TIME, first part.

- Game Flow gets three actions, for links and rules: Pause Game, Resume Game and Set Time Scale (Scale between 0.1 and 4).
- Pause Game freezes the game as End Game does, with its own flag: Resume Game does not lift End Game, Studio's Resume does not lift Pause Game, Restart lifts it. It takes effect after the next fixed step, so what was asked with it happens; what is asked while paused waits for Resume. Requests are read every frame, so Resume works while no fixed step runs.
- Timer gets a Clock: Game Time (as before) or Real Time. A real-time timer counts every frame and goes on while the game is paused, ended or slowed down; it stops during Studio's Pause and the splash.
- The time scale applies to game time and the restart delay, not to real-time timers. A frame still runs at most 4 fixed steps: at 30 frames per second, 2 is the fastest reached. Restart sets it back to 1.
- Visible in Studio: the Timer's Clock field and the three actions appear in the inspector and in links, from the catalog alone; no Swift test or self-test check looks at them yet. The link editor fills Scale with 1.
- Animations keep playing while the game is paused and follow the time scale (they run on the frame's game time). The manual is updated (Timer, Game Flow, Win, Lose and Restart).
- Out of this slice: a key event in rules (so no key opens or closes a pause yet), real-time Waits, pause and scale tried in an exported game.

Run on the final state:

- `cargo fmt --all --check`: OK. `cargo clippy --workspace --all-targets --locked -- -D warnings`: clean. `cargo test --workspace --locked`: 325 passed, 0 failed (11 runtime tests in `time_tests`: the manual's short pause made with links works twice in a row, a key tapped during the pause is not played after it, the restart delay follows the time scale, a paused game stops game timers and keeps real-time ones at 30, 60 and 144 frames per second, what is asked with Pause still happens and what is asked while paused waits, Pause then Resume runs on, Pause, End Game and Studio's Pause each lifted by its own Resume, Restart lifts the pause and the scale, the scale slows and speeds game time only, never more than 4 steps a frame, a scale kept in range, a key released during the pause; the catalog and the commands tests know the Clock field and the three actions).
- `scripts/build-studio.sh test`: 119 passed, 0 failed.
- Studio self-test (release, final build): 142 of 142, at the first run.
- HECT: core-3d 1.0.0 (frozen, unchanged) 14 PASS, 15 NOT_IMPLEMENTED; fps-modern 0.1.0 (draft) 45 PASS, 21 NOT_IMPLEMENTED. A first run of both profiles had HECT-REN-001 FAIL with the screen locked (a black picture); both passed it once unlocked. New tests on the `time-pause` and `time-scale` fixtures: HECT-TIM-003 (a paused game stops game timers and Waits and keeps real-time ones, a real-time timer resumes it) and TIM-004 (a scale of 0.5 makes a 1 s game timer take 2 s; a scale of 4 with slow frames never runs more than 4 steps a frame). TIM-003 was shown to fail when real-time timers count at the fixed step and when the pause does not stop the steps; TIM-004 when the scale is not applied. The code was put back.
- HRGB: collect, check (0 problems) and render. D3-CORE-01 gets runtime and HECT evidence and stays PARTIAL: no key pauses the game yet. The export axis does not move.
- `mkdocs build --strict`: no warning. Manual: Timer, Game Flow and Win, Lose and Restart, in English and French.

## Lot L3, sixth slice (2026-12-04): key events in rules

Decisions in `docs/adr/0013-key-events.md`. Primitive P-LOGIC-ADAPTERS, input.

- Two rule events: Key Pressed (`input.pressed`) and Key Released (`input.released`). They name an action of the action map (move forward, back, left, right, jump, sprint, crouch, interact, pause), never a key, so the keyboard layout does not matter. The checker reports a missing or unknown action.
- A new action, Pause, on P. Only rules read it. Escape stays the key that gives the pointer back.
- An action goes down with the first of its keys and up with the last; a tap within one frame says Pressed then Released; a held key does not repeat; a lost keyboard releases what is held.
- Keys are read every frame, so they reach rules while the game is paused or ended. The field `while` chooses the state: `running` (default), `paused` or `always`, as it is at the start of the frame's rules. So two rules on one key pause and resume the game, without a variable. Nothing is said while Studio pauses or during the splash.
- What a rule asks of a behavior while the game is paused waits for Resume, as with links: five presses, five actions at Resume.
- Not visible in Studio: rules have no editor yet (L4), they are written in the scene file. The manual says so (Game Flow, Player Input).
- Out of this slice: Held and Is Action Down, mouse buttons, gamepads, editing the action map (P-INPUT, L6).

Run on the final state:

- `cargo fmt --all --check`: OK. `cargo clippy --workspace --all-targets --locked -- -D warnings`: clean. `cargo test --workspace --locked`: 334 passed, 0 failed (8 runtime tests in `key_event_tests`: one key pauses and resumes the game at 30, 60 and 144 frames per second, a held key is one press, an action goes down with its first key and up with its last, a tap within one frame says Pressed then Released, a lost keyboard releases held actions, the state of the game chooses which events fire, what keys ask during the pause happens at Resume, nothing is said while Studio pauses; every key action has keys; one `engine-core` test for the checker).
- `scripts/build-studio.sh test`: 119 passed, 0 failed. The CI of the fifth slice failed on a Swift test that still expected only End Game and Restart on Game Flow: in `test` mode the script did not relink the tests when the engine library changed, so they ran locally against an older engine and passed. The script now relinks them (shown by putting the old expectation back: it fails), and the test knows the three new actions.
- Studio self-test (release, final build): 142 of 142. Two runs on battery had the frame cost check fail (p95 5.15 and 5.68 ms for a limit of 4.17 ms); a run without the new key system did worse (7.32 ms), so the change is not the cause. On mains power: p95 1.28 ms.
- HECT: core-3d 1.0.0 (frozen, unchanged) 14 PASS, 15 NOT_IMPLEMENTED; fps-modern 0.1.0 (draft) 46 PASS, 21 NOT_IMPLEMENTED. New test on the `logic-keys` fixture: HECT-LOG-023 (two rules on P pause and resume the game; a third counts presses; a held key is one press). It was shown to fail when keys are not read while the game is paused. The code was put back.
- HRGB: collect, check (0 problems) and render. D3-CORE-01 gets runtime and HECT evidence and stays PARTIAL: no editor writes the key rules and the exported game is not tried. P-INPUT keeps remapping, Held, the mouse and gamepads.
- `mkdocs build --strict`: no warning. Manual: Game Flow and Player Input, in English and French.

## Lot L3, seventh slice (2026-12-04): real-time Waits

Decisions in `docs/adr/0014-real-time-waits.md`. Primitive P-TIME, second part.

- The Wait action of rules gets `clock`, with the words of the Timer: `game` (default, as before) or `real`. A real-time Wait counts every frame, on the clock of real-time timers: it goes on while the game is paused, ended or slowed down, and stops while Studio pauses and during the splash.
- So a rule can pause the game, wait a moment of real time and resume it, without a Timer object.
- The checker reports a clock that is neither; the runtime skips that rule and runs the others.
- Not visible in Studio: rules have no editor yet (L4).

Run on the final state:

- `cargo fmt --all --check`: OK. `cargo clippy --workspace --all-targets --locked -- -D warnings`: clean. `cargo test --workspace --locked`: 338 passed, 0 failed (4 new runtime tests in `time_tests`: a real-time Wait goes on while the game is paused while a game-time one holds, at 30, 60 and 144 frames per second; a real-time Wait resumes a paused game; it ignores the time scale and stops while Studio pauses; a Wait with an unknown clock skips its rule and the others run; the `engine-core` check of the clock).
- `scripts/build-studio.sh test`: 119 passed, 0 failed.
- Studio self-test (release, final build): 142 of 142. A first run had the frame cost check fail while the Mac was loaded by other work (load average 15); once the load fell, p95 1.41 ms.
- HECT: core-3d 1.0.0 (frozen, unchanged) 14 PASS, 15 NOT_IMPLEMENTED; fps-modern 0.1.0 (draft) 47 PASS, 21 NOT_IMPLEMENTED. New test on the `time-wait` fixture: HECT-TIM-005 (On Start pauses the game, waits 0.5 s of real time and resumes it; a game-time Wait of 0.3 s ends only after). It was shown to fail when real-time Waits count at the fixed step. The code was put back.
- HRGB: collect, check (0 problems) and render. D3-CORE-01 gets runtime and HECT evidence and stays PARTIAL: no editor writes rules and the exported game is not tried.
- `mkdocs build --strict`: no warning. The manual does not change: Waits are only in rules, which Studio cannot edit yet.

## Lot L3, eighth slice (2026-12-04): trigger filters and rules that run once

Decisions in `docs/adr/0015-trigger-filters-and-once.md`. Primitives P-LOGIC-ADAPTERS and P-TAGS.

- Trigger Enter and Exit take two optional filters: `affects` (anything, player or enemy, the words of the Kill Zone) and `tag`. Both must hold when both are given.
- The layer and the tags are those of the visitor when it entered, kept until it leaves: the Exit of a visitor destroyed or deactivated inside, or whose tag was removed inside, is filtered the same way.
- A rule takes `once`: once its actions have started, it never runs again in this game. A filter that does not match, a false condition or a run refused because the rule waits does not spend it. Each Spawner copy has its own; Restart gives it back. A rule with `once` has no link form.
- The checker reports a wrong `affects`, `tag` or `once`; the runtime skips that rule.
- Not visible in Studio: rules have no editor yet (L4). Out of this slice: a cooldown, named layers (P-LAYERS).

Run on the final state:

- `cargo fmt --all --check`: OK. `cargo clippy --workspace --all-targets --locked -- -D warnings`: clean. `cargo test --workspace --locked`: 345 passed, 0 failed (5 new runtime tests in `logic_adapter_tests`: filters by layer and tag at 30, 60 and 144 frames per second; an Exit filtered by what the visitor was when it entered, with its tag removed, destroyed or deactivated inside; a once rule runs on its first passing event only; Restart gives it back; a `once` that is neither on nor off skips its rule. One in `spawner_tests`: each copy has its own once rule. One in `engine-core`: the checks, and no link form for a once rule).
- `scripts/build-studio.sh test`: 119 passed, 0 failed.
- Studio self-test (release, final build): 142 of 142.
- HECT: core-3d 1.0.0 (frozen, unchanged) 14 PASS, 15 NOT_IMPLEMENTED; fps-modern 0.1.0 (draft) 48 PASS, 21 NOT_IMPLEMENTED. New test on the `logic-trigger-filters` fixture: HECT-LOG-024 (the player, on the player layer and tagged `hero`, walks through and back; only the matching rules run, the once rule on the first crossing). It was shown to fail when the layer filter always holds and when a once rule is never spent. The code was put back.
- HRGB: collect, check (0 problems) and render. D3-LEVEL-03 gets runtime and HECT evidence and stays PARTIAL: no cooldown, no rule editor.
- `mkdocs build --strict`: no warning. The manual does not change: Studio cannot edit rules yet.

## Next task

Lot L2 delivered on 2026-12-04, and the first eight slices of L3: logic sheets, their runtime, the first adapters, tags, game time, key events, real-time Waits and trigger filters (above). Next in lot L3 of `docs/hrgb/ROADMAP.md`: the rest of the adapters (property set, solid collisions) and the rest of the tags (counting the objects of a tag, Has Tag, a custom event sent to a tag). What follows is the task before the reset.


Empty 3D validated by the user on 2026-12-01. Phase 2 (`docs/PLAN.md`): game interface (P2a) done and tried by the user; end of game and restart (P2b) done and tried by the user; then INFERNO.
