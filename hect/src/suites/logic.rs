//! Logic sheets: their format, what a save keeps and links turned into
//! rules (ADR 0008), then rules running in a fixture world (ADR 0009).

use std::path::PathBuf;

use engine_core::bindings::BindingsData;
use engine_core::logic::{
    LOGIC_COMPONENT, links_from_rules, problems, rules_from_links, validate_sheet,
};
use engine_core::{SceneFile, Uuid, io};
use serde_json::{Value, json};

use bevy::prelude::*;
use engine_runtime::behaviors::{
    GameFlowState, GameTimer, LogicReport, LogicSheet, LogicStats, Score,
};

use crate::harness::Lab;
use crate::model::{Ctx, Stop, TestDef};

pub fn tests() -> Vec<TestDef> {
    vec![
        TestDef {
            id: "HECT-LOG-002",
            suite: "logic",
            title: "An operation this version does not know is kept through a save and reported",
            timeout_s: 30,
            control: false,
            run: unknown_operation_is_kept,
        },
        TestDef {
            id: "HECT-LOG-003",
            suite: "logic",
            title: "The links of a scene convert into one rule each and back, unchanged",
            timeout_s: 30,
            control: false,
            run: links_convert_into_rules,
        },
        TestDef {
            id: "HECT-LOG-004",
            suite: "logic",
            title: "A logic sheet round-trips through a save byte for byte",
            timeout_s: 30,
            control: false,
            run: sheet_round_trips,
        },
        TestDef {
            id: "HECT-LOG-010",
            suite: "logic",
            title: "Rules run in a stable order, by object, rule and action, at 30, 60 and 144 frames per second",
            timeout_s: 60,
            control: false,
            run: rules_run_in_order,
        },
        TestDef {
            id: "HECT-LOG-012",
            suite: "logic",
            title: "A loop of custom events is cut and reported, and the game goes on",
            timeout_s: 60,
            control: false,
            run: loop_is_cut,
        },
        TestDef {
            id: "HECT-LOG-013",
            suite: "logic",
            title: "Wait does not block the game and is cancelled with its owner",
            timeout_s: 60,
            control: false,
            run: wait_is_cancelled_with_its_owner,
        },
        TestDef {
            id: "HECT-LOG-021",
            suite: "logic",
            title: "An unavailable operation is reported and its rule skipped, the others run",
            timeout_s: 30,
            control: false,
            run: unavailable_operation_is_skipped,
        },
        TestDef {
            id: "HECT-LOG-022",
            suite: "logic",
            title: "Trigger Enter and Exit fire once each, at 30, 60 and 144 frames per second",
            timeout_s: 60,
            control: false,
            run: trigger_enter_and_exit_fire_once,
        },
        TestDef {
            id: "HECT-LOG-023",
            suite: "logic",
            title: "A key pauses the game and the same key resumes it, once per press, at 30, 60 and 144 frames per second",
            timeout_s: 60,
            control: false,
            run: a_key_pauses_and_resumes_the_game,
        },
        TestDef {
            id: "HECT-LOG-024",
            suite: "logic",
            title: "Trigger rules filtered by layer or tag run only for what matches, and a once rule runs once, at 30, 60 and 144 frames per second",
            timeout_s: 60,
            control: false,
            run: trigger_filters_and_once,
        },
        TestDef {
            id: "HECT-TAG-001",
            suite: "logic",
            title: "An action on a tag reaches every tagged object and only them, at 30, 60 and 144 frames per second",
            timeout_s: 60,
            control: false,
            run: an_action_on_a_tag_reaches_only_its_objects,
        },
    ]
}

const GATE: &str = "00000000-0000-4000-8000-000000000002";

fn error(what: impl std::fmt::Display) -> Stop {
    Stop::Error(what.to_string())
}

fn scene_file(ctx: &Ctx) -> Result<PathBuf, Stop> {
    Ok(ctx.fixture("logic-sheets")?.join("scenes/Main.scene.json"))
}

fn load(path: &std::path::Path) -> Result<SceneFile, Stop> {
    io::load_scene(path).map_err(|e| error(engine_core::scene::describe(&e)))
}

