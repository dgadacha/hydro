> **Colors, 2026-12-01:** the interface palette is now described by [`HYDRO_STUDIO_COLOR_PALETTE.md`](HYDRO_STUDIO_COLOR_PALETTE.md). The interface follows the accent chosen in macOS (blue by default); glacier blue #38BDF8 and the other brand colors stay with the logo and the marketing materials.

> **Second clarification of 2026-12-01, which takes precedence over the first.** D2O remains only the internal codename and the name of the Git repository. The whole public API and every identifier exposed to game creators adopt Hydro: component identifiers (`hydro.health`), public namespaces, TypeScript SDK, events and actions, file extensions and formats, names of distributed executables and applications, template identifiers, documentation and examples. Strictly internal crates and modules keep their name when renaming them brings nothing. Old serialized identifiers are migrated automatically.

> **Clarification of 2026-12-01, which takes precedence over this document.** D2O remains the internal codename of the project; Hydro becomes only its public and commercial identity. The repository name, crates, packages, modules and namespaces, Git history and technical identifiers are kept. Only user-visible elements switch to Hydro (interface, application name, public documentation, logos, welcome screen), and the orange #FF6633 is replaced by glacier blue #38BDF8. No global replacement of D2O with Hydro in the code.

# Hydro — Rebranding of D2O

## 1. Goal

Rename D2O to **Hydro**, the brand of a native, lightweight, open source, Mac-first game engine developed by Deedoo Labs. The rebranding must not change the features, the performance, the MIT license or the architecture of the engine.

## 2. Official naming

| Old name | New name | Role |
|---|---|---|
| D2O | Hydro | Main brand |
| D2O Engine | Hydro Engine | Game engine |
| D2O Studio | Hydro Studio | Native editor |
| D2O Runtime | Hydro Runtime | Game execution |
| D2O SDK | Hydro SDK | Development API |
| D2O Store | Hydro Store | Marketplace for kits and assets |
| D2O Originals | Hydro Originals | Showcase games |
| D2O Docs | Hydro Docs | Documentation |
| D2O Hub (if present) | Hydro Hub | Project and version manager |

Public spelling: `Hydro`, not `HYDRO`, in running text. Technical identifiers use `hydro` according to the conventions of each language. Do not create future products just to rename them.

Proposed tagline: **Create without friction.**

## 3. Visual identity

### Mandatory change: orange → blue

D2O's historical orange is dropped as a brand color. Glacier blue becomes the official Hydro accent, across the whole editor and all communication materials.

| Token | Known old value | Proposed new value |
|---|---|---|
| Main accent | `#FF6633` | `#38BDF8` |
| Hover accent | To audit | `#7DD3FC` |
| Pressed accent | To audit | `#0EA5E9` |
| Accent in light theme | To audit | `#0369A1` |
| Subtle accent background (dark) | To audit | `#123447` |
| Subtle accent background (light) | To audit | `#E0F2FE` |
| Dark window | `#1C1C1E` | Unchanged |
| Dark panels | `#2C2C2E` | Unchanged |
| Dark controls | `#3A3A3C` | Unchanged |
| Dark separators | `#48484A` | Unchanged |
| Dark main text | `#F5F5F7` | Unchanged |

The secondary shades are proposals to validate visually. Use centralized semantic tokens, adapted to the light, dark and system themes. On a glacier blue button, prefer dark text if needed for contrast. Check WCAG AA contrast (4.5:1 for normal text, 3:1 for the relevant components and large text).

Replace the brand orange in primary buttons, selections, focus rings, active tabs, links, toggles, sliders, progress indicators, Play states, startup screens and other elements truly tied to the accent. Do not blindly replace semantic oranges (warnings, diagnostics), 3D axis colors, materials or assets of user projects. Keep the meaning of states and the readability of disabled controls.

### Logo and icon

The chosen symbol is the **H alone**, slanted, made of rounded geometric shapes joined by a fluid wave, with a cyan to electric blue gradient. Do not bring back a water drop, a cube or text in the symbol.

