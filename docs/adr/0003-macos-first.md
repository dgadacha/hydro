# ADR 0003 — macOS first

Date: 2026-11-30. Status: accepted. Decision of the project owner.

## Context

The specification requires Windows x64 and macOS ARM64 at parity, and forbids starting a milestone until the previous one is validated on both OSes. No Windows machine is available for development.

## Decision

The engine is developed and validated on macOS ARM64 first. A milestone is closed when it is validated on macOS. Windows validation no longer blocks progress.

For this repository, this decision replaces the blocking rule of sections 18 and 20 of the specification.

## What remains true

- The code stays portable: no macOS-specific API, paths handled in a portable way, a single rendering pipeline.
- CI keeps compiling and testing on Windows x64. A Windows failure is noted in `docs/STATUS.md` and fixed when it is simple, but it does not block a milestone.
- `docs/STATUS.md` keeps stating explicitly what has not been checked on Windows.

## Consequences

- The final criterion of the specification (section 21) is guaranteed only on Apple Silicon Macs until a Windows test campaign has taken place.
- Windows-specific topics (DX12 rendering, `.exe` export, signing) are grouped into a later campaign, to be planned when a machine is available.

## Update of 2026-11-30

`docs/STUDIO_MAC_FIRST_UI_UX.md` goes further: the MVP is the editor and the macOS ARM64 export only. Windows becomes a future target for the runtime, then for the editor. Windows CI stays in place as long as it costs nothing.

## Update of 2026-11-30 — Windows CI reduced and non-blocking

Decision of the user. The Windows job now only compiles the Rust code and runs its tests (`cargo test --workspace --locked`): no more format, clippy, release build or artifact; those stay on macOS. It is marked `continue-on-error`: a Windows failure shows on the job but no longer turns `main` red. Its only role is to make sure the runtime does not stop compiling on Windows without anyone noticing. A failure there still has to be read and fixed, without urgency.

