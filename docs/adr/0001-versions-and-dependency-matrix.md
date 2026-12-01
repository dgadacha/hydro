# ADR 0001 — Versions and dependency matrix

Date: 2026-11-30. Status: accepted.

## Context

The specification requires stable Rust, full Bevy, egui, Rapier3D and QuickJS, with versions pinned after checking the compatibility matrix. It forbids competing versions of winit or glam.

## Decision

| Item | Pinned version | Role |
| --- | --- | --- |
| Rust | 1.100.1 (`rust-toolchain.toml`) | toolchain, with rustfmt and clippy |
| bevy | =0.20.1 | ECS, rendering, assets, window |
| bevy_egui | =0.43.1 (egui 0.36) | editor interface |
| bevy_rapier3d | =0.37.0 (rapier3d 0.36.1) | physics |
| rquickjs | =0.15.0 | JavaScript VM (QuickJS) |

`Cargo.lock` is committed. The workspace MSRV is 1.97.1, that of Bevy 0.20.1.

Bevy is compiled without its default features. The chosen list is `default_app`, `std`, `bevy_winit`, `multi_threaded`, `3d_bevy_render` and `scene`. It leaves out 2D, gamepad, audio and web backends until a milestone needs them. Every addition is made in the root `Cargo.toml`.

Added on 2026-12-01, for the game interface (UI Text, Crosshair): `bevy_ui`, `bevy_ui_render`, `bevy_text` and `default_font` (FiraMono, 18 KB, SIL OFL 1.1 license, ASCII only). The `ui` group is not used: it adds picking, widgets and the default platform. `bevy_ui` pulls in `bevy_sprite` and `bevy_ui_render` pulls in `bevy_sprite_render`. Until 2026-12-02 Studio's editing world turned all of these off. Since then it keeps them, to draw the interface over the scene as it looks when the game starts (`InterfaceDrawingPlugin` and `InterfacePreview` in `engine-runtime`, switch **View › Show Game Interface**); the cost was measured the same day (`docs/STATUS.md`).

egui is never added as a direct dependency: we go through the `bevy_egui::egui` re-export. The latest egui version (0.37) is not the one bevy_egui expects (0.36).

## Checks done

- Constraints read on crates.io: bevy_egui 0.43.1 requires the `bevy_*` crates at `^0.20.0`, bevy_rapier3d 0.37.0 requires `bevy ^0.20`.
- Actual graph resolution (`cargo tree -d`): a single compiled version of winit (0.30.13), glam, nalgebra (0.35.0), egui (0.36.2) and wgpu (30.0.2). The remaining duplicates are transitive and have no impact on our APIs (bitflags, hashbrown, objc2, syn).
- rquickjs-sys 0.15.0 ships pre-generated bindings for `aarch64-apple-darwin` and `x86_64-pc-windows-msvc`. The `bindgen` feature and libclang are therefore not needed. A C compiler is still required to compile QuickJS (clang on macOS, MSVC on Windows).
- The JS VM is tested on macOS ARM64: interrupting an infinite loop, memory limit, exceptions.

## Rejected alternative

Bevy 0.19.1 with bevy_egui 0.42.0 and bevy_rapier3d 0.36.0. This combination also resolves, but bevy_rapier3d 0.36.0 pins a pre-release of Rapier (`rapier3d =0.35.0-glamx0.2`, `parry3d 0.30.2-glamx0.2-b`). We prefer a stable physics version. This line remains the fallback if Bevy 0.20 causes a blocker on Windows.

## Consequences

- `transform-gizmo-bevy` 0.11.0 targets only Bevy 0.19. No third-party transform gizmo is available for Bevy 0.20 at this date. The M1 milestone gizmo will be written in `engine-editor` with `bevy_gizmos` and Bevy's picking, unless a compatible version comes out by then.
- Bevy 0.20 renames several APIs compared to previous versions (`WorldAssetRoot` to instantiate a glTF scene, `MessageWriter<AppExit>`, `shadow_maps_enabled`). APIs are read in the sources of the pinned version (`~/.cargo/registry/src`), never assumed.
- rquickjs's `Runtime` is not `Send` without the `parallel` feature. The VM lives on the main thread, as a `NonSend` resource. This is consistent with the sequential execution of callbacks required by the specification.
- QuickJS's memory limit has no effect with rquickjs's `rust-alloc` or `allocator` features. These features must not be enabled.
- The TypeScript transpiler (swc or oxc) is not chosen. It will be at milestone M2, with its own ADR.
