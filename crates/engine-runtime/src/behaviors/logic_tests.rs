//! Rules of logic sheets in a running world (ADR 0009). A Timer starts
//! them: it finishes 1 s after the game starts, 0.5 s after the test
//! world has settled.

use std::collections::BTreeSet;

use bevy::prelude::*;
use serde_json::{Value, json};

use super::logic::{HANDLED, MAX_CUSTOM_EVENTS_PER_FRAME};
use super::tests::{id, object, run, world};
use super::*;
use crate::scene::ObjectIndex;

const CLOCK: u128 = 31;
const GAME: u128 = 30;
const FIRST: u128 = 40;
const SECOND: u128 = 41;
const COUNT: &str = "0a000000-0000-4000-8000-000000000001";
const PING: &str = "0c000000-0000-4000-8000-000000000001";

fn entity(app: &App, n: u128) -> Entity {
    app.world().resource::<ObjectIndex>().get(id(n)).unwrap()
}

fn score(app: &App, n: u128) -> i64 {
    app.world().get::<Score>(entity(app, n)).unwrap().value()
}

fn stats(app: &App) -> LogicStats {
    *app.world().resource::<LogicStats>()
}

fn report(app: &App) -> Vec<String> {
    app.world()
        .resource::<LogicReport>()
        .0
        .iter()
        .map(|entry| format!("{} {}: {}", entry.object_name, entry.place, entry.message))
        .collect()
}

fn count_of(app: &App, n: u128) -> Value {
    app.world()
        .get::<LogicSheet>(entity(app, n))
        .unwrap()
        .value(engine_core::Uuid::parse_str(COUNT).unwrap())
        .cloned()
        .unwrap_or(Value::Null)
}

/// A rule run when the clock finishes.
fn on_clock(name: &str, condition: Option<Value>, actions: Value) -> Value {
    let mut rule = json!({
        "id": engine_core::Uuid::new_v4().to_string(),
        "name": name,
        "when": {"op": "component.event", "source": id(CLOCK).to_string(), "component": "Timer", "event": "finished"},
        "do": actions,
    });
    if let Some(condition) = condition {
        rule["if"] = condition;
    }
    rule
}

fn add_score(target: u128, amount: Value) -> Value {
    json!({"op": "component.action", "target": id(target).to_string(), "component": "Score",
           "action": "add", "parameters": {"amount": amount}})
}

