# Templates

Each folder is one template of the New Project window.

```text
<id>/
  template.json    what the window shows, and what the template needs
  preview.png      optional picture of the real scene
  project/         the project copied to create a new one (absent while "comingSoon")
    project.json
    scenes/
    assets/
    LICENSES/
```

`template.json`:

| Field | Meaning |
| --- | --- |
| `schemaVersion` | format of this file, 1 today |
| `id` | stable identifier, equal to the folder name |
| `name`, `description`, `category` | shown on the card |
| `version` | version of the template, recorded in the projects made from it |
| `availability` | `available`, or `comingSoon` for a card that cannot be chosen |
| `order` | position in the window |
| `symbol` | SF Symbol shown when there is no preview |
| `preview` | picture, relative to the template folder |
| `requires.sceneSchemaVersion` | newest scene format the template uses |
| `startScene` | scene opened first, relative to `project/`; equal to `mainScene` of its `project.json` |
| `licenses` | name, file relative to `project/`, and what it covers |

Paths are relative and stay inside the template. A template is data: the engine has no code that knows a template by name. Studio validates every template at launch and leaves out the ones that fail, with the reason in its log.

Scenes are stored exactly as Save writes them (`cargo test -p engine-core shipped`).

## Scenes of the gameplay templates

`tools/gen_templates.py` writes the scenes of First Person (and the ones after it). They are data, made of the engine's generic components, with identifiers derived from names so that the script gives back the same files. The default values of a component, those of the Modern preset for example, are asked from the engine (`cargo run -p engine-core --example catalog`) and never copied into the script. After running it, put the scenes back in canonical form with `D2O_REWRITE_SCENES=1 cargo test -p engine-core shipped`.

The preview of a template is a picture of its real scene: `cargo run -p player -- --project templates/<id>/project --smoke-frames 120 --screenshot <file>`, scaled down to 640 × 360.
