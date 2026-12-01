# Hydro Studio — macOS Palette & Design System

**Internal project:** D2O · **Public brand:** Hydro · **Studio:** Deedoo Labs

## 1. Art direction

Create a native macOS game editor that is sober, compact and professional. It takes inspiration from Final Cut Pro, Xcode and Logic Pro, without suggesting any affiliation with Apple. This specification replaces the former orange accent `#FF6633` and the proposed glacier accent `#38BDF8` for the interface. The existing blue H logo stays unchanged.

## 2. Reference palette

The following values are design references. They are not guaranteed values of the system colors on every macOS version. Prefer native dynamic semantic colors.

| Token | Dark | Light | Usage |
|---|---|---|---|
| window.background | `#1C1C1E` | `#F2F2F7` | Main background |
| panel.background | `#2C2C2E` | `#FFFFFF` | Hierarchy, inspector, assets |
| control.background | `#3A3A3C` | `#E5E5EA` | Fields and controls |
| separator | `#48484A` | `#D1D1D6` | Separators |
| text.primary | `#F5F5F7` | `#1D1D1F` | Main text |
| text.secondary | `#98989D` | `#6E6E73` | Secondary labels |
| accent | `#0A84FF` | `#007AFF` | Default blue accent |

Blue must stay occasional: active selection, focus, active tools and primary actions. Prefer the native hover, pressed, disabled and selected states over arbitrary colors. Respect text contrast on selected backgrounds; do not assume white always has enough contrast on blue.

## 3. Branding separate from the interface

| Color | Hex |
|---|---|
| Hydro Cyan | `#00E5FF` |
| Hydro Sky | `#0EA5E9` |
| Hydro Deep | `#007AFF` |
| Hydro Glacier | `#38BDF8` |

These shades form the proposed brand palette, not an exact sampling of the logo pixels. Reserve gradients for the logo and marketing materials. Do not redraw the approved H.

## 4. Functional colors

Use dynamic system colors for success (green), warning (yellow/orange), error (red) and information (blue). Dark references: success `#30D158`, warning `#FFD60A`, error `#FF453A`, information `#64D2FF`. Never mechanically replace every orange: preserve warnings, materials, textures, scene colors and the X/Y/Z gizmo conventions (red/green/blue). Pair each status with an icon or text.

## 5. SwiftUI / AppKit implementation

| Usage | Recommended API |
|---|---|
| Accent | `Color.accentColor`, `NSColor.controlAccentColor` |
| Text | `Color.primary`, `Color.secondary`, `NSColor.labelColor`, `NSColor.secondaryLabelColor` |
| Window background | `NSColor.windowBackgroundColor` |
| Separator | `NSColor.separatorColor` |
| Selection | Native controls, AppKit semantic selection colors |
| Font | `.system(size: 13)` |
| Icons | `Image(systemName:)` |
| Toolbar | `NSToolbar` or native SwiftUI toolbar |
| Panels | `NSSplitViewController` or native split views |
| Materials | `NSVisualEffectView` where relevant |

Centralize the tokens in a theme module that fits the existing architecture. Avoid hex values scattered across views. Use system colors to follow the appearance and, where relevant, the accent chosen by the user. The blue given here is the brand reference and the intended default, not an obligation to override system preferences. Provide System / Light / Dark, with System proposed as the default. Do not freeze dynamic color resolution at startup. For Rust/wgpu overlays, pass the resolved tokens when the appearance changes, without changing the colors of exported games.

## 6. Visual rules

- SF Pro through the system APIs; numeric values in tabular figures or the system monospace font.
- Standard text 13 pt; labels 11–12 pt; section titles 13 pt semibold.
- Spacing 4, 8, 12, 16, 24 pt; corner radius 6–8 pt for custom controls if needed.
- Subtle animations of 120–200 ms, respecting reduced motion.
- Compact panels, thin separators, native toolbar, native context menus.
- No neon, button gradients, excessive decorative shadows, large web-style buttons or widespread transparency.
- Let native components handle macOS visual changes, including Liquid Glass on compatible versions, without forcing custom effects.

## 7. Migration plan for Claude Code

1. Audit colors, asset catalogs, SwiftUI/AppKit styles, viewport overlays and startup screens.
2. Identify uses of the former orange and of glacier blue; tell branding, UI accent and functional colors apart.
3. Present the affected files, the proposed tokens and the plan before changing the code; wait for approval.
4. Centralize colors and migrate controls to native APIs where possible.
5. Apply the theme to windows, toolbar, hierarchy, inspector, assets, console, preferences, dialogs, templates and selection overlays.
6. Keep the H logo, the `d2o` Git repository, the features, the architecture and the performance. Do not change user scenes or assets.

## 8. Validation criteria

- No leftover historical orange accent in the interface, except intentional functional uses.
- Consistent blue and neutrals in light and dark mode.
- System appearance changes without a restart, if the affected views support it.
- Readable keyboard focus, hover, pressed, active/inactive selection and disabled states.
- Check accessibility settings (increased contrast, reduced transparency and reduced motion), as well as system accents.
- Check Retina, viewport, Play Mode and export: no unintended visual change to games.
- Compare before/after screenshots and report differences, limitations and decisions taken.

## 9. Expected result

Hydro Studio must feel like a real professional native macOS tool: a mostly neutral interface, a discreet blue accent and familiar controls. The logo keeps an identity of its own for Hydro. This specification requires no functional change.
