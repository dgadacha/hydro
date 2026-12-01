# ADR 0004 — Native D2O Studio in SwiftUI/AppKit

Date: 2026-11-30. Status: accepted. Replaces the egui editor planned by the initial specification.

## Context

`docs/STUDIO_MAC_FIRST_UI_UX.md` now takes precedence for the editor, native integration, platforms and UI/UX. It asks for a SwiftUI/AppKit editor, a Rust engine that never depends on Swift, Bevy rendering on Metal, and a viewport spike before any interface work.

## Decision

```text
D2O Studio.app (studio/macos, Swift)
  SwiftUI            window, panels
  AppKit             MetalViewportView: NSView whose layer is a CAMetalLayer
  EngineBridge       EngineSession, Swift wrapper of the C ABI
      engine-ffi         C ABI, all the unsafe code of the bridge
      engine-editor-api  editor session, camera, viewport input
      engine-runtime     fixed loop, physics, scenes
      Bevy / wgpu        Metal
```

### Viewport integration: direct path, without winit

- Swift owns the view and its `CAMetalLayer`. Rust receives the `NSView` pointer and creates a `Window` entity with a `RawHandleWrapper`. wgpu uses the view's root layer as is, without a sublayer.
- `bevy_winit` is not in the `engine-ffi` graph. There is only one event loop, AppKit's.
- Studio calls `d2o_session_tick` from the view's `CADisplayLink`, on the main thread. The link follows the view's screen and stops when the view is not visible.
- Without winit, nobody announces windows to Bevy. The session writes `WindowCreated`, `WindowResized` and `WindowScaleFactorChanged` itself; otherwise the cameras do not know their target.
- Detaching removes the window entity, then runs two ticks: the render world releases the surface before Swift releases the view.
- No per-frame GPU-to-CPU readback. Screenshots exist only on request, for tests.

### Parallel rendering kept

Bevy's `PipelinedRenderingPlugin` stays active. Measured in release on an M3 Pro, viewport of 2346 × 1550 px at 120 Hz, cost of `tick` on the main thread:

| Mode | median | p95 |
| --- | --- | --- |
| rendering inside the tick (plugin disabled) | 3.3 ms | 5.9 ms |
| rendering on Bevy's thread (chosen) | 0.8 to 0.9 ms | 1.1 to 4.1 ms depending on the run |

Limit: `tick` waits for the render thread to return the previous frame before extracting the next one. These figures come from a scene of 8 objects. On a scene whose rendering exceeds the display interval, the main thread will wait. To be measured on `benchmarks/cubes-1000` before considering the UI thread question settled.

Surface creation stays on the main thread: Bevy sends that system there by itself on macOS.

### FFI contract

Written in `crates/engine-ffi/include/d2o_engine.h`, maintained by hand and checked by a Rust test (exported functions, status codes, version, struct sizes). `cbindgen` is not used: the header is about a hundred lines and the test is enough at this stage.

- Main thread only, checked on every call (`D2O_WRONG_THREAD`).
- Status codes and a readable message; no panic crosses the ABI. After a panic the session accepts only its destruction.
- Opaque handle, fixed-width types, copied UTF-8 strings.
- `D2O_ABI_VERSION` checked by Swift at open time.

The command, snapshot and delta protocol of section 3.2 does not exist yet. It comes with editing (M2), when there are commands to carry.

## Accepted deviations from the document

- **SwiftPM package instead of `D2OStudio.xcodeproj`.** `studio/macos/Package.swift` is built with `scripts/build-studio.sh`, which also assembles the `.app`. A hand-written Xcode project is fragile and `xcodegen` is not installed. The package opens in Xcode. To revisit if signing, resources or entitlements require it (M6 at the latest).
- **Swift 5 language mode** with the Swift 6.2 tools, so as not to mix strict concurrency into the spike. To raise in M1.
- **Reference tools**: Xcode 26.2, Swift 6.2.3, rustc 1.100.1.
- **macOS 14 minimum**, because of `NSView.displayLink(target:selector:)`. This is the document's assumption, now grounded in an API in use.
- **Physics runs in the editing viewport.** It serves as animation for the spike. Editing mode without simulation comes with Play/Stop (M3).

## Migration of the egui editor

`crates/engine-editor` (egui) stays in the repository as a comparison tool until Studio displays the scene hierarchy. It is no longer developed. It is removed, together with `bevy_egui`, at the end of M2 when Studio can create and reopen a scene. `player` remains the exported runtime: it keeps winit and its own window.

## Open risks

- Memory footprint of 680 to 830 MiB with a Retina viewport, for a budget of 300 MB. See `docs/STATUS.md`.
- Opening a project is synchronous on the main thread.
- A window hidden by other windows is not drawn (wgpu behavior). This is intended for energy, but a screenshot requested at that moment is black.

## Update of 2026-11-30 — M1 shell

- **AppKit life cycle.** The application starts with `NSApplication` and a delegate (`App/main.swift`), without a SwiftUI scene. AppKit owns the windows, the menu bar, the toolbar and the split views; SwiftUI draws the content of the panels. Reason: the menus are built from the command registry, which the SwiftUI life cycle would rewrite, and `NSSplitViewController` gives sizes that are readable and restorable per project.
- **Stable viewport.** Hiding a panel collapses a split view item. The Metal view lives as long as the project window; the self-test checks that no surface is recreated.
- **Single command registry** (`StudioKit/Commands`). Menus, toolbar, palette and shortcuts run the same command, with the same enabling condition. Only what works is listed there.
- **`StudioKit`**, a target testable without a window or engine: design system, commands, projects, recents, layout, scene model.
- **ABI version 2.** `d2o_scene_snapshot_json` returns the engine's scene document (same shapes as the files) and `D2OStats.scene_revision` says when to read it again. Studio reads it at open time, then only if the revision changes. This is the "initial snapshot" of section 3.2; commands and deltas remain for M2.
- **Presentation without vertical sync** (`PresentMode::AutoNoVsync`). The view's display link already paces the frames. With sync, `tick` waited for the render thread, which waited for the screen.
- **Editor shadows at 1024** instead of 2048, for memory. The player keeps the default value.
- **Swift 6 language mode**: the deviation noted above is lifted.
- **Studio settings in `UserDefaults`** (recents, layout per project, appearance). The project folder contains no editor state.
- **Numbers with a decimal point** whatever the Mac's region, as in scene files.
- The "synchronous opening" and "680 to 830 MiB" risks are replaced by the measurements in `docs/STATUS.md`: opening in 40 to 50 ms, footprint of 343 to 349 MB.
