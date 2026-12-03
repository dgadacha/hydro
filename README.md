<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/brand/hydro-engine-on-dark.png">
    <img src="docs/assets/brand/hydro-engine-on-light.png" width="440" alt="Hydro Engine">
  </picture>
</p>

<p align="center">
  <strong>Create without friction.</strong><br>
  A 3D engine and its native macOS editor, Hydro Studio, by Deedoo Labs.
</p>

<p align="center">
  <a href="https://github.com/dgadacha/hydro/actions/workflows/ci.yml"><img src="https://github.com/dgadacha/hydro/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/macOS-14%2B%20·%20Apple%20Silicon-1C1C1E?labelColor=1C1C1E" alt="macOS 14 or later, Apple Silicon">
  <img src="https://img.shields.io/badge/license-MIT-38BDF8?labelColor=1C1C1E" alt="MIT License">
</p>

---

**From idea to playable in seconds.** Create a project, press Play, control a character: without writing a line of code.

Hydro Studio is a macOS app written in SwiftUI and AppKit. The engine, Hydro Engine, is written in Rust on Bevy and draws with Metal in the editor's viewport. Games are put together from generic behaviors, set up in the inspector.

<p align="center">
  <img src="docs/assets/first-person.png" width="640" alt="The First Person template, as the player sees it">
  <br>
  <sub>The First Person template, as the player sees it after pressing Play.</sub>
</p>

## Status

The project is in development. This table says what works today; what is actually verified is detailed in [`docs/STATUS.md`](docs/STATUS.md).

| | |
| --- | --- |
| **Editor** | Scene, hierarchy, inspector, gizmos, undo and redo, saving, `.glb` model import |
| **Play** | Play, Pause and Stop in the viewport; the game never touches the scene being edited |
| **Export** | Standalone macOS app, signed for this Mac |
| **Templates** | Empty 3D and First Person |
| **In progress** | Studio-first reset done on 2026-12-03. HECT, the conformance runner, is in place since 2026-12-04 ([`hect/`](hect/README.md)). Next: shared identity and assets, then Hydro Logic, linked prefabs and packages ([roadmap](docs/hrgb/ROADMAP.md)) |

## Getting started

