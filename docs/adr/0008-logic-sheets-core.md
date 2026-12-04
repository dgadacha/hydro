# ADR 0008 — Logic sheets: format, operations and checks

Date: 2026-12-04. Status: accepted. First slice of lot L3 (primitive P-LOGIC-CORE), after `docs/specs/HYDRO_LOGIC.md` §4 to §6.

## Context

Links (`Bindings`, ADR 0006) are one event to one action, with number parameters. They cannot say "only if unlocked", keep a value, or compute one. Hydro Logic replaces them with rules: an event, conditions, then an ordered list of actions, on typed variables.

What exists and is kept:

- Components are raw JSON in an object's `components` table, checked by `validate_component`. A shape error refuses the file; a link that points at nothing is kept and reported (`bindings::problems`).
- The catalog declares every event and action of the built-in behaviors, with typed parameters (`catalog::parameter_type`, ADR 0007).
- `ValueType` (ADR 0007) is the one set of value types.
- Prefab code remaps every string equal to a copied object's ID (`copies_with_ids`) and empties strings equal to an outside object's ID (`PrefabFile::from_scene`).

This slice is the format and its checks only. Running rules (dispatch, Wait, re-entry, limits) is the next slice; editing them in Studio is lot L4.

## Decision

### Where a sheet lives

- A sheet is the data of a `Logic` component on an object: the object's own rules. The same schema will be used by `.logic.json` assets (reusable behaviors, lot L5).
- `Logic` is checked by `validate_component` but is not in the catalog yet: the catalog drives the inspector, and an inspector entry would show something no one can edit. It joins the catalog with the rule editor (L4).

### Format

```json
{
  "schemaVersion": 1,
  "variables": [
    {"id": "…uuid…", "name": "Unlocked", "type": "bool", "default": false}
  ],
  "rules": [
    {
      "id": "…uuid…",
      "enabled": true,
      "when": {"op": "component.event", "source": "self", "component": "Interactable", "event": "interacted"},
      "if": {"op": "compare", "left": {"variable": "…uuid…"}, "operator": "eq", "right": {"value": true}},
      "do": [
        {"op": "component.action", "target": "…object uuid…", "component": "Score", "action": "add",
         "parameters": {"amount": {"value": 1}}},
        {"op": "variable.set", "variable": "…uuid…", "value": {"value": false}}
      ]
    }
  ]
}
```

- Variables and rules have UUIDs; names are labels. A rule may have a `name`; `enabled` is true when absent; `if` is optional.
- Every event, condition and action is an object with an `op`, the ID of an operation. Expressions are `{"value": v}` (a literal, typed by where it is used), `{"variable": id}`, or `{"op": "math.add" | "math.subtract" | "math.multiply" | "math.divide", "args": [a, b]}`.
- Object references are `"self"`, a UUID string, or `null` (a reference emptied by prefab extraction: kept and reported). So prefab copies remap them like any other object reference: a target inside the prefab follows the copy, one outside is emptied, `"self"` stays.
- The data stays raw JSON inside the scene, like every component, and the checks read it. Nothing is rebuilt on save: unknown operations and fields are kept as they are, and the canonical form is the scene's (sorted keys, two-space indent).

### Operations

One registry (`logic::operations`) lists what this build understands, each with its kind (event, condition, action, expression). Inputs are typed by what they name: a behavior action's parameters by the catalog, a variable by its declared type, a calculation by its two values.

- `component.event`: an event of the catalog, announced by `source`.
- `component.action`: an action of the catalog, asked of `target`; its parameters are typed by the catalog.
- `compare` (`eq`, `ne`, `lt`, `le`, `gt`, `ge`), `all`, `any`, `not`.
- `variable.set`, `variable.add`.
- `math.add`, `math.subtract`, `math.multiply`, `math.divide`.

No operation of this slice takes an asset. When one does, sheets join `assets::asset_slots`, so that saves, renames and the export closure see their assets (ADR 0007).

### Two kinds of errors

- **Refused** (the file does not load, as for other components): a sheet that is not an object; a `schemaVersion` newer than this build; `variables`, `rules` or a rule's `do` that is not a list; a variable or a rule that is not an object or has no valid UUID; two variables or two rules with the same ID; a variable without a name or a type; a variable whose default does not match its known type; `enabled` that is not true or false; a rule without `when`; an event, a condition or an action (the steps of a rule) without `op`.
- **Kept and reported** (`logic::problems`, in words, with the rule and the place): an operation or a variable type this build does not know, a part inside a step without `op`, an event or action the catalog does not have, a target missing from the scene or without the component, an unknown variable, a value of the wrong type (a literal is read by the type of what it is compared with or given to), a division by a literal zero. A rule with a problem will be skipped when rules run; nothing is thrown away.

### From links to rules

- `logic::rules_from_links` turns each link of an object into one rule, in the same order: the same event from `self`, the same action on the same target, each parameter as a literal. Rule IDs are derived from the object and the link's position (UUIDv5), so the conversion gives the same file twice.
- `logic::links_from_rules` turns rules of that shape back into links. The tests check that a scene's links come back unchanged, which is what "equivalent" means before a runtime exists.
- The conversion is not applied on load or on save yet. Studio edits links, and saving would turn a user's links into rules they cannot edit. It will be applied when the rule editor exists (L4), with a scene schema bump.

## Consequences

- `engine-core` gains `logic.rs`. Nothing changes in Studio, the runtime or the files on disk.
- HECT tests in the `fps-modern` draft: HECT-LOG-002 (an unknown operation is kept and reported), HECT-LOG-003 (links convert into rules and back), HECT-LOG-004 (a sheet round-trips through a save byte for byte).
- The matrix moves on the HECT axis only: no rule runs yet.