Use the latest approved visual as the reference. The logo source file must be provided to Claude Code separately; do not invent its path. Prepare a clean version without glow for small sizes and a monochrome version for technical uses. Keep the silhouette of the H. The macOS icon may use this H centered on a graphite rounded square, without text, with suitable optical margins. This variant is a proposal, not a newly approved logo.

Provide SVG if a real vector master is available or produced, high-resolution transparent PNG, light/dark variants and a macOS AppIcon with the sizes the project requires. Do not present an embedded PNG as a vector SVG.

### Art direction

Native macOS interface, minimalist and premium. Keep SF Pro through the system APIs, SF Symbols, and the existing visual hierarchy, spacing, shortcuts and ergonomics. The color change must not lead to a UX redesign.

## 4. Technical scope

Audit the repository before any change:

- Rust crate names, packages, modules, imports, Cargo workspace, binaries, build scripts and CI.
- Xcode targets, product names, Info.plist, macOS menus, window titles, About, welcome screen, templates, preferences, messages and logs.
- Rust/Swift FFI bridge, headers, exported symbols and linking scripts.
- TypeScript SDK: consider `@hydro/sdk` instead of `@d2o/sdk` if the latter really exists.
- Project and pack extensions: consider `.hydro` and `.hydropack` only after auditing the existing formats and validating the migration strategy.
- Documentation, README, examples, screenshots, brand assets, distribution metadata, installers and standalone export.

Do not perform a blind global replacement of `D2O`, `d2o` or the orange codes. Distinguish public branding, internal identifiers and compatibility contracts. Bundle identifiers, Team ID, entitlements, signatures, storage paths and persistent namespaces need particular care. Do not change the Team ID or the identifiers of user games.

## 5. Compatibility and migration

Priority: no existing project may be lost or made unusable.

- Keep reading old formats and extensions; introduce a versioned migration if needed.
- Preserve UUIDs, asset references, scenes, components, scripts and serialized data.
- Provide aliases or a compatibility layer for old SDK imports and public symbols if they are used.
- Identify historical preferences, caches and support folders before moving anything. Do not delete the original data.
- Test a copy of a D2O project before any real migration. A migration must be idempotent and recoverable.
- Keep useful historical mentions, licenses and third-party attributions.
- If renaming the bundle compromises updates or preferences, temporarily keep its historical technical identifier.

## 6. Execution plan

1. Read-only audit: inventory of occurrences, colors, assets and dependencies.
2. Presentation of the plan and the risks; validation by the project owner.
3. Centralization and replacement of color tokens, check of the themes.
4. Renaming of the visible branding and integration of the approved assets.
5. Technical renaming in consistent steps, with a build at each step.
6. Setup of the needed migrations and compatibility tests.
7. Update of the documentation, packaging and distribution workflows.
8. Final report: modified files, tests actually run, old references deliberately kept and remaining limitations.

## 7. Acceptance criteria

- Hydro Studio starts and displays the new identity.
- No historical orange accent remains in brand elements; semantic colors stay correct.
- The H is sharp in the Dock, the Finder and the application screens.
- The light/dark/system themes are readable and consistent.
- The Rust and macOS builds, existing tests and SDK pass when available.
- Old projects open without data loss; saving and reopening work.
- Project creation, templates, Play/Stop, undo/redo, asset import and standalone export keep working.
- No gameplay, physics, renderer or performance change is deliberately introduced.
- Public references to D2O are replaced, except history and documented compatibility.

## 8. Instruction to Claude Code

Read this document in full. Start by auditing the actual code of D2O Engine and D2O Studio. Present to me the branding occurrences, the color tokens, the affected files, the migration risks and your detailed plan. Wait for my approval before changing the repository. Do not assume the existence of files, APIs or components. Do not change the architecture or the features as part of the rebranding. Report missing assets and decisions that need my agreement.

## 9. Points to validate

The legal availability of Hydro, of domain names, of GitHub organizations and of package namespaces has not been checked. The proposed technical identifiers and formats must be checked against the actual repository. The icon variants and secondary shades need visual validation. This document specifies the rebranding; it is not proof of its implementation.