/// Saves `scene` into the evidence folder and reads it back.
fn save_and_reload(ctx: &mut Ctx, scene: &SceneFile) -> Result<(PathBuf, SceneFile), Stop> {
    let file = ctx.evidence_dir.join(format!("{}.scene.json", ctx.id));
    io::save_scene(&file, scene).map_err(|e| error(engine_core::scene::describe(&e)))?;
    ctx.evidence.push(file.display().to_string());
    let again = load(&file)?;
    Ok((file, again))
}

fn sheet(scene: &SceneFile) -> Value {
    Uuid::parse_str(GATE)
        .ok()
        .and_then(|id| scene.object(id))
        .and_then(|gate| gate.components.get(LOGIC_COMPONENT))
        .cloned()
        .unwrap_or(Value::Null)
}

fn said(scene: &SceneFile) -> Vec<String> {
    problems(scene)
        .into_iter()
        .map(|p| format!("{} {}: {}", p.object, p.place, p.message))
        .collect()
}

fn unknown_operation_is_kept(ctx: &mut Ctx) -> Result<(), Stop> {
    let scene = load(&scene_file(ctx)?)?;
    let before = sheet(&scene);
    let shake = json!({"op": "camera.shake", "strength": 0.4, "duration": 0.25});
    ctx.check(
        "the fixture's sheet holds the unknown operation",
        before["rules"][0]["do"][2] == shake,
        &shake,
        &before["rules"][0]["do"][2],
    );
    let expected = vec![format!(
        "{GATE} Rule “Open once”, action 3: “camera.shake” is an operation this version of Hydro does not know. It is kept as it is."
    )];
    let found = said(&scene);
    ctx.check(
        "the unknown operation is the one problem, named with its rule and place",
        found == expected,
        expected.join(" | "),
        found.join(" | "),
    );

    let (_, again) = save_and_reload(ctx, &scene)?;
    let after = sheet(&again);
    ctx.check(
        "the operation and its fields come back after a save",
        after["rules"][0]["do"][2] == shake,
        &shake,
        &after["rules"][0]["do"][2],
    );
    for (what, value, wanted) in [
        (
            "a rule field",
            &after["rules"][0]["note"],
            json!("written by a later version"),
        ),
        ("a sheet field", &after["editor"], json!({"zoom": 1.5})),
    ] {
        ctx.check(
            &format!("{what} this version does not know comes back"),
            *value == wanted,
            &wanted,
            value,
        );
    }
    let found = said(&again);
    ctx.check(
        "it is still reported after the save",
        found == expected,
        expected.join(" | "),
        found.join(" | "),
    );
    Ok(())
}

fn links_convert_into_rules(ctx: &mut Ctx) -> Result<(), Stop> {
    let scene = load(&scene_file(ctx)?)?;
    let mut converted = scene.clone();
    let mut count = 0;
    for object in &scene.objects {
        let Some(links) = object.components.get("Bindings") else {
            continue;
        };
        let links: BindingsData = serde_json::from_value(links.clone()).map_err(error)?;
        count += links.links.len();
        let rules = rules_from_links(object.id, &links);
        let name = &object.name;
        ctx.check(
            &format!("“{name}”: the rules are a valid sheet"),
            validate_sheet(&rules).is_ok(),
            "valid",
            format!("{:?}", validate_sheet(&rules)),
        );
        let made = rules["rules"].as_array().map_or(0, Vec::len);
        ctx.check(
            &format!("“{name}”: one rule per link"),
            made == links.links.len(),
            links.links.len(),
            made,
        );
        for (index, (link, rule)) in links
            .links
            .iter()
            .zip(rules["rules"].as_array().into_iter().flatten())
            .enumerate()
        {
            let (when, action) = (&rule["when"], &rule["do"][0]);
            let same = when["source"] == "self"
                && when["component"] == link.component.as_str()
                && when["event"] == link.event.as_str()
                && action["target"] == json!(link.target.map(|id| id.to_string()))
                && action["component"] == link.target_component.as_str()
                && action["action"] == link.action.as_str()
                && rule["do"].as_array().map_or(0, Vec::len) == 1
                && rule.get("if").is_none();
            ctx.check(
                &format!(
                    "“{name}”: rule {} has the event, target and action of link {}",
                    index + 1,
                    index + 1
                ),
                same,
                format!(
                    "{} {} → {} {}",
                    link.component, link.event, link.target_component, link.action
                ),
                rule,
            );
        }
        let back = links_from_rules(&rules);
        ctx.check(
            &format!("“{name}”: the rules turn back into the same links, in order"),
            back.as_ref() == Some(&links),
            serde_json::to_string(&links).unwrap_or_default(),
            serde_json::to_string(&back).unwrap_or_default(),
        );
        ctx.check(
            &format!("“{name}”: the same links give the same rules"),
            rules == rules_from_links(object.id, &links),
            "the same sheet",
            "a different sheet",
        );
        if let Some(copy) = converted.objects.iter_mut().find(|o| o.id == object.id) {
            copy.components.remove("Bindings");
            copy.components.insert(LOGIC_COMPONENT.into(), rules);
        }
    }
    ctx.check(
        "the fixture has links to convert",
        count >= 3,
        "3 or more",
        count,
    );
    // Typed parameters: the catalog reads `amount` as a number, and
    // the converted rules have no problem a link did not have.
    let (_, again) = save_and_reload(ctx, &converted)?;
    let found: Vec<String> = problems(&again)
        .into_iter()
        .filter(|p| p.object.to_string() != GATE)
        .map(|p| format!("{}: {}", p.place, p.message))
        .collect();
    ctx.check(
        "the converted rules load and have no problem",
        found.is_empty(),
        "none",
        found.join(" | "),
    );
    Ok(())
}