You need macOS 14 or later on Apple Silicon, Xcode and [rustup](https://rustup.rs). The pinned Rust version installs itself.

```bash
scripts/build-studio.sh release
```

```bash
open "dist/Hydro Studio.app"
```

Then **New Project…**, template **First Person**, and **⌘R**. A click in the viewport captures the mouse; Escape releases it.

To learn how to build a game: [the manual](https://dgadacha.github.io/hydro/) ([source](docs/index.md)). The manual is also available in French.

| Action | Keys |
| --- | --- |
| Move | W A S D or the arrow keys (Z Q S D on a French keyboard) |
| Jump | Space |
| Sprint | Shift |
| Stop the game | ⌘. |

## Templates

A template is an ordinary project: no engine code knows a template by its name.

Templates are developed one at a time. Each one is validated by a real game built in Hydro Studio before moving on to the next. Since the Studio-first reset, the showcase games are rebuilt from scratch with Hydro Logic and prefabs. The strategy is in [`docs/PLAN.md`](docs/PLAN.md).

| Template | Status | Content |
| --- | --- | --- |
| Empty 3D | Available | A camera and a light |
| First Person | Available | A first person player in a test arena |
| Third Person | Coming Soon | A character followed by an orbit camera, set aside |
| Top Down | Coming Soon | A character seen from above, aiming at the pointer, set aside |
| Platformer | Coming Soon | |
| Isometric | Coming Soon | |

The format is described in [`templates/README.md`](templates/README.md).

## Native behaviors

Generic gameplay components, added with **Add Component** and set up in the inspector. Each one has its sheet.

| Behavior | Role |
| --- | --- |
| [First Person Controller](docs/behaviors/first-person-controller.md) | A complete first person character, set up by the Modern preset; Tactical, Arena, Realistic and Retro coming soon |
| [Character Motor](docs/behaviors/character-motor.md) | Moves a character: ground, slopes, steps, walls, jumps |
| [Player Input](docs/behaviors/player-input.md) | The player's keyboard drives the Character Motor |
| [First Person Camera](docs/behaviors/first-person-camera.md) | Camera at the eyes of a target, turned with the mouse |
| [Third Person Camera](docs/behaviors/third-person-camera.md) | Camera orbiting behind a target, avoiding walls |
| [Top Down Camera](docs/behaviors/top-down-camera.md) | Camera above a target, at a fixed angle |
| [Aim Controller](docs/behaviors/aim-controller.md) | Turns the object toward its movement, the camera or the pointer |
| [Score](docs/behaviors/score.md) | A whole number that counts: points, coins |
| [Timer](docs/behaviors/timer.md) | Counts game time and announces its end once |
| [Follow Target](docs/behaviors/follow-target.md) | Walks a character toward a target or the nearest player |
| [Interactable](docs/behaviors/interactable.md) | An object the player uses with E, or by walking into it |
| [Kill Zone](docs/behaviors/kill-zone.md) | A volume that sends a character back to its respawn point |
| [Checkpoint](docs/behaviors/checkpoint.md) | A respawn point, taken by walking into it |
| [Spawner](docs/behaviors/spawner.md) | Creates copies of a prefab around its object when asked: enemies, for example |
| [Animator](docs/behaviors/animator.md) | Plays the animations of a model: idle, walk, run, attack, hit, death |
| [Game Flow](docs/behaviors/game-flow.md) | Ends the game and restarts it, through links |
| [UI Text](docs/behaviors/ui-text.md) | Text on screen that can show a game value: score, time |
| [Crosshair](docs/behaviors/crosshair.md) | The aiming mark at the center of the screen |

## Architecture

```text
Hydro Studio.app
  SwiftUI            panels: navigator, inspector, assets
  AppKit             windows, menus, toolbar, Metal viewport
  EngineBridge       Swift wrapper of the C ABI
      engine-ffi         versioned C ABI, no panic crosses it
      engine-editor-api  scene document, commands, selection, gizmos, game world
      engine-runtime     fixed 60 Hz loop, physics, native behaviors
      engine-core        scene format, commands, component catalog
      Bevy / wgpu        Metal
```

The engine never depends on Swift. An exported game contains the runtime and the project files, nothing from Studio.

```text
crates/
  engine-core/         scene format, commands, history, component catalog
  engine-runtime/      fixed loop, physics, scene loading, native behaviors
  engine-editor-api/   editor session and game world (Play)
  engine-ffi/          C ABI for Studio (include/d2o_engine.h)
  engine-scripting/    JavaScript VM (QuickJS), not yet connected to objects
  player/              Hydro Runtime: the runtime without the editor, embedded in exported games
studio/macos/          Hydro Studio
  StudioKit/           design system, commands, projects, scene model
  EngineBridge/        Swift wrapper of the C ABI
templates/             templates of the New Project window
examples/basic-scene/  example scene
scripts/               Studio build, memory measurement
tools/                 generation of template scenes, brand visuals and test assets
```

## Tests

```bash
cargo test --workspace
```

Conformance (HECT, see [`hect/README.md`](hect/README.md)):

```bash
cargo build -p hect -p player && target/debug/hect --profile core-3d
```

```bash
scripts/build-studio.sh test
```

Studio also tests itself: it drives its real windows, plays the template with real keyboard and mouse events, exports a game and launches it. Leave the Mac idle during the run.

```bash
"dist/Hydro Studio.app/Contents/MacOS/HydroStudio" --project examples/basic-scene --self-test "$PWD/artifacts/studio-selftest.json"
```

## Documents

| Document | Content |
| --- | --- |
| [Manual](https://dgadacha.github.io/hydro/) ([`docs/wiki/`](docs/index.md)) | **The manual**: learn to use Hydro Studio. English and French. Rebuilt on every push (`mkdocs.yml`) |
| [`docs/STATUS.md`](docs/STATUS.md) | What has been verified, measurements, limits |
| [`docs/PLAN.md`](docs/PLAN.md) | Milestones and what remains to be done |
| [`docs/hrgb/ROADMAP.md`](docs/hrgb/ROADMAP.md) | Roadmap toward a game functionally equivalent to Doom 3, built from Studio |
| [`docs/hrgb/HYDRO_CAPABILITY_MATRIX.md`](docs/hrgb/HYDRO_CAPABILITY_MATRIX.md) | What Hydro can do, capability by capability, with its evidence (generated by `tools/hrgb.py`) |
| [`hect/README.md`](hect/README.md) | HECT, the conformance tests: how to run them, statuses, profiles, how to add a test |
| [`docs/STUDIO_FIRST_RESET.md`](docs/STUDIO_FIRST_RESET.md) | What the Studio-first reset removed and why |
| [`docs/specs/`](docs/specs) | Specifications: reset, HECT, Hydro Logic, prefabs, packages, HRGB |
| [`docs/adr/`](docs/adr) | Technical decisions |
| [`docs/NATIVE_BEHAVIORS.md`](docs/NATIVE_BEHAVIORS.md) | Specification of the native behaviors |
| [`docs/STUDIO_NATIVE_TEMPLATES.md`](docs/STUDIO_NATIVE_TEMPLATES.md) | Specification of the templates and showcase games |
| [`docs/STUDIO_MAC_FIRST_UI_UX.md`](docs/STUDIO_MAC_FIRST_UI_UX.md) | Specification of the editor, its interface and platforms |
| [`docs/REQUIREMENTS.md`](docs/REQUIREMENTS.md) | Initial engine requirements |
| [`docs/HYDRO_REBRANDING.md`](docs/HYDRO_REBRANDING.md) | The Hydro identity: names and logo |
| [`docs/HYDRO_STUDIO_COLOR_PALETTE.md`](docs/HYDRO_STUDIO_COLOR_PALETTE.md) | The colors of the Hydro Studio interface |
| [`docs/assets/brand/`](docs/assets/brand) | Logos, symbol and icon, generated by `tools/gen_brand.py` |

## License

The engine, the editor and the templates are free and open source, under the MIT License.

Hydro is the public name of the project: everything a game creator sees is called Hydro, down to component identifiers (`hydro.timer`). Its codename, D2O, remains in the internal code (crates, modules, the bridge between the engine and Studio).

<p align="center">
  <sub>Deedoo Labs</sub>
</p>
