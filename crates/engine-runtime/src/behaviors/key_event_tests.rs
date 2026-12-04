//! Key Pressed and Key Released in rules (ADR 0013): edges of actions,
//! the state of the game they fire in, and Studio's pause.

use bevy::prelude::*;
use serde_json::{Value, json};

use super::tests::{id, key, object, run, world};
use super::*;
use crate::scene::ObjectIndex;

const GAME: u128 = 60;
const COUNT: &str = "0d000000-0000-4000-8000-000000000001";

fn entity(app: &App) -> Entity {
    app.world().resource::<ObjectIndex>().get(id(GAME)).unwrap()
}

fn count(app: &App) -> i64 {
    app.world()
        .get::<LogicSheet>(entity(app))
        .unwrap()
        .value(engine_core::Uuid::parse_str(COUNT).unwrap())
        .and_then(Value::as_i64)
        .unwrap()
}

fn score(app: &App) -> i64 {
    app.world().get::<Score>(entity(app)).unwrap().value()
}

fn state(app: &App) -> GameFlowState {
    *app.world().resource::<GameFlowState>()
}

fn on_key(op: &str, action: &str, during: Option<&str>, actions: Value) -> Value {
    let mut when = json!({"op": op, "action": action});
    if let Some(during) = during {
        when["while"] = json!(during);
    }
    json!({"id": engine_core::Uuid::new_v4().to_string(), "name": format!("{op} {action}"),
           "when": when, "do": actions})
}

fn add(amount: i64) -> Value {
    json!({"op": "variable.add", "variable": COUNT, "value": {"value": amount}})
}

fn ask(action: &str) -> Value {
    json!({"op": "component.action", "target": id(GAME).to_string(), "component": "GameFlow",
           "action": action, "parameters": {}})
}

fn add_score() -> Value {
    json!({"op": "component.action", "target": id(GAME).to_string(), "component": "Score",
           "action": "add", "parameters": {"amount": {"value": 1}}})
}