fn sheet_round_trips(ctx: &mut Ctx) -> Result<(), Stop> {
    let path = scene_file(ctx)?;
    let bytes = std::fs::read(&path).map_err(|e| error(format!("{}: {e}", path.display())))?;
    let scene = load(&path)?;
    let parsed = sheet(&scene);
    ctx.check(
        "the sheet is read and valid",
        validate_sheet(&parsed).is_ok(),
        "valid",
        format!("{:?}", validate_sheet(&parsed)),
    );
    let (saved, again) = save_and_reload(ctx, &scene)?;
    let written = std::fs::read(&saved).map_err(|e| error(format!("{}: {e}", saved.display())))?;
    ctx.check(
        "the saved file is the fixture, byte for byte",
        written == bytes,
        format!("{} bytes", bytes.len()),
        first_difference(&bytes, &written),
    );
    let (_, third) = save_and_reload(ctx, &again)?;
    ctx.check(
        "a second save gives the same sheet",
        sheet(&third) == parsed,
        "the same sheet",
        "a different sheet",
    );
    Ok(())
}

fn first_difference(a: &[u8], b: &[u8]) -> String {
    match a.iter().zip(b).position(|(x, y)| x != y) {
        Some(at) => format!(
            "differs at byte {at}: …{}…",
            String::from_utf8_lossy(&b[at.saturating_sub(20)..(at + 20).min(b.len())])
        ),
        None if a.len() == b.len() => format!("{} bytes", b.len()),
        None => format!("{} bytes", b.len()),
    }
}

const TOTAL: u128 = 30;
const LOST: u128 = 33;
const PLAYER: u128 = 1;
const FIRST: u128 = 40;
const SECOND: u128 = 41;
const COUNT: &str = "0a000000-0000-4000-8000-000000000001";

fn score(lab: &Lab, n: u128) -> Result<i64, Stop> {
    Ok(lab.get::<Score>(n)?.value())
}

fn stats(lab: &Lab) -> LogicStats {
    *lab.app.world().resource::<LogicStats>()
}

fn count(lab: &Lab, n: u128) -> Result<Value, Stop> {
    Ok(lab
        .get::<LogicSheet>(n)?
        .value(Uuid::parse_str(COUNT).map_err(error)?)
        .cloned()
        .unwrap_or(Value::Null))
}

