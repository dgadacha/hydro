//! Game time (ADR 0012): Pause Game and Resume Game, real-time timers and
//! the time scale, in a real physics world.

use bevy::prelude::*;

use super::tests::{id, key, object, position, run, world};
use super::*;
use crate::scene::ObjectIndex;
use crate::simulation::SimulationStats;

const FLOW: u128 = 50;
const SCORE: u128 = 52;
const GAME_CLOCK: u128 = 53;
const REAL_CLOCK: u128 = 54;

fn entity(app: &App, n: u128) -> Entity {
    app.world().resource::<ObjectIndex>().get(id(n)).unwrap()
}

fn ask(app: &mut App, n: u128, component: &str, action: &str, parameter: Option<(&str, f32)>) {
    let target = entity(app, n);
    app.world_mut().write_message(ActionRequest {
        target,
        component: component.into(),
        action: action.into(),
        parameters: parameter
            .map(|(name, value)| (name.to_owned(), value))
            .into_iter()
            .collect(),
    });
}

fn state(app: &App) -> GameFlowState {
    *app.world().resource::<GameFlowState>()
}

fn timer(app: &App, n: u128) -> GameTimer {
    *app.world().get::<GameTimer>(entity(app, n)).unwrap()
}

fn score(app: &App) -> i64 {
    app.world()
        .get::<Score>(entity(app, SCORE))
        .unwrap()
        .value()
}