/// Game Flow, a score and a sheet of these rules with one counter.
fn game(frame_hz: f64, rules: Vec<Value>) -> App {
    let sheet = json!({
        "schemaVersion": 1,
        "variables": [{"id": COUNT, "name": "Count", "type": "int", "default": 0}],
        "rules": rules,
    });
    let game = object(
        GAME,
        "Game",
        [0.0, 0.0, 0.0],
        &format!(r#","GameFlow":{{}},"Score":{{}},"Logic":{sheet}"#),
    );
    let mut app = world(frame_hz, "{}", &[game]);
    run(&mut app, 0.1, frame_hz);
    app
}

fn tap(app: &mut App, code: KeyCode, frame_hz: f64) {
    key(app, code, true);
    app.update();
    key(app, code, false);
    run(app, 0.1, frame_hz);
}

/// The pause menu of a game: P pauses while it runs, the same P resumes
/// while it is paused, with no variable.
fn pause_menu() -> Vec<Value> {
    vec![
        on_key("input.pressed", "pause", None, json!([ask("pause")])),
        on_key(
            "input.pressed",
            "pause",
            Some("paused"),
            json!([ask("resume")]),
        ),
        on_key("input.pressed", "pause", Some("always"), json!([add(1)])),
    ]
}

#[test]
fn one_key_pauses_the_game_and_the_same_key_resumes_it() {
    for frame_hz in [30.0, 60.0, 144.0] {
        let mut app = game(frame_hz, pause_menu());
        tap(&mut app, KeyCode::KeyP, frame_hz);
        assert!(state(&app).is_paused(), "{frame_hz} Hz: paused");
        assert_eq!(count(&app), 1, "{frame_hz} Hz: one press, one event");
        run(&mut app, 0.5, frame_hz);
        assert!(state(&app).is_paused(), "{frame_hz} Hz: stays paused");
        tap(&mut app, KeyCode::KeyP, frame_hz);
        assert!(!state(&app).is_paused(), "{frame_hz} Hz: resumed");
        assert_eq!(count(&app), 2, "{frame_hz} Hz");
        // Held down, it does not repeat.
        key(&mut app, KeyCode::KeyP, true);
        run(&mut app, 0.5, frame_hz);
        assert_eq!(count(&app), 3, "{frame_hz} Hz: no repeat");
        assert!(state(&app).is_paused(), "{frame_hz} Hz");
    }
}

#[test]
fn an_action_goes_down_with_its_first_key_and_up_with_its_last() {
    let mut app = game(
        60.0,
        vec![
            on_key("input.pressed", "crouch", None, json!([add(1)])),
            on_key("input.released", "crouch", None, json!([add(10)])),
        ],
    );
    key(&mut app, KeyCode::KeyC, true);
    app.update();
    key(&mut app, KeyCode::ControlLeft, true);
    app.update();
    key(&mut app, KeyCode::KeyC, false);
    app.update();
    assert_eq!(count(&app), 1, "two keys of one action: one Pressed");
    key(&mut app, KeyCode::ControlLeft, false);
    app.update();
    assert_eq!(count(&app), 11, "Released with the last key");
}

#[test]
fn a_tap_within_one_frame_says_pressed_then_released() {
    let set =
        |value: i64| json!({"op": "variable.set", "variable": COUNT, "value": {"value": value}});
    let mut app = game(
        60.0,
        vec![
            on_key("input.released", "jump", None, json!([add(10)])),
            on_key("input.pressed", "jump", None, json!([set(1)])),
        ],
    );
    key(&mut app, KeyCode::Space, true);
    key(&mut app, KeyCode::Space, false);
    app.update();
    assert_eq!(count(&app), 11, "Pressed, then Released");
}

#[test]
fn a_lost_keyboard_releases_held_actions() {
    let mut app = game(
        60.0,
        vec![on_key("input.released", "sprint", None, json!([add(1)]))],
    );
    key(&mut app, KeyCode::ShiftLeft, true);
    app.update();
    input::release_all_keys(app.world_mut());
    app.update();
    assert_eq!(count(&app), 1);
}

#[test]
fn the_state_of_the_game_chooses_which_key_events_fire() {
    let mut app = game(
        60.0,
        vec![
            on_key("input.pressed", "jump", None, json!([add(1)])),
            on_key("input.pressed", "jump", Some("paused"), json!([add(10)])),
            on_key("input.pressed", "jump", Some("always"), json!([add(100)])),
            on_key("input.pressed", "interact", None, json!([ask("end")])),
            on_key("input.pressed", "pause", None, json!([ask("pause")])),
            on_key(
                "input.pressed",
                "pause",
                Some("paused"),
                json!([ask("resume")]),
            ),
        ],
    );
    tap(&mut app, KeyCode::Space, 60.0);
    assert_eq!(count(&app), 101, "running");
    tap(&mut app, KeyCode::KeyP, 60.0);
    tap(&mut app, KeyCode::Space, 60.0);
    assert_eq!(count(&app), 211, "paused");
    tap(&mut app, KeyCode::KeyP, 60.0);
    tap(&mut app, KeyCode::KeyE, 60.0);
    assert!(state(&app).is_ended());
    tap(&mut app, KeyCode::Space, 60.0);
    assert_eq!(count(&app), 311, "ended: only Always");
}

#[test]
fn what_keys_ask_during_the_pause_happens_at_resume() {
    let mut app = game(
        60.0,
        vec![
            on_key("input.pressed", "pause", None, json!([ask("pause")])),
            on_key(
                "input.pressed",
                "pause",
                Some("paused"),
                json!([ask("resume")]),
            ),
            on_key(
                "input.pressed",
                "jump",
                Some("paused"),
                json!([add_score()]),
            ),
        ],
    );
    tap(&mut app, KeyCode::KeyP, 60.0);
    for _ in 0..5 {
        tap(&mut app, KeyCode::Space, 60.0);
    }
    assert_eq!(score(&app), 0, "nothing runs while paused");
    tap(&mut app, KeyCode::KeyP, 60.0);
    assert_eq!(score(&app), 5, "five presses, five actions at Resume");
}

#[test]
fn keys_say_nothing_while_studio_pauses() {
    let mut app = game(
        60.0,
        vec![
            on_key("input.pressed", "pause", Some("always"), json!([add(1)])),
            on_key("input.pressed", "jump", Some("always"), json!([add(10)])),
        ],
    );
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    tap(&mut app, KeyCode::KeyP, 60.0);
    key(&mut app, KeyCode::Space, true);
    run(&mut app, 0.1, 60.0);
    assert_eq!(count(&app), 0, "nothing during Studio's pause");
    app.world_mut().resource_mut::<Time<Virtual>>().unpause();
    run(&mut app, 0.1, 60.0);
    assert_eq!(
        count(&app),
        10,
        "a key still held says Pressed when it goes on"
    );
}

#[test]
fn every_key_action_of_rules_has_keys() {
    let map = ActionMap::default();
    for (action, _) in engine_core::logic::KEY_ACTIONS {
        assert!(
            map.keys(action).is_some_and(|keys| !keys.is_empty()),
            "{action}"
        );
    }
    assert!(
        !map.pause.contains(&KeyCode::Escape),
        "Escape frees the pointer"
    );
}