/// The clock of each fixture finishes 1 s after the game starts.
fn rules_run_in_order(ctx: &mut Ctx) -> Result<(), Stop> {
    for frame_hz in [30.0, 60.0, 144.0] {
        let mut lab = Lab::open(ctx, "logic-order", frame_hz)?;
        lab.run(0.9);
        let before = score(&lab, TOTAL)?;
        ctx.check(
            &format!("{frame_hz} Hz: nothing before the clock"),
            before == 0,
            0,
            before,
        );
        lab.run(0.2);
        // First resets, then Second sets Count to 2, then adds 2 × 2 and 1:
        // 5 only in that order.
        let total = score(&lab, TOTAL)?;
        ctx.check(
            &format!("{frame_hz} Hz: reset, then 4, then 1"),
            total == 5,
            5,
            total,
        );
        let runs = stats(&lab).runs;
        ctx.check(
            &format!("{frame_hz} Hz: three rules ran once"),
            runs == 3,
            3,
            runs,
        );
        lab.run(1.0);
        let total = score(&lab, TOTAL)?;
        ctx.check(
            &format!("{frame_hz} Hz: nothing more after"),
            total == 5,
            5,
            total,
        );
    }
    Ok(())
}

fn loop_is_cut(ctx: &mut Ctx) -> Result<(), Stop> {
    let limit = engine_runtime::behaviors::logic::MAX_CUSTOM_EVENTS_PER_FRAME as i64;
    let mut lab = Lab::open(ctx, "logic-loop", 60.0)?;
    lab.run(1.1);
    let cut = stats(&lab).cut;
    ctx.check("the loop is cut", cut >= 1, "1 or more", cut);
    let echoes = count(&lab, FIRST)?;
    ctx.check(
        "the echoes stop at the frame's limit",
        echoes == json!(limit),
        limit,
        &echoes,
    );
    let reported: Vec<String> = lab
        .app
        .world()
        .resource::<LogicReport>()
        .0
        .iter()
        .map(|entry| format!("{} {}: {}", entry.object_name, entry.place, entry.message))
        .collect();
    let expected = format!(
        "Echo Rule “Echo”: A loop of events was cut: more than {limit} custom events in one frame."
    );
    ctx.check(
        "the rule is named in the report",
        reported == [expected.clone()],
        &expected,
        reported.join(" | "),
    );
    // The game goes on: the Ticker finishes at 2 s and its rule runs.
    lab.run(1.1);
    let total = score(&lab, TOTAL)?;
    ctx.check("another rule runs after the cut", total == 1, 1, total);
    let again = stats(&lab).cut;
    ctx.check("the loop does not come back", again == cut, cut, again);
    Ok(())
}

fn wait_is_cancelled_with_its_owner(ctx: &mut Ctx) -> Result<(), Stop> {
    let mut lab = Lab::open(ctx, "logic-wait", 60.0)?;
    lab.run(1.1);
    for (n, name) in [(TOTAL, "Total"), (LOST, "Lost")] {
        let value = score(&lab, n)?;
        ctx.check(
            &format!("{name}: the part before Wait ran"),
            value == 1,
            1,
            value,
        );
    }
    // While both rules wait, the player walks.
    let start = lab.position(PLAYER)?;
    lab.hold(&[KeyCode::KeyW], 0.3);
    let walked = lab.position(PLAYER)?.distance(start);
    ctx.check(
        "the player walks while rules wait",
        walked > 0.5,
        "more than 0.5 m",
        format!("{walked:.2} m"),
    );
    let waiting = lab.get::<LogicSheet>(FIRST)?.waiting();
    ctx.check("Kept still waits", waiting == 1, 1, waiting);
    // Doomed is destroyed before its Wait is over.
    let doomed = lab.entity(SECOND)?;
    lab.app.world_mut().despawn(doomed);
    lab.run(0.8);
    let total = score(&lab, TOTAL)?;
    ctx.check("Kept: the rest ran 1 s later", total == 11, 11, total);
    let lost = score(&lab, LOST)?;
    ctx.check("Doomed: the rest never ran", lost == 1, 1, lost);
    let errors = stats(&lab).errors;
    ctx.check("no error", errors == 0, 0, errors);
    Ok(())
}

fn reported(lab: &Lab) -> Vec<String> {
    lab.app
        .world()
        .resource::<LogicReport>()
        .0
        .iter()
        .map(|entry| format!("{} {}: {}", entry.object_name, entry.place, entry.message))
        .collect()
}