/// Game Flow, a score, a game timer and a real-time timer of `seconds`,
/// both stopped.
fn game(frame_hz: f64, seconds: f32) -> App {
    let flow = object(FLOW, "Game", [0.0, 0.0, 0.0], r#","GameFlow":{}"#);
    let score = object(SCORE, "Score", [0.0, 0.0, 0.0], r#","Score":{}"#);
    let clock = |n, name, clock: &str| {
        object(
            n,
            name,
            [0.0, 0.0, 0.0],
            &format!(r#","Timer":{{"duration":{seconds},"autoStart":false,"clock":"{clock}"}}"#),
        )
    };
    world(
        frame_hz,
        "{}",
        &[
            flow,
            score,
            clock(GAME_CLOCK, "Game clock", "game"),
            clock(REAL_CLOCK, "Real clock", "real"),
        ],
    )
}

#[test]
fn a_paused_game_stops_game_timers_and_keeps_real_time_ones() {
    for frame_hz in [30.0, 60.0, 144.0] {
        let mut app = game(frame_hz, 1.0);
        ask(&mut app, FLOW, "GameFlow", "pause", None);
        ask(&mut app, GAME_CLOCK, "Timer", "start", None);
        ask(&mut app, REAL_CLOCK, "Timer", "start", None);
        run(&mut app, 0.2, frame_hz);
        assert!(state(&app).is_paused(), "{frame_hz} Hz");
        let ticks = app.world().resource::<SimulationStats>().fixed_ticks;
        run(&mut app, 1.0, frame_hz);
        assert!(
            timer(&app, REAL_CLOCK).is_finished(),
            "{frame_hz} Hz: real time goes on"
        );
        let game_clock = timer(&app, GAME_CLOCK);
        assert!(
            !game_clock.is_finished() && game_clock.time() > 0.9,
            "{frame_hz} Hz: game time stopped"
        );
        assert_eq!(
            app.world().resource::<SimulationStats>().fixed_ticks,
            ticks,
            "{frame_hz} Hz: no fixed step"
        );
        ask(&mut app, FLOW, "GameFlow", "resume", None);
        run(&mut app, 1.1, frame_hz);
        assert!(!state(&app).is_paused());
        assert!(
            timer(&app, GAME_CLOCK).is_finished(),
            "{frame_hz} Hz: game time again"
        );
    }
}

#[test]
fn what_is_asked_with_pause_still_happens_and_pause_then_resume_runs_on() {
    for frame_hz in [30.0, 60.0, 144.0] {
        let mut app = game(frame_hz, 1.0);
        ask(&mut app, SCORE, "Score", "add", Some(("amount", 5.0)));
        ask(&mut app, FLOW, "GameFlow", "pause", None);
        run(&mut app, 0.5, frame_hz);
        assert_eq!(
            score(&app),
            5,
            "{frame_hz} Hz: the add asked with the pause"
        );
        assert!(state(&app).is_paused());
        // Asked while paused: it waits for the game to run again.
        ask(&mut app, SCORE, "Score", "add", Some(("amount", 1.0)));
        run(&mut app, 0.5, frame_hz);
        assert_eq!(score(&app), 5, "{frame_hz} Hz: nothing runs while paused");
        ask(&mut app, FLOW, "GameFlow", "resume", None);
        run(&mut app, 0.2, frame_hz);
        assert_eq!(score(&app), 6, "{frame_hz} Hz: applied after Resume");

        let mut app = game(frame_hz, 1.0);
        ask(&mut app, FLOW, "GameFlow", "pause", None);
        ask(&mut app, FLOW, "GameFlow", "resume", None);
        run(&mut app, 0.5, frame_hz);
        assert!(
            !state(&app).is_paused(),
            "{frame_hz} Hz: Pause then Resume runs on"
        );
    }
}

#[test]
fn pause_end_and_studio_pause_are_lifted_each_by_its_own_resume() {
    let mut app = game(60.0, 1.0);
    ask(&mut app, FLOW, "GameFlow", "end", None);
    run(&mut app, 0.1, 60.0);
    ask(&mut app, FLOW, "GameFlow", "resume", None);
    run(&mut app, 0.1, 60.0);
    assert!(state(&app).is_ended(), "Resume does not lift End Game");

    let mut app = game(60.0, 1.0);
    ask(&mut app, FLOW, "GameFlow", "pause", None);
    ask(&mut app, REAL_CLOCK, "Timer", "start", None);
    run(&mut app, 0.1, 60.0);
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    run(&mut app, 0.5, 60.0);
    let held = timer(&app, REAL_CLOCK).time();
    run(&mut app, 0.5, 60.0);
    assert_eq!(
        timer(&app, REAL_CLOCK).time(),
        held,
        "Studio's Pause stops real-time timers"
    );
    app.world_mut().resource_mut::<Time<Virtual>>().unpause();
    run(&mut app, 0.1, 60.0);
    assert!(
        state(&app).is_paused(),
        "Studio's Resume does not lift the game's pause"
    );
    assert!(timer(&app, REAL_CLOCK).time() < held, "counting again");
}

#[test]
fn restart_lifts_the_pause_and_the_time_scale() {
    let mut app = game(60.0, 1.0);
    ask(
        &mut app,
        FLOW,
        "GameFlow",
        "setTimeScale",
        Some(("scale", 0.5)),
    );
    ask(&mut app, FLOW, "GameFlow", "pause", None);
    run(&mut app, 0.2, 60.0);
    assert!(state(&app).is_paused());
    assert_eq!(state(&app).time_scale(), 0.5);
    ask(&mut app, FLOW, "GameFlow", "restart", Some(("delay", 0.0)));
    run(&mut app, 0.2, 60.0);
    assert!(!state(&app).is_paused());
    assert_eq!(state(&app).time_scale(), 1.0);
    assert_eq!(
        app.world().resource::<Time<Virtual>>().relative_speed(),
        1.0
    );
}

#[test]
fn the_time_scale_slows_and_speeds_game_time_only() {
    for frame_hz in [30.0, 60.0, 144.0] {
        for (scale, finishes_after) in [(0.5_f32, 2.0_f64), (2.0, 0.5)] {
            let mut app = game(frame_hz, 1.0);
            ask(
                &mut app,
                FLOW,
                "GameFlow",
                "setTimeScale",
                Some(("scale", scale)),
            );
            run(&mut app, 1.0 / frame_hz, frame_hz);
            ask(&mut app, GAME_CLOCK, "Timer", "start", None);
            ask(&mut app, REAL_CLOCK, "Timer", "start", None);
            run(&mut app, finishes_after * 0.9, frame_hz);
            assert!(
                !timer(&app, GAME_CLOCK).is_finished(),
                "{frame_hz} Hz × {scale}: too early"
            );
            run(&mut app, finishes_after * 0.2, frame_hz);
            assert!(
                timer(&app, GAME_CLOCK).is_finished(),
                "{frame_hz} Hz × {scale}: on time"
            );
            assert_eq!(
                timer(&app, REAL_CLOCK).is_finished(),
                finishes_after * 1.1 >= 1.0,
                "{frame_hz} Hz × {scale}: real time is not scaled"
            );
        }
    }
}

#[test]
fn a_fast_time_scale_never_runs_more_than_four_steps_a_frame() {
    let mut app = game(30.0, 1.0);
    ask(
        &mut app,
        FLOW,
        "GameFlow",
        "setTimeScale",
        Some(("scale", 4.0)),
    );
    run(&mut app, 0.2, 30.0);
    // A stall of half a second.
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(500),
    ));
    for _ in 0..3 {
        let before = app.world().resource::<SimulationStats>().fixed_ticks;
        app.update();
        let ticks = app.world().resource::<SimulationStats>().fixed_ticks - before;
        assert!(ticks <= 4, "{ticks} steps in one frame");
    }
}

#[test]
fn a_time_scale_is_kept_in_range_and_a_wrong_one_ignored() {
    let mut app = game(60.0, 1.0);
    for (asked, kept) in [
        (100.0, 4.0),
        (0.0, 0.1),
        (-3.0, 0.1),
        (f32::NAN, 0.1),
        (1.5, 1.5),
    ] {
        ask(
            &mut app,
            FLOW,
            "GameFlow",
            "setTimeScale",
            Some(("scale", asked)),
        );
        run(&mut app, 0.05, 60.0);
        assert_eq!(state(&app).time_scale(), kept, "asked {asked}");
    }
}

#[test]
fn a_key_released_during_the_pause_does_not_walk_on_after_it() {
    let mut app = game(60.0, 1.0);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 0.3, 60.0);
    ask(&mut app, FLOW, "GameFlow", "pause", None);
    run(&mut app, 0.2, 60.0);
    key(&mut app, KeyCode::KeyW, false);
    run(&mut app, 0.5, 60.0);
    ask(&mut app, FLOW, "GameFlow", "resume", None);
    run(&mut app, 0.5, 60.0);
    let stopped = position(&mut app);
    run(&mut app, 1.0, 60.0);
    assert!(
        (position(&mut app) - stopped).length() < 0.01,
        "the player kept walking"
    );
}

