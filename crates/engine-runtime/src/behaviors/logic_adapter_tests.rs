//! On Start, Trigger Enter and Exit, and unavailable operations in a
//! running world (ADR 0010). The player walks through a sensor box.

use bevy::prelude::*;
use serde_json::{Value, json};

use super::tests::{DEFAULTS, PLAYER, id, key, object, run, world};
use super::*;
use crate::scene::ObjectIndex;

const GAME: u128 = 30;
const ZONE: u128 = 50;
const WATCHER: u128 = 51;

fn entity(app: &App, n: u128) -> Entity {
    app.world().resource::<ObjectIndex>().get(id(n)).unwrap()
}

fn score(app: &App) -> i64 {
    app.world().get::<Score>(entity(app, GAME)).unwrap().value()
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

fn rule(name: &str, when: Value, actions: Value) -> Value {
    json!({"id": engine_core::Uuid::new_v4().to_string(), "name": name, "when": when, "do": actions})
}

fn add(amount: i64) -> Value {
    json!({"op": "component.action", "target": id(GAME).to_string(), "component": "Score",
           "action": "add", "parameters": {"amount": {"value": amount}}})
}

fn sheet(rules: Vec<Value>) -> String {
    json!({"schemaVersion": 1, "rules": rules}).to_string()
}

/// Enter adds 1, Exit adds 10.
fn counting(source: &str) -> Vec<Value> {
    vec![
        rule(
            "In",
            json!({"op": "trigger.entered", "source": source}),
            json!([add(1)]),
        ),
        rule(
            "Out",
            json!({"op": "trigger.exited", "source": source}),
            json!([add(10)]),
        ),
    ]
}

/// A sensor box across the path of the player, 3 m ahead, with these rules.
fn zone(rules: Vec<Value>) -> String {
    let logic = if rules.is_empty() {
        String::new()
    } else {
        format!(r#","Logic":{}"#, sheet(rules))
    };
    object(
        ZONE,
        "Zone",
        [0.0, 1.0, -3.0],
        &format!(r#","Collider":{{"shape":{{"box":{{"size":[10,2,1]}}}},"sensor":true}}{logic}"#),
    )
}

fn game() -> String {
    object(
        GAME,
        "Game",
        [0.0, 5.0, 0.0],
        r#","Score":{},"GameFlow":{}"#,
    )
}

fn walk(app: &mut App, code: KeyCode, seconds: f64, frame_hz: f64) {
    key(app, code, true);
    run(app, seconds, frame_hz);
    key(app, code, false);
    // Stop and settle.
    run(app, 0.5, frame_hz);
}

#[test]
fn enter_and_exit_fire_once_each_crossing_at_any_rate() {
    for frame_hz in [30.0, 60.0, 144.0] {
        let mut app = world(frame_hz, DEFAULTS, &[game(), zone(counting("self"))]);
        assert_eq!(score(&app), 0, "{frame_hz} Hz: nothing crossed yet");
        walk(&mut app, KeyCode::KeyW, 1.5, frame_hz);
        assert_eq!(score(&app), 11, "{frame_hz} Hz: through once");
        walk(&mut app, KeyCode::KeyS, 1.5, frame_hz);
        assert_eq!(score(&app), 22, "{frame_hz} Hz: back through");
        // Into the zone, and stay there.
        let z = |app: &mut App| super::tests::position(app).z;
        key(&mut app, KeyCode::KeyW, true);
        while z(&mut app) > -3.0 {
            run(&mut app, 1.0 / frame_hz, frame_hz);
        }
        key(&mut app, KeyCode::KeyW, false);
        run(&mut app, 2.0, frame_hz);
        assert!(
            z(&mut app) > -3.6,
            "{frame_hz} Hz: inside, z = {}",
            z(&mut app)
        );
        assert_eq!(
            score(&app),
            23,
            "{frame_hz} Hz: standing inside adds nothing"
        );
        assert_eq!(stats(&app).errors, 0);
    }
}

#[test]
fn a_rule_listens_to_the_trigger_of_another_object() {
    let watcher = object(
        WATCHER,
        "Watcher",
        [0.0, 5.0, 0.0],
        &format!(r#","Logic":{}"#, sheet(counting(&id(ZONE).to_string()))),
    );
    // Spawned before or after the trigger it listens to.
    for objects in [
        [game(), zone(Vec::new()), watcher.clone()],
        [game(), watcher.clone(), zone(Vec::new())],
    ] {
        let mut app = world(60.0, DEFAULTS, &objects);
        walk(&mut app, KeyCode::KeyW, 1.5, 60.0);
        assert_eq!(score(&app), 11);
    }
}

#[test]
fn what_never_entered_never_leaves() {
    // A static box overlapping the zone, then destroyed: it never entered,
    // so no Exit.
    let crate_ = super::tests::solid(12, "Crate", [2.0, 1.0, -3.0], [1.0, 1.0, 1.0]);
    let mut app = world(60.0, DEFAULTS, &[game(), zone(counting("self")), crate_]);
    let crate_ = entity(&app, 12);
    app.world_mut().despawn(crate_);
    run(&mut app, 0.5, 60.0);
    assert_eq!(score(&app), 0);
}

#[test]
fn a_pickup_that_switches_itself_off_does_not_fire_exit() {
    let deactivate = json!({"op": "component.action", "target": "self", "component": "Transform",
                            "action": "deactivate"});
    let rules = vec![
        rule(
            "Pick up",
            json!({"op": "trigger.entered", "source": "self"}),
            json!([add(1), deactivate]),
        ),
        rule(
            "Out",
            json!({"op": "trigger.exited", "source": "self"}),
            json!([add(10)]),
        ),
    ];
    let mut app = world(60.0, DEFAULTS, &[game(), zone(rules)]);
    walk(&mut app, KeyCode::KeyW, 1.5, 60.0);
    walk(&mut app, KeyCode::KeyS, 1.5, 60.0);
    assert_eq!(score(&app), 1, "picked up once, no exit");
}

#[test]
fn what_is_destroyed_inside_leaves_once() {
    let mut app = world(60.0, DEFAULTS, &[game(), zone(counting("self"))]);
    let z = |app: &mut App| super::tests::position(app).z;
    key(&mut app, KeyCode::KeyW, true);
    while z(&mut app) > -3.0 {
        run(&mut app, 1.0 / 60.0, 60.0);
    }
    key(&mut app, KeyCode::KeyW, false);
    run(&mut app, 0.5, 60.0);
    assert_eq!(score(&app), 1);
    let player = entity(&app, PLAYER);
    app.world_mut().despawn(player);
    run(&mut app, 1.0, 60.0);
    assert_eq!(score(&app), 11, "the player left by being destroyed");
}

#[test]
fn what_is_deactivated_inside_leaves_once() {
    let mut app = world(60.0, DEFAULTS, &[game(), zone(counting("self"))]);
    let z = |app: &mut App| super::tests::position(app).z;
    key(&mut app, KeyCode::KeyW, true);
    while z(&mut app) > -3.0 {
        run(&mut app, 1.0 / 60.0, 60.0);
    }
    key(&mut app, KeyCode::KeyW, false);
    run(&mut app, 0.5, 60.0);
    let player = entity(&app, PLAYER);
    app.world_mut().write_message(ActionRequest {
        target: player,
        component: "Transform".into(),
        action: "deactivate".into(),
        parameters: Default::default(),
    });
    run(&mut app, 1.0, 60.0);
    assert_eq!(score(&app), 11);
}

#[test]
fn on_start_runs_once_per_spawn_and_again_after_a_restart() {
    let rules = vec![rule(
        "Begin",
        json!({"op": "object.started"}),
        json!([add(1)]),
    )];
    let hidden = format!(
        r#"{{"id":"{}","name":"Hidden","parent":null,"active":false,"components":{{"Transform":{{}},"Logic":{}}}}}"#,
        id(WATCHER),
        sheet(rules.clone())
    );
    let first = object(
        ZONE,
        "First",
        [0.0, 5.0, 0.0],
        &format!(r#","Logic":{}"#, sheet(rules)),
    );
    let mut app = world(60.0, DEFAULTS, &[game(), first, hidden]);
    assert_eq!(score(&app), 2, "once each, the inactive object too");
    run(&mut app, 1.0, 60.0);
    assert_eq!(score(&app), 2, "only once");
    assert_eq!(stats(&app).runs, 2);
    let target = entity(&app, GAME);
    app.world_mut().write_message(ActionRequest {
        target,
        component: "GameFlow".into(),
        action: "restart".into(),
        parameters: [("delay".to_owned(), 0.0)].into_iter().collect(),
    });
    run(&mut app, 0.5, 60.0);
    assert_eq!(score(&app), 2, "the new objects started again");
    assert_eq!(stats(&app).runs, 4);
}

#[test]
fn an_unavailable_operation_skips_its_rule_and_the_others_run() {
    let rules = vec![
        rule(
            "Sound",
            json!({"op": "object.started"}),
            json!([{"op": "audio.play", "sound": "sounds/door.ogg"}, add(100)]),
        ),
        rule("Other", json!({"op": "object.started"}), json!([add(1)])),
    ];
    let first = object(
        ZONE,
        "First",
        [0.0, 5.0, 0.0],
        &format!(r#","Logic":{}"#, sheet(rules)),
    );
    let app = world(60.0, DEFAULTS, &[game(), first]);
    assert_eq!(score(&app), 1);
    assert_eq!(stats(&app).skipped, 1);
    assert_eq!(
        report(&app),
        ["First Rule “Sound”: It has a problem: it does not run until it is fixed."]
    );
}

// Filters on triggers and rules that run once (ADR 0015).

/// The player is on the player layer and tagged `hero`.
fn hero(app: &mut App) {
    let player = entity(app, PLAYER);
    app.world_mut()
        .entity_mut(player)
        .insert(super::world::Layer(
            engine_core::components::CollisionLayer::Player,
        ));
    super::tags::insert_tags(app.world_mut(), player, &json!({"names": ["hero"]}));
}

fn entered(filters: Value) -> Value {
    let mut when = json!({"op": "trigger.entered", "source": "self"});
    when.as_object_mut()
        .unwrap()
        .extend(filters.as_object().unwrap().clone());
    when
}

fn walk_in(app: &mut App, frame_hz: f64) {
    let z = |app: &mut App| super::tests::position(app).z;
    key(app, KeyCode::KeyW, true);
    while z(app) > -3.0 {
        run(app, 1.0 / frame_hz, frame_hz);
    }
    key(app, KeyCode::KeyW, false);
    run(app, 0.5, frame_hz);
}

#[test]
fn filters_choose_what_crosses_at_any_rate() {
    for frame_hz in [30.0, 60.0, 144.0] {
        let rules = vec![
            rule(
                "Player",
                entered(json!({"affects": "player"})),
                json!([add(1)]),
            ),
            rule(
                "Enemy",
                entered(json!({"affects": "enemy"})),
                json!([add(10)]),
            ),
            rule("Hero", entered(json!({"tag": "hero"})), json!([add(100)])),
            rule(
                "Ghost",
                entered(json!({"tag": "ghost"})),
                json!([add(1000)]),
            ),
            rule(
                "Both",
                entered(json!({"affects": "player", "tag": "hero"})),
                json!([add(10000)]),
            ),
            rule(
                "Out",
                json!({"op": "trigger.exited", "source": "self", "affects": "player", "tag": "hero"}),
                json!([add(100000)]),
            ),
        ];
        let mut app = world(frame_hz, DEFAULTS, &[game(), zone(rules)]);
        hero(&mut app);
        walk(&mut app, KeyCode::KeyW, 1.5, frame_hz);
        assert_eq!(score(&app), 110101, "{frame_hz} Hz");
        assert_eq!(stats(&app).errors, 0);
    }
}

#[test]
fn an_exit_is_filtered_by_what_the_visitor_was_when_it_entered() {
    let rules = || {
        vec![
            rule("In", entered(json!({"tag": "hero"})), json!([add(1)])),
            rule(
                "Out",
                json!({"op": "trigger.exited", "source": "self", "tag": "hero"}),
                json!([add(10)]),
            ),
        ]
    };
    // Its tag removed inside: it still leaves as a hero.
    let mut app = world(60.0, DEFAULTS, &[game(), zone(rules())]);
    hero(&mut app);
    walk_in(&mut app, 60.0);
    let player = entity(&app, PLAYER);
    app.world_mut()
        .entity_mut(player)
        .remove::<super::tags::Tagged>();
    walk(&mut app, KeyCode::KeyW, 1.0, 60.0);
    assert_eq!(score(&app), 11, "tag removed inside");
    // Destroyed inside: its Exit is filtered the same way.
    let mut app = world(60.0, DEFAULTS, &[game(), zone(rules())]);
    hero(&mut app);
    walk_in(&mut app, 60.0);
    let player = entity(&app, PLAYER);
    app.world_mut().despawn(player);
    run(&mut app, 1.0, 60.0);
    assert_eq!(score(&app), 11, "destroyed inside");
    // Deactivated inside.
    let mut app = world(60.0, DEFAULTS, &[game(), zone(rules())]);
    hero(&mut app);
    walk_in(&mut app, 60.0);
    let player = entity(&app, PLAYER);
    app.world_mut().write_message(ActionRequest {
        target: player,
        component: "Transform".into(),
        action: "deactivate".into(),
        parameters: Default::default(),
    });
    run(&mut app, 1.0, 60.0);
    assert_eq!(score(&app), 11, "deactivated inside");
}

const ARMED: &str = "0f000000-0000-4000-8000-000000000001";

/// A zone where Exit arms it and Enter adds 1 once, when armed.
fn once_zone() -> String {
    let sheet = json!({
        "schemaVersion": 1,
        "variables": [{"id": ARMED, "name": "Armed", "type": "bool", "default": false}],
        "rules": [
            {"id": engine_core::Uuid::new_v4().to_string(), "name": "Once", "once": true,
             "when": {"op": "trigger.entered", "source": "self"},
             "if": {"op": "compare", "left": {"variable": ARMED}, "operator": "eq", "right": {"value": true}},
             "do": [add(1)]},
            {"id": engine_core::Uuid::new_v4().to_string(), "name": "Arm",
             "when": {"op": "trigger.exited", "source": "self"},
             "do": [{"op": "variable.set", "variable": ARMED, "value": {"value": true}}]},
        ],
    });
    object(
        ZONE,
        "Zone",
        [0.0, 1.0, -3.0],
        &format!(
            r#","Collider":{{"shape":{{"box":{{"size":[10,2,1]}}}},"sensor":true}},"Logic":{sheet}"#
        ),
    )
}

#[test]
fn a_once_rule_runs_on_its_first_passing_event_only() {
    for frame_hz in [30.0, 60.0, 144.0] {
        let mut app = world(frame_hz, DEFAULTS, &[game(), once_zone()]);
        walk(&mut app, KeyCode::KeyW, 1.5, frame_hz);
        assert_eq!(
            score(&app),
            0,
            "{frame_hz} Hz: a false condition does not spend it"
        );
        walk(&mut app, KeyCode::KeyS, 1.5, frame_hz);
        assert_eq!(score(&app), 1, "{frame_hz} Hz: runs once armed");
        walk(&mut app, KeyCode::KeyW, 1.5, frame_hz);
        walk(&mut app, KeyCode::KeyS, 1.5, frame_hz);
        assert_eq!(score(&app), 1, "{frame_hz} Hz: never again");
    }
}

#[test]
fn restart_gives_a_once_rule_back() {
    let rules = vec![{
        let mut once = rule("Once", entered(json!({})), json!([add(1)]));
        once["once"] = json!(true);
        once
    }];
    let mut app = world(60.0, DEFAULTS, &[game(), zone(rules)]);
    walk(&mut app, KeyCode::KeyW, 1.5, 60.0);
    walk(&mut app, KeyCode::KeyS, 1.5, 60.0);
    assert_eq!(score(&app), 1);
    super::flow::restart(app.world_mut());
    run(&mut app, 0.5, 60.0);
    assert_eq!(score(&app), 0, "a new game");
    walk(&mut app, KeyCode::KeyW, 1.5, 60.0);
    assert_eq!(score(&app), 1, "once again in the new game");
}

#[test]
fn a_once_that_is_not_on_or_off_skips_its_rule() {
    let mut bad = rule("Bad", entered(json!({})), json!([add(1)]));
    bad["once"] = json!("yes");
    let mut app = world(
        60.0,
        DEFAULTS,
        &[
            game(),
            zone(vec![
                bad,
                rule("Good", entered(json!({})), json!([add(10)])),
            ]),
        ],
    );
    walk(&mut app, KeyCode::KeyW, 1.5, 60.0);
    assert_eq!(score(&app), 10);
    assert_eq!(report(&app).len(), 1, "{:?}", report(&app));
}