/// Two On Start rules: the first plays a sound, which this version has
/// not, then adds 100; the second adds 1.
fn unavailable_operation_is_skipped(ctx: &mut Ctx) -> Result<(), Stop> {
    let scene = load(
        &ctx.fixture("logic-unavailable")?
            .join("scenes/Main.scene.json"),
    )?;
    let checks = said(&scene);
    let expected = "Play Sound is not available in this version of Hydro: it has no audio yet.";
    ctx.check(
        "the checks report the operation as unavailable",
        checks.iter().any(|line| line.ends_with(expected)),
        expected,
        format!("{checks:?}"),
    );
    let mut lab = Lab::open(ctx, "logic-unavailable", 60.0)?;
    lab.run(0.5);
    let total = score(&lab, TOTAL)?;
    ctx.check("only the other rule ran", total == 1, 1, total);
    let skipped = stats(&lab).skipped;
    ctx.check("one rule skipped", skipped == 1, 1, skipped);
    let lines = reported(&lab);
    let expected = "First Rule “Sound”: It has a problem: it does not run until it is fixed.";
    ctx.check(
        "the skipped rule is named",
        lines == [expected],
        expected,
        format!("{lines:?}"),
    );
    Ok(())
}

/// A sensor box 3 m ahead of the player: Enter adds 1, Exit adds 10. The
/// player walks through it, back, then stops inside.
fn trigger_enter_and_exit_fire_once(ctx: &mut Ctx) -> Result<(), Stop> {
    for frame_hz in [30.0, 60.0, 144.0] {
        let mut lab = Lab::open(ctx, "logic-trigger", frame_hz)?;
        lab.run(0.5);
        let mut step = |lab: &mut Lab, what: &str, expected: i64| -> Result<(), Stop> {
            let total = score(lab, TOTAL)?;
            ctx.check(
                &format!("{frame_hz} Hz: {what}"),
                total == expected,
                expected,
                total,
            );
            Ok(())
        };
        step(&mut lab, "the floor under the zone does not enter it", 0)?;
        lab.hold(&[KeyCode::KeyW], 1.5);
        lab.run(0.5);
        step(&mut lab, "through once: Enter, then Exit", 11)?;
        lab.hold(&[KeyCode::KeyS], 1.5);
        lab.run(0.5);
        step(&mut lab, "back through", 22)?;
        lab.key(KeyCode::KeyW, true);
        let mut frames = 0;
        while lab.position(PLAYER)?.z > -3.0 && frames < 1000 {
            lab.run(1.0 / frame_hz);
            frames += 1;
        }
        lab.key(KeyCode::KeyW, false);
        lab.run(2.0);
        step(&mut lab, "standing inside adds nothing", 23)?;
        let errors = stats(&lab).errors;
        ctx.check(&format!("{frame_hz} Hz: no error"), errors == 0, 0, errors);
    }
    Ok(())
}

/// The player enters the Alarm: its rule activates the tag `wave` and adds
/// 1 to its scores. Two hidden objects of the tag and a Spawner copy that
/// carries it are reached; an object without tags and one of `wave-2` are
/// not.
fn an_action_on_a_tag_reaches_only_its_objects(ctx: &mut Ctx) -> Result<(), Stop> {
    const MEMBERS: [(u128, &str, bool); 4] = [
        (40, "Wave A", true),
        (41, "Wave B", true),
        (42, "Bystander", false),
        (43, "Next wave", false),
    ];
    for frame_hz in [30.0, 60.0, 144.0] {
        let mut lab = Lab::open(ctx, "tags-wake", frame_hz)?;
        lab.run(0.5);
        let copies = |lab: &mut Lab| -> Vec<i64> {
            let world = lab.app.world_mut();
            let mut query = world.query::<(&Name, &Score)>();
            query
                .iter(world)
                .filter(|(name, _)| name.as_str() == "Late")
                .map(|(_, score)| score.value())
                .collect()
        };
        let before = copies(&mut lab);
        ctx.check(
            &format!("{frame_hz} Hz: the Spawner made its copy"),
            before == [0],
            "[0]",
            format!("{before:?}"),
        );
        lab.hold(&[KeyCode::KeyW], 1.5);
        lab.run(0.5);
        for (n, name, reached) in MEMBERS {
            let shown = *lab.get::<Visibility>(n)? != Visibility::Hidden;
            let total = score(&lab, n)?;
            let expected = i64::from(reached);
            ctx.check(
                &format!(
                    "{frame_hz} Hz: {name} {}",
                    if reached { "wakes" } else { "stays hidden" }
                ),
                shown == reached && total == expected,
                format!("shown {reached}, score {expected}"),
                format!("shown {shown}, score {total}"),
            );
        }
        let after = copies(&mut lab);
        ctx.check(
            &format!("{frame_hz} Hz: the copy spawned since is reached"),
            after == [1],
            "[1]",
            format!("{after:?}"),
        );
    }
    Ok(())
}