/// The manual's short pause, through links: each point scored pauses the
/// game, resets and starts a real-time timer of 0.3 s that resumes it.
#[test]
fn a_short_pause_made_with_links_works_every_time() {
    const THAW: u128 = 55;
    let flow = object(FLOW, "Game", [0.0, 0.0, 0.0], r#","GameFlow":{}"#);
    let links = |list: &str| format!(r#","Bindings":{{"links":[{list}]}}"#);
    let to = |n: u128, component: &str, action: &str| {
        format!(
            r#"{{"component":"{{C}}","event":"{{E}}","target":"{}","targetComponent":"{component}","action":"{action}"}}"#,
            id(n)
        )
    };
    let on = |component: &str, event: &str, link: String| {
        link.replace("{C}", component).replace("{E}", event)
    };
    let score = object(
        SCORE,
        "Score",
        [0.0, 0.0, 0.0],
        &format!(
            r#","Score":{{}}{}"#,
            links(
                &[
                    on("Score", "changed", to(FLOW, "GameFlow", "pause")),
                    on("Score", "changed", to(THAW, "Timer", "reset")),
                    on("Score", "changed", to(THAW, "Timer", "start")),
                ]
                .join(",")
            )
        ),
    );
    let thaw = object(
        THAW,
        "Thaw",
        [0.0, 0.0, 0.0],
        &format!(
            r#","Timer":{{"duration":0.3,"autoStart":false,"clock":"real"}}{}"#,
            links(&on("Timer", "finished", to(FLOW, "GameFlow", "resume")))
        ),
    );
    let mut app = world(60.0, "{}", &[flow, score, thaw]);
    for round in 1..=2 {
        ask(&mut app, SCORE, "Score", "add", Some(("amount", 1.0)));
        run(&mut app, 0.15, 60.0);
        assert!(state(&app).is_paused(), "round {round}: paused");
        run(&mut app, 0.3, 60.0);
        assert!(!state(&app).is_paused(), "round {round}: resumed by Thaw");
    }
}

#[test]
fn a_key_tapped_during_the_pause_is_not_played_after_it() {
    let mut app = game(60.0, 1.0);
    let ground = position(&mut app).y;
    ask(&mut app, FLOW, "GameFlow", "pause", None);
    run(&mut app, 0.2, 60.0);
    key(&mut app, KeyCode::Space, true);
    run(&mut app, 0.1, 60.0);
    key(&mut app, KeyCode::Space, false);
    run(&mut app, 0.1, 60.0);
    ask(&mut app, FLOW, "GameFlow", "resume", None);
    run(&mut app, 0.5, 60.0);
    assert!(
        (position(&mut app).y - ground).abs() < 0.05,
        "the player jumped after the pause"
    );
}

#[test]
fn the_restart_delay_follows_the_time_scale() {
    let mut app = game(60.0, 1.0);
    ask(
        &mut app,
        FLOW,
        "GameFlow",
        "setTimeScale",
        Some(("scale", 0.5)),
    );
    run(&mut app, 0.05, 60.0);
    ask(&mut app, FLOW, "GameFlow", "restart", Some(("delay", 1.0)));
    run(&mut app, 1.5, 60.0);
    assert!(
        state(&app).restart_in().is_some(),
        "half speed: 1 s of delay takes 2 s"
    );
    run(&mut app, 0.7, 60.0);
    assert_eq!(state(&app).restart_in(), None, "restarted");
}

// Real-time Waits (ADR 0014).

const DONE: &str = "0e000000-0000-4000-8000-000000000001";

/// Game Flow with On Start rules: `start` actions, then a game-time Wait of
/// `seconds` that sets Done to 1, and a real-time one that adds 10 to it.
/// The world has already run 0.5 s when it is returned.
fn waits(frame_hz: f64, seconds: f64, start: serde_json::Value) -> App {
    use serde_json::json;
    let set =
        |value: i64| json!({"op": "variable.add", "variable": DONE, "value": {"value": value}});
    let wait = |clock: &str| json!({"op": "wait", "seconds": {"value": seconds}, "clock": clock});
    let rule = |name: &str, actions: serde_json::Value| {
        json!({"id": engine_core::Uuid::new_v4().to_string(), "name": name,
               "when": {"op": "object.started"}, "do": actions})
    };
    let sheet = json!({
        "schemaVersion": 1,
        "variables": [{"id": DONE, "name": "Done", "type": "int", "default": 0}],
        "rules": [
            rule("Start", start),
            rule("Game wait", json!([wait("game"), set(1)])),
            rule("Real wait", json!([wait("real"), set(10)])),
        ],
    });
    world(
        frame_hz,
        "{}",
        &[object(
            FLOW,
            "Game",
            [0.0, 0.0, 0.0],
            &format!(r#","GameFlow":{{}},"Logic":{sheet}"#),
        )],
    )
}

fn done(app: &App) -> i64 {
    app.world()
        .get::<LogicSheet>(entity(app, FLOW))
        .unwrap()
        .value(engine_core::Uuid::parse_str(DONE).unwrap())
        .and_then(serde_json::Value::as_i64)
        .unwrap()
}

fn flow(action: &str) -> serde_json::Value {
    serde_json::json!({"op": "component.action", "target": "self", "component": "GameFlow",
                       "action": action, "parameters": {}})
}

#[test]
fn a_real_time_wait_goes_on_while_the_game_is_paused() {
    for frame_hz in [30.0, 60.0, 144.0] {
        let mut app = waits(frame_hz, 1.0, serde_json::json!([flow("pause")]));
        run(&mut app, 0.4, frame_hz);
        assert_eq!(done(&app), 0, "{frame_hz} Hz: not yet");
        run(&mut app, 0.2, frame_hz);
        assert_eq!(done(&app), 10, "{frame_hz} Hz: real time went on");
        run(&mut app, 2.0, frame_hz);
        assert_eq!(done(&app), 10, "{frame_hz} Hz: game time held");
        assert!(state(&app).is_paused());
    }
}

#[test]
fn a_real_time_wait_resumes_a_paused_game() {
    use serde_json::json;
    for frame_hz in [30.0, 60.0, 144.0] {
        let mut app = waits(
            frame_hz,
            5.0,
            json!([flow("pause"), {"op": "wait", "seconds": {"value": 1.0}, "clock": "real"}, flow("resume")]),
        );
        run(&mut app, 0.4, frame_hz);
        assert!(state(&app).is_paused(), "{frame_hz} Hz: paused");
        run(&mut app, 0.3, frame_hz);
        assert!(!state(&app).is_paused(), "{frame_hz} Hz: resumed");
    }
}

#[test]
fn a_real_time_wait_ignores_the_time_scale_and_stops_with_studio() {
    use serde_json::json;
    let start = json!([{"op": "component.action", "target": "self", "component": "GameFlow",
                        "action": "setTimeScale", "parameters": {"scale": {"value": 0.5}}}]);
    let mut app = waits(60.0, 1.0, start);
    run(&mut app, 0.6, 60.0);
    assert_eq!(done(&app), 10, "real time is not slowed");
    run(&mut app, 1.2, 60.0);
    assert_eq!(done(&app), 11, "game time at half speed: 2 s");

    let mut app = waits(60.0, 1.0, json!([]));
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    run(&mut app, 1.0, 60.0);
    assert_eq!(done(&app), 0, "nothing counts while Studio pauses");
    app.world_mut().resource_mut::<Time<Virtual>>().unpause();
    run(&mut app, 0.6, 60.0);
    assert_eq!(done(&app), 11);
}

#[test]
fn a_wait_with_an_unknown_clock_skips_its_rule() {
    let mut app = waits(
        60.0,
        0.1,
        serde_json::json!([{"op": "wait", "seconds": {"value": 0.1}, "clock": "wall"}]),
    );
    run(&mut app, 0.5, 60.0);
    assert_eq!(done(&app), 11, "the other rules run");
    let report = app.world().resource::<LogicReport>();
    assert_eq!(report.0.len(), 1, "{report:?}");
}
