# HECT — Hydro Engine Conformance Test

HECT measures what Hydro really does, test by test, against versioned profiles. It is an internal reference, not an industry certification. The specification is [`docs/specs/HECT.md`](../docs/specs/HECT.md).

## Run it

From the repository root:

```bash
cargo build -p hect -p player
target/debug/hect --profile core-3d
```

| Command | What it does |
| --- | --- |
| `hect --profile core-3d` | Runs a profile (the default when nothing is selected) |
| `hect --profile fps-modern --report artifacts/hect/report-fps-modern.json` | Another profile, another report |
| `hect --profile core-3d --suite input` | One suite of a profile |
| `hect --id HECT-CHR-001` | One test, required, outside any profile |
| `hect --all` | Every registered test, each one required |
| `hect --headless` | Tests that need a window report BLOCKED instead of running |
| `hect --repeat 5` | Each test 5 times; one failing run fails the test and marks it flaky |
| `hect --seed 7` | The seed given to every test (default 42), written in the report |
| `hect --profile core-3d --list` | The tests of a selection, and which ones have no code yet |

Output goes to `artifacts/hect/` (or `--out <dir>`):

- `report.json` (or `--report <file>`): the report;
- `logs/<ID>-<run>.log`: everything a test process printed;
- `runs/<ID>-<run>.json`: what the test process returned;
- `evidence/`: pictures taken by the tests.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Every required test passes |
| 1 | A required test is not a PASS: FAIL, ERROR, BLOCKED or NOT_IMPLEMENTED |
| 2 | The run itself is invalid: bad argument, unknown profile or test, invalid profile file, report not written. No report is written |

A required test that cannot run (BLOCKED) or has no code (NOT_IMPLEMENTED) fails the run: what cannot be shown is not counted as working.

## Statuses

| Status | When |
| --- | --- |
| PASS | The test process exited cleanly, returned a result for this test, recorded at least one assertion, and every assertion holds |
| FAIL | At least one assertion does not hold |
| ERROR | No verdict: crash, abort, panic, timeout, missing fixture, unreadable result, or no assertion recorded |
| BLOCKED | The test exists but cannot run here (no window with `--headless`, no `player` binary, player window hidden by macOS while it drew) |
| NOT_IMPLEMENTED | The profile requires it and no executable test exists yet; the profile says what is missing |
| NOT_APPLICABLE | The profile excludes it, with a reason |
| SKIPPED, PENDING_MANUAL | Reserved; no test uses them yet |

## How a test runs

Each test runs in its own process (`hect --child <ID>`), started by the runner. The runner waits, kills the process at the test's timeout, and judges only what the process left: its exit status and its result file. A crash or a hang ends one test, never the run, and is never a PASS.

Tests use the engine's public API, as a game would:

- `harness::Lab` loads a fixture project from `hect/fixtures/` through `ScenePlugin::from_disk`, without a window, with manual time (the same result on any machine), and drives it with key and mouse messages;
- the build and rendering tests start the real `player` binary on a fixture project, read its smoke output and look at the picture it saves.
- the identity and asset tests work on files: they read and write scenes, prefabs and sidecars through `engine-core`, on a copy of a fixture in the evidence folder, never on the fixture itself.
- the logic tests read the `logic-sheets` fixture through `engine-core` and write their saves into the evidence folder. Its scene file is stored in the form a save writes, so that HECT-LOG-004 can compare bytes.
- the logic runtime tests (`logic-order`, `logic-loop`, `logic-wait`, `logic-trigger`, `logic-unavailable`) open their fixture in a `Lab` and read the rules' results: scores, variables, `LogicStats` and `LogicReport`. In `logic-trigger` the player walks through a sensor box with the keyboard. `tags-wake` (HECT-TAG-001) adds a prefab in `assets/prefabs` that a Spawner copies when the game starts. `time-pause` and `time-scale` (HECT-TIM-003 and 004, in `suites/time.rs`) start their pause or slow motion from an On Start rule. In `logic-keys` (HECT-LOG-023) two rules on the Pause key pause and resume the game; the test presses P with the keyboard. In `time-wait` (HECT-TIM-005) an On Start rule pauses the game and resumes it after a real-time Wait. In `logic-trigger-filters` (HECT-LOG-024) the player, on the player layer and tagged `hero`, walks through a zone whose rules filter by layer and tag, one of them running once.

## Profiles

`spec/profiles/<id>.json`, versioned. A profile lists what it requires, whatever the engine can do today; a requirement without code is NOT_IMPLEMENTED, never left out.

| Profile | Version | State |
| --- | --- | --- |
| `core-3d` | 1.0.0 | Frozen on 2026-12-04. Its requirements change only with a new version |
| `fps-modern` | 0.1.0 | Draft: it includes `core-3d` and cannot qualify |

A frozen profile qualifies only when the whole profile ran and every mandatory test passed. A run of one suite or one test never qualifies.

## Add a test

1. Write the test in a file of `src/suites/`: a function `fn(&mut Ctx) -> Result<(), Stop>` that records assertions with `ctx.check` or `ctx.near` (with a tolerance), plus a `TestDef` with a stable ID (`HECT-<DOMAIN>-<three digits>`), a suite, a title and a timeout.
2. Put what it needs in `fixtures/`: a project folder (`project.json`, `scenes/`), loaded like a real project.
3. List the ID in the profiles that require it.
4. When the test proves part of a capability of the HRGB matrix, add `hect:<ID>` to the T column of that row (`docs/hrgb/hydro-matrix.json`), then run `python3 tools/hrgb.py collect`, `check` and `render`.

An ID names one test, written or only planned. The matrix rows and the primitives (`docs/hrgb/primitives.json`) list planned tests by ID; `check` refuses an ID that a profile already uses for another test, and a planned ID used with two meanings. A new test takes the next free number of its domain.

A test must be able to fail: check it once against a broken engine or fixture before relying on it.

## Tests of the runner itself

`cargo test -p hect` runs the runner's own checks. The control tests (`HECT-CTL-*`) break on purpose and are never part of a profile:

- a wrong assertion gives FAIL and exit code 1 (HECT-RUN-001);
- a panic, an abort and a timeout give ERROR, never PASS (HECT-RUN-002);
- a missing fixture gives ERROR (HECT-RUN-003);
- no assertion gives ERROR, a blocked test fails the run, a repeat never hides a failure;
- a bad argument, an unknown profile or an unknown test exits 2 without a report.

## Limits

- The Studio self-test is not read by HECT yet: its report has no commit or date, so an old report could pass for a new build. Studio tests (`studio-3d` profile) come with that.
- `player --smoke-frames` proves that the runtime runs a project folder. It does not prove that an exported application works: export exists only inside Studio (HECT-BLD-002 is NOT_IMPLEMENTED).
- HECT-BLD-001 and HECT-REN-001 run whatever `player` binary sits next to `hect`: build both together (`cargo build -p hect -p player`), or an old player is tested.
- TIM-001, TIM-002 and the focus loss of INP-002 cannot be broken from a fixture: they were not shown to fail on a broken engine.
- No HTML or JUnit report yet, no Studio panel and no CI job.
- Rendering is checked by the variety and brightness of the picture, not against a reference image.