/// An object with a sheet of these rules and one whole-number variable.
fn with_rules(n: u128, name: &str, rules: Vec<Value>, more: &str) -> String {
    let sheet = json!({
        "schemaVersion": 1,
        "variables": [{"id": COUNT, "name": "Count", "type": "int", "default": 0}],
        "events": [{"id": PING, "name": "Ping"}],
        "rules": rules,
    });
    object(
        n,
        name,
        [0.0, 5.0, 0.0],
        &format!(r#","Logic":{sheet}{more}"#),
    )
}

fn clock(duration: f32) -> String {
    object(
        CLOCK,
        "Clock",
        [0.0, 5.0, 0.0],
        &format!(r#","Timer":{{"duration":{duration}}}"#),
    )
}

fn game() -> String {
    object(GAME, "Game", [0.0, 5.0, 0.0], r#","Score":{}"#)
}

#[test]
fn the_runtime_runs_exactly_the_operations_of_the_registry() {
    let registry: BTreeSet<_> = engine_core::logic::operations()
        .iter()
        .map(|info| info.id)
        .collect();
    let runtime: BTreeSet<_> = HANDLED.iter().copied().collect();
    assert_eq!(registry, runtime);
}

#[test]
fn rules_run_in_order_of_objects_rules_and_actions_at_any_rate() {
    for frame_hz in [30.0, 60.0, 144.0] {
        // The first object resets the score, the second adds to it: 5 only
        // when the first runs first. In the second, a rule sees what the
        // rule before it wrote.
        let first = with_rules(
            FIRST,
            "First",
            vec![on_clock(
                "Reset",
                None,
                json!([{"op": "component.action", "target": id(GAME).to_string(),
                        "component": "Score", "action": "reset"}]),
            )],
            "",
        );
        let second = with_rules(
            SECOND,
            "Second",
            vec![
                on_clock(
                    "Count",
                    None,
                    json!([{"op": "variable.set", "variable": COUNT, "value": {"value": 2}}]),
                ),
                on_clock(
                    "Add",
                    None,
                    json!([
                        add_score(
                            GAME,
                            json!({"op": "math.multiply", "args": [{"variable": COUNT}, {"value": 2}]})
                        ),
                        add_score(GAME, json!({"value": 1}))
                    ]),
                ),
            ],
            "",
        );
        let mut app = world(frame_hz, "{}", &[clock(1.0), game(), first, second]);
        run(&mut app, 0.4, frame_hz);
        assert_eq!(score(&app, GAME), 0, "{frame_hz} Hz: not yet");
        run(&mut app, 0.25, frame_hz);
        assert_eq!(score(&app, GAME), 5, "{frame_hz} Hz: reset, then 4, then 1");
        assert_eq!(stats(&app).runs, 3, "{frame_hz} Hz: once each");
        run(&mut app, 1.0, frame_hz);
        assert_eq!(score(&app, GAME), 5, "{frame_hz} Hz: once");
    }
}

#[test]
fn a_false_condition_asks_nothing_and_each_object_has_its_own_variables() {
    let count_up = |name| {
        on_clock(
            name,
            Some(
                json!({"op": "compare", "left": {"variable": COUNT}, "operator": "lt", "right": {"value": 1}}),
            ),
            json!([{"op": "variable.add", "variable": COUNT, "value": {"value": 1}},
                   add_score(GAME, json!({"value": 1}))]),
        )
    };
    let blocked = on_clock(
        "Never",
        Some(
            json!({"op": "not", "item": {"op": "compare", "left": {"value": 0}, "operator": "eq", "right": {"value": 0}}}),
        ),
        json!([add_score(GAME, json!({"value": 100}))]),
    );
    let first = with_rules(FIRST, "First", vec![count_up("Up"), blocked], "");
    let second = with_rules(SECOND, "Second", vec![count_up("Up")], "");
    let mut app = world(60.0, "{}", &[clock(1.0), game(), first, second]);
    run(&mut app, 1.0, 60.0);
    assert_eq!(score(&app, GAME), 2, "one each, nothing from the false one");
    assert_eq!(count_of(&app, FIRST), json!(1));
    assert_eq!(count_of(&app, SECOND), json!(1));
}

#[test]
fn wait_lets_the_game_go_on_ignores_new_events_and_ends_with_its_owner() {
    // When the clock finishes: add 1, wait 1 s, add 10. Another rule starts
    // the clock again for 0.3 s each time it finishes.
    let rules = vec![
        on_clock(
            "Slow",
            None,
            json!([add_score(GAME, json!({"value": 1})),
                   {"op": "wait", "seconds": {"value": 1.0}},
                   add_score(GAME, json!({"value": 10}))]),
        ),
        on_clock(
            "Again",
            None,
            json!([
                {"op": "component.action", "target": id(CLOCK).to_string(), "component": "Timer", "action": "reset"},
                {"op": "component.action", "target": id(CLOCK).to_string(), "component": "Timer", "action": "start"},
            ]),
        ),
    ];
    // The clock lasts 0.3 s: it finished during the settling, at 0.3 s.
    let mut app = world(
        60.0,
        "{}",
        &[clock(0.3), game(), with_rules(FIRST, "First", rules, "")],
    );
    assert_eq!(score(&app, GAME), 1, "the first part ran");
    let waiting = |app: &App| {
        app.world()
            .get::<LogicSheet>(entity(app, FIRST))
            .unwrap()
            .waiting()
    };
    assert_eq!(waiting(&app), 1);
    // At 1.2 s: the clock finished again at 0.6, 0.9 and 1.2 s.
    run(&mut app, 0.7, 60.0);
    assert_eq!(score(&app, GAME), 1, "still waiting, the game goes on");
    assert!(
        stats(&app).ignored >= 2,
        "events ignored while it waited: {}",
        stats(&app).ignored
    );
    // At 1.3 s the rest runs.
    run(&mut app, 0.15, 60.0);
    assert_eq!(score(&app, GAME), 11, "the rest ran after 1 s");

    // Despawned while it waits: the rest never runs.
    let mut app = world(
        60.0,
        "{}",
        &[
            clock_once(),
            game(),
            with_rules(
                FIRST,
                "First",
                vec![on_clock(
                    "Slow",
                    None,
                    json!([add_score(GAME, json!({"value": 1})),
               {"op": "wait", "seconds": {"value": 0.5}},
               add_score(GAME, json!({"value": 10}))]),
                )],
                "",
            ),
        ],
    );
    run(&mut app, 0.55, 60.0);
    assert_eq!(score(&app, GAME), 1);
    let first = entity(&app, FIRST);
    app.world_mut().despawn(first);
    run(&mut app, 1.0, 60.0);
    assert_eq!(
        score(&app, GAME),
        1,
        "nothing ran for an object that is gone"
    );
    assert_eq!(stats(&app).errors, 0);
}

fn clock_once() -> String {
    clock(1.0)
}

#[test]
fn a_loop_of_custom_events_is_cut_and_reported_and_the_game_goes_on() {
    let rules = vec![
        on_clock(
            "Start",
            None,
            json!([{"op": "event.send", "target": "self", "event": PING}]),
        ),
        json!({
            "id": engine_core::Uuid::new_v4().to_string(), "name": "Echo",
            "when": {"op": "event.received", "event": PING},
            "do": [{"op": "variable.add", "variable": COUNT, "value": {"value": 1}},
                   {"op": "event.send", "target": "self", "event": PING}],
        }),
    ];
    let mut app = world(
        60.0,
        "{}",
        &[clock(1.0), game(), with_rules(FIRST, "First", rules, "")],
    );
    run(&mut app, 0.6, 60.0);
    let cut = stats(&app).cut;
    assert!(cut >= 1, "cut");
    assert_eq!(
        count_of(&app, FIRST),
        json!(MAX_CUSTOM_EVENTS_PER_FRAME as i64),
        "echoes up to the limit"
    );
    assert_eq!(
        report(&app),
        [format!(
            "First Rule “Echo”: A loop of events was cut: more than {MAX_CUSTOM_EVENTS_PER_FRAME} custom events in one frame."
        )]
    );
    // The loop does not come back, and the game still runs its timers.
    run(&mut app, 1.0, 60.0);
    assert_eq!(stats(&app).cut, cut);
    assert_eq!(
        count_of(&app, FIRST),
        json!(MAX_CUSTOM_EVENTS_PER_FRAME as i64)
    );
}

#[test]
fn a_rule_with_a_problem_is_skipped_and_an_error_stops_only_its_rule() {
    let rules = vec![
        on_clock(
            "Unknown",
            None,
            json!([{"op": "camera.shake"}, add_score(GAME, json!({"value": 100}))]),
        ),
        on_clock(
            "Divide",
            None,
            json!([
                add_score(GAME, json!({"value": 1})),
                add_score(
                    GAME,
                    json!({"op": "math.divide", "args": [{"value": 1}, {"variable": COUNT}]})
                ),
                add_score(GAME, json!({"value": 1000}))
            ]),
        ),
        on_clock(
            "After",
            None,
            json!([add_score(GAME, json!({"value": 10}))]),
        ),
    ];
    let mut app = world(
        60.0,
        "{}",
        &[clock(1.0), game(), with_rules(FIRST, "First", rules, "")],
    );
    assert_eq!(stats(&app).skipped, 1);
    run(&mut app, 1.0, 60.0);
    assert_eq!(
        score(&app, GAME),
        11,
        "the rest of Divide did not run; After did"
    );
    assert_eq!(stats(&app).errors, 1);
    assert_eq!(
        report(&app),
        [
            "First Rule “Unknown”: It has a problem: it does not run until it is fixed.",
            "First Rule “Divide”, action 2: Division by zero.",
        ]
    );
}

#[test]
fn a_restart_of_the_game_drops_the_rules_that_wait() {
    // When the clock finishes: add 1, restart the game, wait 0.5 s, add 10.
    // The restart replaces every object: the 10 is never added.
    let rules = vec![on_clock(
        "Restart",
        None,
        json!([
            add_score(GAME, json!({"value": 1})),
            {"op": "component.action", "target": id(GAME).to_string(), "component": "GameFlow", "action": "restart",
             "parameters": {"delay": {"value": 0}}},
            {"op": "wait", "seconds": {"value": 0.5}},
            add_score(GAME, json!({"value": 10})),
        ]),
    )];
    let game = object(
        GAME,
        "Game",
        [0.0, 5.0, 0.0],
        r#","Score":{},"GameFlow":{}"#,
    );
    let mut app = world(
        60.0,
        "{}",
        &[clock(1.0), game, with_rules(FIRST, "First", rules, "")],
    );
    for _ in 0..30 {
        run(&mut app, 0.1, 60.0);
        assert!(
            score(&app, GAME) < 10,
            "the rest of the rule ran after the restart"
        );
    }
    assert!(
        stats(&app).runs >= 2,
        "the new clock started the rule again"
    );
    assert_eq!(stats(&app).errors, 0);
}

#[test]
fn a_rule_that_uses_a_variable_of_an_unknown_type_is_skipped() {
    let later = "0a000000-0000-4000-8000-000000000009";
    let sheet = json!({
        "schemaVersion": 1,
        "variables": [{"id": later, "name": "Items", "type": "list"}],
        "rules": [
            on_clock("Uses it", None, json!([{"op": "variable.set", "variable": later, "value": {"value": 1}},
                                             add_score(GAME, json!({"value": 100}))])),
            on_clock("Other", None, json!([add_score(GAME, json!({"value": 1}))])),
        ],
    });
    let first = object(
        FIRST,
        "First",
        [0.0, 5.0, 0.0],
        &format!(r#","Logic":{sheet}"#),
    );
    let mut app = world(60.0, "{}", &[clock(1.0), game(), first]);
    run(&mut app, 1.0, 60.0);
    assert_eq!(score(&app, GAME), 1);
    assert_eq!(stats(&app).skipped, 1);
    assert_eq!(
        report(&app),
        ["First Rule “Uses it”: It has a problem: it does not run until it is fixed."]
    );
}
