# D2O Studio — Mac-first UI/UX & native architecture

> Normative specification for Claude Code — complement to `MVP_Moteur_3D_Project_Island.md`.
> Vision: if Apple had designed an independent game engine.

## 1. Priority and scope

This document takes precedence over the initial requirements document for the name, the editor, native integration, the platform roadmap and the UI/UX criteria. The gameplay requirements of Project Island and the generic engine systems still apply.

- Brand: D2O Engine; editor: D2O Studio; runtime: D2O Runtime; studio: Deedoo Labs.
- Tagline: Designed for Mac. Built for games.
- MVP: editor and game export for macOS ARM64, native Apple Silicon. Windows is a future target for the runtime, then for the editor, not a blocking criterion of the Mac MVP.
- Stylized 3D only; 2D game interfaces included. No full 2D engine in the MVP.
- English interface at launch, localizable strings, offline operation, no mandatory account.
- No WebView, no Electron, no egui for the final Studio interface. A temporary technical prototype is not a shipped product.
- Do not copy Apple logos or proprietary resources. Use the system APIs and macOS conventions.

## 2. Product philosophy

D2O must evoke Final Cut Pro for the organization of space, Xcode for the inspector, Logic Pro for professional density and Freeform for direct manipulation. These references are principles, not interfaces to reproduce pixel for pixel.

1. Clarity: readable hierarchy, explicit labels, visible state.
2. Simplicity: common tasks require neither a terminal nor technical configuration.
3. Focus: the viewport is the main content, the chrome fades away.
4. Performance: no blocking animation, no heavy work on the UI thread.
5. Consistency: the same conventions for selection, validation, menus and shortcuts everywhere.
6. Progressive disclosure: essential properties visible; advanced options collapsed.
7. Trust: every destructive operation can be undone or is confirmed; no silent change.

UX goal: from an empty project, create a ground, a controllable character and a camera, run and then save a scene in less than ten minutes after installation. Test with users who do not know D2O.

## 3. Native architecture

```text
D2O Studio.app
  SwiftUI — navigation, inspector, library, settings
  AppKit — NSWindow, menus, drag/drop, focus, viewport NSView
  EngineBridge — Swift wrappers + C ABI
      Rust engine-editor-api — commands, snapshots, events
      Rust engine-runtime — Bevy ECS, assets, physics, audio, scripts
      Bevy renderer / wgpu — Metal on Mac
```

The engine never depends on Swift, AppKit or SwiftUI. The exported runtime uses its own native window through the Rust platform layer and does not contain Studio. Reuse Bevy for rendering in the MVP; do not develop a custom Metal renderer.

### 3.1 Repository organization

```text
D2O/
  Cargo.toml
  crates/
    engine-core/
    engine-runtime/
    engine-editor-api/
    engine-ffi/
    engine-platform/
    engine-scripting/
  studio/macos/
    D2OStudio.xcodeproj/
    App/
    DesignSystem/
    Workspace/
    Viewport/
    Inspector/
    SceneNavigator/
    AssetBrowser/
    EngineBridge/
    Tests/
  examples/project-island/
  benchmarks/
  scripts/
  docs/
```

Adapt the existing crates rather than duplicating their responsibilities. Pin the versions of Rust, Bevy, transitive wgpu, Rapier, the QuickJS bindings and the reference Xcode version. Document the minimum macOS version after validating the APIs and dependencies (macOS 14+ is an initial assumption, not a promise).

### 3.2 FFI contract

- Stable, versioned C ABI, opaque handles, fixed-width types, stable object identifiers; never an ECS pointer exposed to Swift.
- Generate a C header through cbindgen or maintain a tested header. Wrap all unsafe handling in engine-ffi.
- Explicitly define ownership and lifetime of buffers, UTF-8 encoding, release functions and error codes. No Rust panic crosses the ABI.
- Structured, batched commands; initial snapshots, then versioned deltas; no reading of every component on every SwiftUI frame.
- Editing commands are applied at a safe boundary of the ECS world. UI notifications are delivered on the MainActor. Do not call SwiftUI from a render thread.
- Examples of contracts to implement and test: create/destroy session, attach/detach viewport, resize, submit commands, poll events, read snapshot, play/pause/stop, save/load.
- The command protocol includes transaction ID, scene revision, object UUID and an explicit result. Ignore or reconcile stale responses.
- Long operations return a job ID with progress, cancellation if possible, and diagnostics.

### 3.3 Mandatory viewport spike before anything else

Test an NSView hosting a wgpu-compatible Metal surface, through a Bevy integration supported by the chosen version. CAMetalLayer and raw-window-handle are leads, not a guarantee of direct integration. The main thread owns AppKit; respect the constraints on surface creation, handle lifetime, resize and the event loop. Do not start two competing winit/AppKit loops.

