# Components and the Inspector

[Home](../../index.md) › Building a Scene

An object does nothing on its own. Its **components** say what it is (visible, solid, a camera) and what it does (walk, shoot, count points). You set them up in the **inspector**, on the right.

## Add a Component

**Add Component**, at the bottom of the inspector, opens the list of components, sorted by category. Type a word to search: the name, or a related word ("coin" finds Collectible, "hud" finds UI Text).

- An object can have only one of each component.
- Some components need others: those are added with them. A Rigid Body adds a Collider if there is none.
- Some components do not go together: Studio refuses and says why. An object cannot be driven both by the player (Player Input) and by the computer (Follow Target).

## Set Up a Component

Each component is a block. Click its title to collapse or expand it.

- **Numbers**: type the value, then press Return or move to the next field. The unit is shown on the right (m, s, °). A rejected value puts a red outline around the field; hover over it to see why.
- **Colors**: a click on the swatch opens the macOS color picker. You can also type a hex code in the field next to it, such as `#5A2A22` (or `#5A2A2280` with opacity, when the color has one), then press Return. `#F80` is short for `#FF8800`.
- **Choices**: a menu. An option marked "Coming Soon" is visible but cannot be chosen yet.
- **Objects**: a click opens a window with a search field, **None**, then the objects of the scene with their groups, as in the object list. Type part of a name, a group or a behavior to find one. An object deleted since then is shown as "Missing object", with a warning triangle.
- **Help**: hover over the name of a setting to read what it is for.

A grayed-out setting has no effect in the current situation (for example, the color of a 3D model, which keeps its own materials). It keeps its value for later.

Large components arrange their settings in **sections** (Movement, Jump & Gravity, Camera…). The first one is open, the others are collapsed.

Some components show **calculated values**, which are read-only: for example, the height and duration of a jump, calculated from the jump speed and gravity.

## Turn On, Turn Off, Reset, Remove

- A behavior's checkbox turns it off without losing its settings: it is left out of the game.
- A component's **⋯** menu offers **Reset to Defaults** (go back to the starting values) and **Remove Component**. The Transform cannot be removed.
- A component with **presets** (the First Person Controller) also offers **Reset to** the starting preset.

## During Play

Settings are locked while the game runs: you edit the scene, not the game in progress. At the top of each block, the inspector shows the game's **live values**: current health, ammo, a Timer's time, the text shown by a UI Text…

## Events

A behavior that announces things (Health announces On Damaged, On Healed, On Died) has an **Events** section. This is where you create **links**: see [Links: When This Happens, Do That](../gameplay/links.md).

## The Full List

See the [Component Reference](../reference/components.md).