/// Two rules on the pause key: Pause Game while the game runs, Resume Game
/// while it is paused; a third counts presses. A game timer of 3 s runs
/// from the start.
fn a_key_pauses_and_resumes_the_game(ctx: &mut Ctx) -> Result<(), Stop> {
    const CLOCK: u128 = 53;
    const GAME: u128 = 50;
    let presses = Uuid::parse_str("0d000000-0000-4000-8000-000000000001").map_err(error)?;
    for frame_hz in [30.0, 60.0, 144.0] {
        let mut lab = Lab::open(ctx, "logic-keys", frame_hz)?;
        let paused = |lab: &Lab| lab.app.world().resource::<GameFlowState>().is_paused();
        let left = |lab: &Lab| -> Result<f32, Stop> { Ok(lab.get::<GameTimer>(CLOCK)?.time()) };
        let count = |lab: &Lab| -> Result<i64, Stop> {
            Ok(lab
                .get::<LogicSheet>(GAME)?
                .value(presses)
                .and_then(Value::as_i64)
                .unwrap_or(-1))
        };
        lab.run(0.5);
        lab.hold(&[KeyCode::KeyP], 1.0 / frame_hz);
        lab.run(0.2);
        let held = left(&lab)?;
        lab.run(1.0);
        ctx.check(
            &format!("{frame_hz} Hz: P paused the game and its timer holds"),
            paused(&lab) && (left(&lab)? - held).abs() < 1e-6 && count(&lab)? == 1,
            "paused, timer still, 1 press",
            format!(
                "paused {}, timer {:.3} then {:.3} s left, {} presses",
                paused(&lab),
                held,
                left(&lab)?,
                count(&lab)?
            ),
        );
        lab.hold(&[KeyCode::KeyP], 1.0 / frame_hz);
        lab.run(0.5);
        ctx.check(
            &format!("{frame_hz} Hz: the same P resumed it and the timer counts again"),
            !paused(&lab) && left(&lab)? < held - 0.3 && count(&lab)? == 2,
            "running, timer down by 0.3 s or more, 2 presses",
            format!(
                "paused {}, {:.3} s left, {} presses",
                paused(&lab),
                left(&lab)?,
                count(&lab)?
            ),
        );
        lab.hold(&[KeyCode::KeyP], 0.5);
        ctx.check(
            &format!("{frame_hz} Hz: a key held down is one press"),
            paused(&lab) && count(&lab)? == 3,
            "paused, 3 presses",
            format!("paused {}, {} presses", paused(&lab), count(&lab)?),
        );
    }
    Ok(())
}

/// The player, on the player layer and tagged `hero`, walks through the
/// zone and back. Its Enter rules: player layer +1, enemy layer +10, tag
/// `hero` +100, tag `ghost` +1000, and a once rule +10000.
fn trigger_filters_and_once(ctx: &mut Ctx) -> Result<(), Stop> {
    for frame_hz in [30.0, 60.0, 144.0] {
        let mut lab = Lab::open(ctx, "logic-trigger-filters", frame_hz)?;
        lab.run(0.5);
        lab.hold(&[KeyCode::KeyW], 1.5);
        lab.run(0.5);
        let total = score(&lab, TOTAL)?;
        ctx.check(
            &format!(
                "{frame_hz} Hz: through once: the player layer, the hero tag and the once rule"
            ),
            total == 10101,
            10101,
            total,
        );
        lab.hold(&[KeyCode::KeyS], 1.5);
        lab.run(0.5);
        let total = score(&lab, TOTAL)?;
        ctx.check(
            &format!("{frame_hz} Hz: back through: the once rule does not run again"),
            total == 10202,
            10202,
            total,
        );
        let errors = stats(&lab).errors;
        ctx.check(&format!("{frame_hz} Hz: no error"), errors == 0, 0, errors);
    }
    Ok(())
}