Validate: lit cube, animation, continuous resizing, Retina and screen changes, mouse/trackpad input, focus, minimization, full screen, close/reopen, repeated Play/Stop, no leaks. No GPU→CPU readback per frame. If direct integration fails, test GPU-side shared offscreen rendering or an adaptation of the window layer; measure the latency and document the trade-off before going further. Do not announce a successful integration without a real test.

## 4. Design system

### 4.1 Colors

Prefer system semantic colors for native controls, contrast and light/dark modes. The values below are references for custom surfaces, not forced replacements for every AppKit color.

> Since 2026-12-01, the color reference is [`HYDRO_STUDIO_COLOR_PALETTE.md`](HYDRO_STUDIO_COLOR_PALETTE.md). Studio uses macOS semantic colors (window background, labels, separators, accent chosen by the user), centralized in `studio/macos/StudioKit/DesignSystem/Tokens.swift`. The table of fixed values that used to be here (background #1C1C1E, accent #FF6633…) is no longer used.

Accent: the one the user chose in macOS, blue by default; the application does not declare another one (it replaced the orange #FF6633 and then, briefly, glacier blue). Reserved for selection, focus, active tools and primary actions. Glacier blue and the other Hydro brand colors stay with the logo and the marketing materials. Errors, successes and warnings use semantic colors + icon + text. Do not use color alone. Check text contrast, in particular on selected rows: use the macOS selection color, darker than the accent, rather than the accent itself.

### 4.2 Typography and icons

SF Pro through system fonts, never redistributed font files. System SF Mono for logs and code. Sizes in points: body 13, secondary 11–12, panel titles 12 semibold, section title 13–14, welcome 24–28. Tabular figures for coordinates and metrics. SF Symbols through the system API on macOS, with accessible labels; plan an icon abstraction for Windows. Icons 16–20 pt, no emoji in the professional interface.

### 4.3 Geometry and motion

Grid 4/8/12/16/24 pt. Compact controls 24–28 pt, navigation rows 24–28 pt, toolbar 44–52 pt depending on the native API. Custom radius 6–8 pt for controls, 10–12 pt for popovers; do not turn every panel into a floating card. Thin separators, shadows reserved for overlapping surfaces. Animations 120–200 ms, respecting Reduce Motion and Reduce Transparency. No blur on every panel, and no costly glass effects in the viewport.

### 4.4 Reusable components

Create testable SwiftUI components: PropertyRow, NumericField, Vector3Field, AssetPicker, ComponentSection, SearchField, EmptyState, StatusIndicator, ToolbarAction, InspectorHeader, AssetThumbnail, DiagnosticRow. Use native controls when they meet the need. Each component covers normal, hover, focus, selected, disabled, invalid, mixed values and loading where relevant. No decorative button without an action.

## 5. Main workspace

```text
┌────────────────── Native toolbar / project title ─────────────────────┐
│ Scene navigator │               Viewport               │ Inspector    │
│                 │                                      │              │
│                 │                                      │              │
│                 ├──────────────────────────────────────┤              │
│                 │ Assets / Console                     │              │
└─────────────────┴──────────────────────────────────────┴──────────────┘
```

Reference window 1440×900 points, initial minimum 1024×640. Navigator 220 pt (min 170), inspector 300 pt (min 250), bottom drawer 200 pt (min 120). Resizable and hideable panels, state restored per project. Use native split views or an AppKit equivalent if needed. In a small window, allow hiding panels; do not crush the viewport. No fixed pixel layout.

Toolbar: project/scene title, save state, Play/Pause/Stop controls, panel visibility tools, export. Native File, Edit, View, Object, Scene, Run, Window, Help menus. Actions share the same command registry and the same enabling conditions.

## 6. Welcome and project lifecycle

Welcome window: sober D2O logo, New Project, Open Project, recent list with name, path and date. MVP templates: Empty 3D, Third Person, Project Island (independent copy of the model). Creation: name, folder through the native dialog, template, path validation, real progress. No mandatory download. If the folder exists, never overwrite it silently.

Open: check manifest and version, offer migration with a backup, show an actionable error if the project is corrupted. Recent projects must not fail if an external disk is missing. Handle closing with unsaved changes, recovery autosave and restoration after a crash. Autosave does not silently replace the canonical file.

## 7. Scene Navigator

Hierarchical tree with icons based on components, single/multiple selection, search, collapsible groups, visibility and editor lock. Double-click renames or centers, depending on an explicit target; Return renames, Delete deletes through an undoable command. Drag/drop reorders and reparents; prevent cycles, keep the world transform by default. Context menu: Create Child, Rename, Duplicate, Delete, Focus, Create Prefab. Adding offers Empty, primitives, Camera, Light and prefab. Selection synchronized with the viewport and the inspector. Virtualize long lists and do not rebuild the whole tree on every tick.

## 8. 3D Viewport

Native Metal surface, discreet floating tools: Select, Move, Rotate, Scale, Local/World, Snap, Perspective/Orthographic, grid and gizmo display. Gizmos with X axis red, Y green, Z blue, labels and comfortable hit-test areas. Picking through raycast or a validated GPU method. One gizmo drag = one undo transaction, not one entry per frame. Escape cancels the drag. Support for multiple selection, focus on bounds, configurable snapping.

Navigation: orbit around the pivot, pan, zoom, fly mode with mouse + WASD. Trackpad: pinch zoom, scroll/pan depending on preference, gestures that do not conflict with the system. Do not capture the keyboard outside the viewport. Offer sensitivity and inversion settings. Rendering adapted to backingScaleFactor; do not assume 1 point = 1 pixel. Render resolution adjustable independently of UI sharpness. Optional overlay with measured FPS, CPU/GPU frame time, triangles and draw calls, no fake figures.

## 9. Inspector

Header: name, type, active state, UUID available in Advanced. Collapsible sections Transform, Mesh Renderer, Material, Collider, Rigid Body, Character Controller, Camera, Light, Script, Audio depending on the components present. Transform shows position, rotation in degrees and scale; internal quaternion storage if appropriate. Numeric fields editable with the keyboard, drag to adjust, finite-value validation, explicit units, reset per property. No arbitrary clamping of coordinates. Mixed fields in multiple selection are identified and edited in bulk.

Add Component opens a searchable popover, with Rendering, Physics, Gameplay, Audio, Scripting categories. Describe the component and its dependencies; add safe dependencies automatically or ask for confirmation. Prevent invalid combinations. Section menu: Reset, Copy, Paste, Remove. Compatible public properties of scripts appear automatically through versioned metadata. Script errors do not erase existing values.

## 10. Assets and Console

Assets: folder tree, grid/list, search, filters, sorting, thumbnail size. Import through the Finder or the system dialog: GLB/glTF, PNG/JPEG, chosen audio formats, TS. Copy into the project according to an explicit policy, handle conflicts and dependencies, preserve UUIDs when moving. Thumbnails generated asynchronously, bounded cache, placeholder while waiting. Space previews the selected asset; use Quick Look for supported formats, D2O preview for models and materials. Dragging a model to the viewport creates an instance; dragging a material onto an object applies an undoable command.

Console: Info/Warning/Error levels, filters, search, counter, Clear, Copy, collapsible details, link to the script/object if available. Group repetitions, limit the buffer and never block the engine because of logs. Distinguish import, script, runtime and export diagnostics.

## 11. Play Mode and export

Play creates a separate runtime world from a snapshot of the edited scene. Pause freezes the simulation but allows inspection; Stop destroys the test world and restores the editing scene intact. Runtime changes are lost by default; no Apply Changes in the MVP. Visible Play indicator, consistent shortcuts, focus/mouse capture handling, Escape releases the pointer. On a script error, diagnostics without scene corruption.

Export: native sheet with name, folder, Debug/Release configuration, included scenes, resolution and window settings. MVP: standalone macOS ARM64 .app, then DMG for distribution if needed. Build/assemble only the needed runtime and assets. Show real progress and errors, Reveal in Finder button after success. Test the exported game outside Studio and outside the source folder. Developer ID signing and notarization require the appropriate Apple certificates and access; do not fake their success. Windows later: x64 runtime tested on a real Windows machine, with no AppKit dependency.

## 12. Command Palette and shortcuts

⌘K palette inspired by Spotlight: fuzzy search, Actions/Objects/Assets categories, keyboard-driven results, shortcuts displayed, empty state, Escape closes. Index in the background, limit results, respect permissions and context. A destructive command is never run without the same safeguard as the matching menu.

| Action | Shortcut |
|---|---|
| Save | ⌘S |
| Undo / Redo | ⌘Z / ⌘⇧Z |
| Duplicate | ⌘D |
| Play | ⌘R |
| Stop | ⌘. |
| Palette | ⌘K |
| Focus selection | F (viewport) |
| Move / Rotate / Scale | W / E / R (viewport outside fly mode) |
| Preview asset | Space (Assets) |
| Cancel interaction | Esc |

Do not intercept text editing shortcuts. Respect the system menu, Tab navigation, VoiceOver, Full Keyboard Access. Gestures and shortcuts are documented and can be remapped later.

## 13. State, commands and persistence

Rust is the source of truth for scene data; Swift maintains a presentation model. Keep selection, layout, preferences and history separate from game data. All mutations go through validated commands: CreateObject, DeleteObject, Reparent, SetProperty, AddComponent, RemoveComponent, AssignAsset. Transactional history, redo invalidated after a new change, bounded memory budget. Atomic save (temporary file, then replacement), tested schema migrations, stable UUIDs. Studio preferences use native storage; the project format stays portable, with relative paths and normalized separators. Test Unicode paths, spaces, case and missing files.

## 14. Performance and energy

Initial targets to measure on a MacBook Pro M3 Pro, Release build, with OS version and resolution documented. Do not promise these results before benchmarking.

| Indicator | Initial target |
|---|---|
| Editor cold start | < 2 s excluding first shader compilation |
| RAM empty scene | < 300 MB, to reassess depending on Bevy |
| Studio size | < 100 MB excluding templates/assets |
| Empty runtime | < 30 MB excluding assets, ambitious target |
| Project Island | Stable 60 FPS at 1080p, 120 FPS stretch goal |
| Play Mode | < 1 s on a warm reference scene |
| UI interaction | visual response < 100 ms for simple commands |

Measure p50/p95/p99 frame time, resident memory, CPU/GPU time, energy and load times. Instruments (Time Profiler, Allocations, Metal System Trace), Swift signposts, Rust tracing. Use Bevy instancing/culling, avoid texture copies, batch FFI, bounded thumbnail cache. On-demand rendering while editing is idle if possible, reduced rate when the window is hidden; Play respects a configurable FPS limit. Do not add complexity (custom renderer, streaming, advanced occlusion) without profiling that shows the need. Test native Retina and reduced render scale separately.

## 15. Accessibility and robustness

VoiceOver: names, values, actions and state of controls; keyboard alternative for common scene operations. Visible focus, checked contrast, Light/Dark/System modes, Increase Contrast, Reduce Motion. No critical state shown by color alone. Tests at different window sizes, external display, trackpad and mouse. Handle missing files, invalid imports, failing scripts, unavailable GPU and interrupted export. Errors state the cause and the next action. No deliberate crash on invalid user input.

## 16. Project Island as the UX showcase

The game from the initial requirements document remains the official demo: stylized island, TPS exploration, combat, shrines and temple. Start with a playable graybox before polish. The template must open in Studio like any project, with no special engine logic. All objects, materials, scripts and scenes are editable. Provide original assets or documented compatible licenses.

Demo walkthrough: open Project Island, select Player, change Move Speed, run, stop, add a collectible from Assets, change a material, save, export the .app and launch it outside Studio. The game must show ease of creation as much as rendering. Prepare a real recording of this walkthrough, not a mockup presented as working software.

## 17. Roadmap and exit criteria

- M0 — Native spike: SwiftUI/AppKit + Rust FFI + Bevy/Metal viewport, cube, resize, input, clean shutdown. Gate: tests on real Apple Silicon.
- M1 — Studio shell: welcome, menus, panels, themes, preferences, design system, command palette. Gate: keyboard navigation and resize without clipping.
- M2 — Editing: hierarchy, picking, gizmos, inspector, undo/redo, save and import. Gate: create and reopen a scene without loss.
- M3 — Gameplay: generic components, Rapier, validated TS/QuickJS scripting, Play/Pause/Stop. Gate: playable scene and editing world intact after Stop.
- M4 — Island graybox: complete playable loop, no private game-specific API. Gate: playthrough from start to finish.
- M5 — Polish: stylized rendering, assets, accessibility, performance, diagnostics. Gate: reproducible benchmarks and UX tests.
- M6 — Distribution: Studio.app, standalone game export, documentation, signing/notarization if access is available. Gate: launch on another compatible Mac.

Out of MVP: Windows Studio, unvalidated Windows export, 2D gameplay, multiplayer, marketplace, AI, visual scripting, mesh editor, proprietary renderer. Keep interfaces portable without prematurely implementing future platforms.

## 18. Mandatory instructions to Claude Code

Read both documents and inspect the repository before any change. Produce an ADR for the transition from egui to SwiftUI/AppKit and Mac-first. Do not remove existing working systems without a migration plan. Start with M0, check the exact compatibility of the dependencies, build and test. Each milestone must deliver a real, reproducible result. Do not create fake screens or empty APIs to claim a feature. Document blockers, trade-offs, build commands and measurements. Do not declare Windows compatibility without a Windows test. Do not declare a rendering or a native interface validated without a real macOS run. Absolute priority: simplicity, fluidity, reliability and Studio/runtime separation.
