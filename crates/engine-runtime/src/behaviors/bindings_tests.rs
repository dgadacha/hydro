//! Links between behaviors in a real physics world: a character walks
//! into things, and what is linked to them happens, once.

use std::collections::BTreeSet;

use bevy::prelude::*;
use engine_core::catalog;

use super::bindings::{ACTIONS, EVENTS, MAX_ACTIONS_PER_FRAME};
use super::tests::{PLAYER, count, id, key, object, player, position, run, world, zone};
use super::world::Respawned;
use super::*;
use crate::scene::ObjectIndex;

const GAME: u128 = 30;
const CLOCK: u128 = 31;

/// A player with health, as the motor argument of the test world.
fn with_health(health: &str) -> String {
    format!(r#"{{}},"Health":{health}"#)
}

/// `"Bindings": {...}` with these links, to put after a component.
fn links(links: &[String]) -> String {
    format!(r#""Bindings":{{"links":[{}]}}"#, links.join(","))
}

fn link(
    component: &str,
    event: &str,
    target: u128,
    to: &str,
    action: &str,
    parameters: &str,
) -> String {
    format!(
        r#"{{"component":"{component}","event":"{event}","target":"{}","targetComponent":"{to}","action":"{action}","parameters":{parameters}}}"#,
        id(target)
    )
}

fn entity(app: &App, n: u128) -> Entity {
    app.world().resource::<ObjectIndex>().get(id(n)).unwrap()
}

fn health(app: &App) -> f32 {
    app.world().get::<Health>(player(app)).unwrap().current()
}

fn score(app: &App) -> i64 {
    app.world().get::<Score>(entity(app, GAME)).unwrap().value()
}

fn stats(app: &App) -> BindingStats {
    *app.world().resource::<BindingStats>()
}

/// Walks forward until the character is put back at its start, then lets go.
fn walk_into_the_zone(app: &mut App, frame_hz: f64) {
    key(app, KeyCode::KeyW, true);
    for _ in 0..(5.0 * frame_hz) as u32 {
        app.update();
        if count::<Respawned>(app) > 0 {
            break;
        }
    }
    key(app, KeyCode::KeyW, false);
    run(app, 0.5, frame_hz);
}

#[test]
fn the_catalog_declares_exactly_what_the_game_announces_and_runs() {
    let mut events = BTreeSet::new();
    let mut actions = BTreeSet::new();
    for info in catalog::components() {
        events.extend(info.events.iter().map(|event| (info.name, event.id)));
        actions.extend(info.actions.iter().map(|action| (info.name, action.id)));
    }
    // Both ways: nothing offered in the editor that does nothing, and
    // nothing the game can do that the editor cannot link.
    assert_eq!(events, EVENTS.iter().copied().collect());
    assert_eq!(actions, ACTIONS.iter().copied().collect());
}

#[test]
fn an_event_runs_its_action_once_whatever_the_picture_rate() {
    for frame_hz in [30.0, 60.0, 120.0, 144.0] {
        // Entering the pit costs 25 health.
        let pit = zone(
            11,
            "Pit",
            [0.0, 1.0, -4.0],
            [20.0, 2.0, 1.0],
            &format!(
                r#""KillZone":{{}},{}"#,
                links(&[link(
                    "KillZone",
                    "entered",
                    PLAYER,
                    "Health",
                    "damage",
                    r#"{"amount":25}"#
                )])
            ),
        );
        let mut app = world(frame_hz, &with_health("{}"), &[pit]);
        walk_into_the_zone(&mut app, frame_hz);
        assert_eq!(health(&app), 75.0, "{frame_hz} Hz");
        assert_eq!(stats(&app).asked, 1, "{frame_hz} Hz");
        assert!(
            position(&mut app).z > -1.0,
            "put back at the start as before"
        );
    }
}

#[test]
fn a_checkpoint_can_heal_and_several_links_run_in_their_order() {
    // Reaching the checkpoint heals 20, then takes 5: 50 + 20 - 5.
    let checkpoint = zone(
        11,
        "Checkpoint",
        [0.0, 1.0, -4.0],
        [20.0, 2.0, 1.0],
        &format!(
            r#""Checkpoint":{{}},{}"#,
            links(&[
                link(
                    "Checkpoint",
                    "reached",
                    PLAYER,
                    "Health",
                    "heal",
                    r#"{"amount":20}"#
                ),
                link(
                    "Checkpoint",
                    "reached",
                    PLAYER,
                    "Health",
                    "damage",
                    r#"{"amount":5}"#
                ),
            ])
        ),
    );
    let mut app = world(60.0, &with_health(r#"{"initial":50}"#), &[checkpoint]);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 2.0, 60.0);
    key(&mut app, KeyCode::KeyW, false);
    run(&mut app, 0.5, 60.0);
    assert_eq!(health(&app), 65.0);
    assert_eq!(stats(&app).asked, 2);
}

#[test]
fn a_coin_is_collected_once_and_a_chain_of_links_follows() {
    // Coin -> Score.add(1) and Health.heal(10). Score.changed -> Timer.stop.
    let coin = zone(
        11,
        "Coin",
        [0.0, 1.0, -4.0],
        [1.0, 2.0, 1.0],
        &format!(
            r#""Collectible":{{}},{}"#,
            links(&[
                link(
                    "Collectible",
                    "collected",
                    GAME,
                    "Score",
                    "add",
                    r#"{"amount":1}"#
                ),
                link(
                    "Collectible",
                    "collected",
                    PLAYER,
                    "Health",
                    "heal",
                    r#"{"amount":10}"#
                ),
            ])
        ),
    );
    let game = object(
        GAME,
        "Game",
        [0.0, 5.0, 0.0],
        &format!(
            r#","Score":{{"initial":3}},{}"#,
            links(&[link("Score", "changed", CLOCK, "Timer", "stop", "{}")])
        ),
    );
    let clock = object(
        CLOCK,
        "Clock",
        [0.0, 5.0, 0.0],
        r#","Timer":{"duration":600}"#,
    );
    let mut app = world(
        60.0,
        &with_health(r#"{"initial":50}"#),
        &[coin, game, clock],
    );
    assert_eq!(score(&app), 3);
    assert!(
        app.world()
            .get::<GameTimer>(entity(&app, CLOCK))
            .unwrap()
            .is_running()
    );

    // Through the coin, to the far side, and back through where it was.
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 2.0, 60.0);
    key(&mut app, KeyCode::KeyW, false);
    assert!(position(&mut app).z < -6.0);
    key(&mut app, KeyCode::KeyS, true);
    run(&mut app, 2.0, 60.0);
    key(&mut app, KeyCode::KeyS, false);
    run(&mut app, 0.2, 60.0);

    assert_eq!(score(&app), 4, "collected once");
    assert_eq!(health(&app), 60.0);
    let coin = entity(&app, 11);
    assert!(app.world().get::<Collectible>(coin).unwrap().is_collected());
    assert_eq!(
        app.world().get::<Visibility>(coin),
        Some(&Visibility::Hidden)
    );
    // The score changed, so its own link stopped the clock.
    let clock = app.world().get::<GameTimer>(entity(&app, CLOCK)).unwrap();
    assert!(!clock.is_running() && !clock.is_finished());
    assert_eq!(stats(&app).asked, 3);
}

#[test]
fn a_collectible_that_is_not_consumed_stays_but_still_counts_once() {
    let coin = zone(
        11,
        "Switch",
        [0.0, 1.0, -4.0],
        [1.0, 2.0, 1.0],
        &format!(
            r#""Collectible":{{"consume":false}},{}"#,
            links(&[link(
                "Collectible",
                "collected",
                GAME,
                "Score",
                "add",
                r#"{"amount":2.6}"#
            )])
        ),
    );
    let game = object(GAME, "Game", [0.0, 5.0, 0.0], r#","Score":{}"#);
    let mut app = world(60.0, "{}", &[coin, game]);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 2.0, 60.0);
    key(&mut app, KeyCode::KeyW, false);
    key(&mut app, KeyCode::KeyS, true);
    run(&mut app, 2.0, 60.0);
    key(&mut app, KeyCode::KeyS, false);
    run(&mut app, 0.2, 60.0);
    // A score is a whole number: 2.6 adds 3.
    assert_eq!(score(&app), 3);
    assert_ne!(
        app.world().get::<Visibility>(entity(&app, 11)),
        Some(&Visibility::Hidden)
    );
}

#[test]
fn a_timer_finishes_once_on_time_whatever_the_picture_rate() {
    for frame_hz in [30.0, 60.0, 120.0, 144.0] {
        let clock = object(
            CLOCK,
            "Clock",
            [0.0, 5.0, 0.0],
            &format!(
                r#","Timer":{{"duration":1}},{}"#,
                links(&[link(
                    "Timer",
                    "finished",
                    GAME,
                    "Score",
                    "add",
                    r#"{"amount":10}"#
                )])
            ),
        );
        let game = object(GAME, "Game", [0.0, 5.0, 0.0], r#","Score":{}"#);
        // The test world already ran half a second to settle.
        let mut app = world(frame_hz, "{}", &[clock, game]);
        assert_eq!(score(&app), 0, "{frame_hz} Hz: not yet");
        let shown = live_values(app.world_mut());
        let left = shown[id(CLOCK).to_string()]["Timer"]["time"]
            .as_f64()
            .unwrap();
        assert!((left - 0.5).abs() < 0.06, "{frame_hz} Hz: {left} s left");
        run(&mut app, 0.4, frame_hz);
        assert_eq!(score(&app), 0, "{frame_hz} Hz: not yet at 0.9 s");
        run(&mut app, 0.25, frame_hz);
        assert_eq!(score(&app), 10, "{frame_hz} Hz: done at 1 s");
        run(&mut app, 2.0, frame_hz);
        assert_eq!(score(&app), 10, "{frame_hz} Hz: once");
        let timer = app.world().get::<GameTimer>(entity(&app, CLOCK)).unwrap();
        assert!(timer.is_finished() && !timer.is_running() && timer.time() == 0.0);
    }
}

/// Sends an action the way a link does.
fn ask(app: &mut App, target: Entity, component: &str, action: &str, amount: Option<f32>) {
    app.world_mut().write_message(ActionRequest {
        target,
        component: component.into(),
        action: action.into(),
        parameters: amount
            .map(|amount| ("amount".to_owned(), amount))
            .into_iter()
            .collect(),
    });
}

#[test]
fn timer_actions_start_stop_and_reset() {
    let clock = object(
        CLOCK,
        "Clock",
        [0.0, 5.0, 0.0],
        r#","Timer":{"duration":2,"mode":"elapsed","autoStart":false}"#,
    );
    let mut app = world(60.0, "{}", &[clock]);
    let target = entity(&app, CLOCK);
    let timer = |app: &App| *app.world().get::<GameTimer>(target).unwrap();
    assert!(!timer(&app).is_running() && timer(&app).time() == 0.0);
    ask(&mut app, target, "Timer", "start", None);
    run(&mut app, 1.0, 60.0);
    assert!(timer(&app).is_running() && (timer(&app).time() - 1.0).abs() < 0.05);
    ask(&mut app, target, "Timer", "stop", None);
    run(&mut app, 1.0, 60.0);
    assert!(
        !timer(&app).is_running() && (timer(&app).time() - 1.0).abs() < 0.05,
        "kept"
    );
    ask(&mut app, target, "Timer", "start", None);
    run(&mut app, 1.5, 60.0);
    assert!(timer(&app).is_finished() && timer(&app).time() == 2.0);
    // Finished: Start alone does nothing, Reset then Start runs it again.
    ask(&mut app, target, "Timer", "start", None);
    run(&mut app, 0.2, 60.0);
    assert!(!timer(&app).is_running());
    ask(&mut app, target, "Timer", "reset", None);
    run(&mut app, 0.2, 60.0);
    assert!(!timer(&app).is_finished() && timer(&app).time() == 0.0);
}

#[test]
fn score_actions_add_reset_and_stay_within_limits() {
    let game = object(GAME, "Game", [0.0, 5.0, 0.0], r#","Score":{"initial":7}"#);
    let mut app = world(60.0, "{}", &[game]);
    let target = entity(&app, GAME);
    ask(&mut app, target, "Score", "add", Some(5.0));
    ask(&mut app, target, "Score", "add", Some(-2.0));
    run(&mut app, 0.1, 60.0);
    assert_eq!(score(&app), 10);
    assert_eq!(
        live_values(app.world_mut())[id(GAME).to_string()]["Score"]["value"],
        10
    );
    ask(&mut app, target, "Score", "add", Some(1e30));
    ask(&mut app, target, "Score", "add", Some(f32::NAN));
    run(&mut app, 0.1, 60.0);
    assert_eq!(score(&app), gameplay::SCORE_LIMIT);
    ask(&mut app, target, "Score", "reset", None);
    run(&mut app, 0.1, 60.0);
    assert_eq!(score(&app), 7);
    // An action for a behavior the object does not have is ignored.
    ask(&mut app, target, "Health", "damage", Some(5.0));
    ask(&mut app, target, "Score", "explode", None);
    run(&mut app, 0.1, 60.0);
    assert_eq!(score(&app), 7);
}

#[test]
fn a_loop_of_links_goes_around_without_hanging_or_growing() {
    // Being healed hurts by 1, being hurt heals by 1; a checkpoint starts it.
    let checkpoint = zone(
        11,
        "Checkpoint",
        [0.0, 1.0, -4.0],
        [20.0, 2.0, 1.0],
        &format!(
            r#""Checkpoint":{{}},{}"#,
            links(&[link(
                "Checkpoint",
                "reached",
                PLAYER,
                "Health",
                "heal",
                r#"{"amount":10}"#
            )])
        ),
    );
    let player_links = format!(
        r#"{{}},"Health":{{"initial":50}},{}"#,
        links(&[
            link(
                "Health",
                "healed",
                PLAYER,
                "Health",
                "damage",
                r#"{"amount":1}"#
            ),
            link(
                "Health",
                "damaged",
                PLAYER,
                "Health",
                "heal",
                r#"{"amount":1}"#
            ),
        ])
    );
    let mut app = world(60.0, &player_links, &[checkpoint]);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 1.5, 60.0);
    key(&mut app, KeyCode::KeyW, false);
    let before = stats(&app).asked;
    assert!(before > 1, "the loop started");
    run(&mut app, 3.0, 60.0);
    let turned = stats(&app).asked - before;
    // One action per physics step, never more: 180 steps in 3 s.
    assert!(turned > 100 && turned <= 181, "{turned} actions in 3 s");
    assert_eq!(stats(&app).dropped, 0);
    assert!((58.0..=61.0).contains(&health(&app)), "{}", health(&app));
    // The game still answers.
    key(&mut app, KeyCode::KeyS, true);
    run(&mut app, 0.5, 60.0);
    assert!(
        app.world()
            .get::<CharacterMotor>(player(&app))
            .unwrap()
            .ground_speed()
            > 4.0
    );
}

#[test]
fn too_many_actions_in_a_frame_are_dropped_and_counted() {
    let many: Vec<String> = (0..MAX_ACTIONS_PER_FRAME + 44)
        .map(|_| {
            link(
                "KillZone",
                "entered",
                GAME,
                "Score",
                "add",
                r#"{"amount":1}"#,
            )
        })
        .collect();
    let pit = zone(
        11,
        "Pit",
        [0.0, 1.0, -4.0],
        [20.0, 2.0, 1.0],
        &format!(r#""KillZone":{{}},{}"#, links(&many)),
    );
    let game = object(GAME, "Game", [0.0, 5.0, 0.0], r#","Score":{}"#);
    let mut app = world(60.0, "{}", &[pit, game]);
    walk_into_the_zone(&mut app, 60.0);
    assert_eq!(score(&app), MAX_ACTIONS_PER_FRAME as i64);
    assert_eq!(stats(&app).dropped, 44);
    // The next frame starts from zero again.
    walk_into_the_zone(&mut app, 60.0);
    assert_eq!(score(&app), 2 * MAX_ACTIONS_PER_FRAME as i64);
}

#[test]
fn a_link_to_nothing_is_skipped_and_a_switched_off_target_ignores_it() {
    let pit = zone(
        11,
        "Pit",
        [0.0, 1.0, -4.0],
        [20.0, 2.0, 1.0],
        &format!(
            r#""KillZone":{{}},{}"#,
            links(&[
                // An object that is not in the scene: deleted after the link was made.
                link(
                    "KillZone",
                    "entered",
                    999,
                    "Health",
                    "damage",
                    r#"{"amount":25}"#
                ),
                // Health switched off: it is not in the game.
                link(
                    "KillZone",
                    "entered",
                    PLAYER,
                    "Health",
                    "damage",
                    r#"{"amount":25}"#
                ),
                // An action the game does not know.
                link("KillZone", "entered", GAME, "Score", "explode", "{}"),
                link(
                    "KillZone",
                    "entered",
                    GAME,
                    "Score",
                    "add",
                    r#"{"amount":1}"#
                ),
            ])
        ),
    );
    let game = object(GAME, "Game", [0.0, 5.0, 0.0], r#","Score":{}"#);
    let mut app = world(60.0, &with_health(r#"{"enabled":false}"#), &[pit, game]);
    walk_into_the_zone(&mut app, 60.0);
    assert!(app.world().get::<Health>(player(&app)).is_none());
    assert_eq!(stats(&app).skipped, 1);
    assert_eq!(score(&app), 1, "the links after the bad ones still ran");
}
