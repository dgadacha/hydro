//! Death Action, Interactable and the layers triggers react to, in a real
//! physics world.

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use engine_core::SceneFile;

use super::tests::{PLAYER, count, id, key, object, player, position, run, solid, zone};
use super::world::Respawned;
use super::*;
use crate::scene::{ObjectIndex, spawn_scene};
use crate::simulation::SimulationPlugin;

const GAME: u128 = 30;
const THING: u128 = 40;

/// A floor, a Game object with a Score, and a player with these extra
/// components and this collider layer, plus whatever the test adds.
fn arena(frame_hz: f64, layer: &str, player_components: &str, extra: &[String]) -> App {
    let mut objects = vec![
        solid(10, "Floor", [0.0, -0.5, 0.0], [200.0, 1.0, 200.0]),
        object(GAME, "Game", [0.0, 9.0, 0.0], r#","Score":{}"#),
        object(
            PLAYER,
            "Player",
            [0.0, 0.95, 0.0],
            &format!(
                r#","Collider":{{"shape":{{"capsule":{{"radius":0.35,"height":1.8}}}},"layer":"{layer}"}},"CharacterMotor":{{}},"PlayerInput":{{}}{player_components}"#
            ),
        ),
    ];
    objects.extend_from_slice(extra);
    let scene = SceneFile::from_json(&format!(
        r#"{{"schemaVersion":1,"id":"scene-test","name":"Test","objects":[{}]}}"#,
        objects.join(",")
    ))
    .expect("valid scene");
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        bevy::input::InputPlugin,
        SimulationPlugin,
        BehaviorsPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1.0 / frame_hz,
    )))
    .init_resource::<ObjectIndex>();
    spawn_scene(app.world_mut(), &scene);
    run(&mut app, 0.5, frame_hz);
    app
}

/// `,"Bindings":{...}`: when `component.event` happens, add 1 to the score of Game.
fn counts(component: &str, event: &str) -> String {
    format!(
        r#","Bindings":{{"links":[{{"component":"{component}","event":"{event}","target":"{}","targetComponent":"Score","action":"add","parameters":{{"amount":1}}}}]}}"#,
        id(GAME)
    )
}

fn entity(app: &App, n: u128) -> Option<Entity> {
    let entity = app.world().resource::<ObjectIndex>().get(id(n))?;
    app.world().get_entity(entity).ok().map(|_| entity)
}

fn score(app: &App) -> i64 {
    app.world()
        .get::<Score>(entity(app, GAME).unwrap())
        .unwrap()
        .value()
}

fn health(app: &App, n: u128) -> Health {
    app.world()
        .get::<Health>(entity(app, n).unwrap())
        .unwrap()
        .clone()
}

fn ask(app: &mut App, n: u128, component: &str, action: &str) {
    let target = entity(app, n).unwrap();
    app.world_mut().write_message(ActionRequest {
        target,
        component: component.into(),
        action: action.into(),
        parameters: Default::default(),
    });
}

fn pit(mode: &str, affects: &str) -> String {
    zone(
        11,
        "Pit",
        [0.0, 1.0, -4.0],
        [20.0, 2.0, 1.0],
        &format!(r#""KillZone":{{"mode":"{mode}","affects":"{affects}"}}"#),
    )
}

#[test]
fn a_death_action_gives_a_killed_character_a_new_life_at_its_start() {
    // A zone that kills, and a player that respawns when it dies.
    let player_components = r#","Health":{"max":80,"initial":80},"DeathAction":{"mode":"respawn"}"#;
    let links = counts("DeathAction", "executed");
    let mut app = arena(
        60.0,
        "default",
        &format!("{player_components}{links}"),
        &[pit("kill", "anything")],
    );
    key(&mut app, KeyCode::KeyW, true);
    let mut farthest = 0.0_f32;
    let mut died = 0;
    for _ in 0..120 {
        app.update();
        farthest = farthest.min(position(&mut app).z);
        died += count::<Died>(&mut app);
    }
    key(&mut app, KeyCode::KeyW, false);
    run(&mut app, 0.2, 60.0);
    assert!(died >= 1, "the zone killed it");
    assert!(
        farthest > -4.2 && farthest < -3.0,
        "it reached the zone: {farthest}"
    );
    // Alive again, with its initial health, back before the zone.
    let health = health(&app, PLAYER);
    assert!(!health.is_dead() && health.current() == 80.0);
    assert!(position(&mut app).z > -3.0);
    assert_eq!(
        score(&app),
        i64::from(died as i32),
        "one execution per death"
    );
    assert_eq!(
        count::<Respawned>(&mut app),
        0,
        "the zone itself did not respawn it"
    );
}

#[test]
fn disabling_waits_for_its_delay_then_takes_the_object_out() {
    let mut app = arena(
        60.0,
        "default",
        r#","Health":{},"DeathAction":{"mode":"disable","delay":0.5}"#,
        &[],
    );
    let me = player(&app);
    ask(&mut app, PLAYER, "Health", "kill");
    run(&mut app, 0.3, 60.0);
    assert!(health(&app, PLAYER).is_dead());
    assert!(app.world().get::<DeathAction>(me).unwrap().is_pending());
    assert_ne!(app.world().get::<Visibility>(me), Some(&Visibility::Hidden));
    run(&mut app, 0.4, 60.0);
    assert_eq!(app.world().get::<Visibility>(me), Some(&Visibility::Hidden));
    assert!(app.world().get::<PlayerInput>(me).is_none());
    assert!(!app.world().get::<DeathAction>(me).unwrap().is_pending());
    // The keys no longer move it.
    let place = position(&mut app);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 0.5, 60.0);
    assert!(position(&mut app).distance(place) < 0.01);
}

#[test]
fn destroying_runs_the_links_of_its_last_event_then_removes_the_object() {
    let thing = object(
        THING,
        "Barrel",
        [5.0, 1.0, 0.0],
        &format!(
            r#","Health":{{}},"DeathAction":{{"mode":"destroy"}}{}"#,
            counts("DeathAction", "executed")
        ),
    );
    let child = format!(
        r#"{{"id":"{}","name":"Lid","parent":"{}","active":true,"components":{{}}}}"#,
        id(THING + 1),
        id(THING)
    );
    let mut app = arena(60.0, "default", "", &[thing, child]);
    assert!(entity(&app, THING).is_some() && entity(&app, THING + 1).is_some());
    ask(&mut app, THING, "Health", "kill");
    run(&mut app, 0.2, 60.0);
    assert!(entity(&app, THING).is_none(), "gone");
    assert!(entity(&app, THING + 1).is_none(), "with what was under it");
    assert_eq!(score(&app), 1, "its last link still ran");
    // Asking a destroyed object for something is ignored.
    run(&mut app, 0.2, 60.0);
    assert_eq!(score(&app), 1);
}

#[test]
fn execute_acts_without_a_death_and_an_object_without_motor_goes_back_to_its_start() {
    let thing = object(
        THING,
        "Statue",
        [5.0, 1.0, 0.0],
        &format!(
            r#","Health":{{}},"DeathAction":{{"mode":"respawn","delay":0.2}}{}"#,
            counts("DeathAction", "executed")
        ),
    );
    let mut app = arena(60.0, "default", "", &[thing]);
    let statue = entity(&app, THING).unwrap();
    app.world_mut()
        .get_mut::<Transform>(statue)
        .unwrap()
        .translation = Vec3::new(9.0, 3.0, 2.0);
    // Twice during the delay: once.
    ask(&mut app, THING, "DeathAction", "execute");
    run(&mut app, 0.1, 60.0);
    ask(&mut app, THING, "DeathAction", "execute");
    run(&mut app, 0.05, 60.0);
    assert_eq!(score(&app), 0, "not before the delay");
    run(&mut app, 0.3, 60.0);
    assert_eq!(score(&app), 1);
    let place = app.world().get::<Transform>(statue).unwrap().translation;
    assert!(place.distance(Vec3::new(5.0, 1.0, 0.0)) < 1e-4, "{place}");
    assert!(!health(&app, THING).is_dead());
}

fn button(n: u128, z: f32, mode: &str) -> String {
    let collider = if mode == "trigger" {
        r#","Collider":{"shape":{"box":{"size":[6,2,1]}}}"#
    } else {
        ""
    };
    object(
        n,
        "Button",
        [0.0, 1.0, z],
        &format!(
            r#"{collider},"Interactable":{{"mode":"{mode}","range":2}}{}"#,
            counts("Interactable", "interacted")
        ),
    )
}

fn press_e(app: &mut App) {
    key(app, KeyCode::KeyE, true);
    app.update();
    key(app, KeyCode::KeyE, false);
}

#[test]
fn the_player_uses_what_is_within_range_once_per_press() {
    for frame_hz in [30.0, 60.0, 120.0, 144.0] {
        // A button 5 m ahead, used from 2 m at most.
        let mut app = arena(frame_hz, "default", "", &[button(THING, -5.0, "press")]);
        press_e(&mut app);
        run(&mut app, 0.2, frame_hz);
        assert_eq!(score(&app), 0, "{frame_hz} Hz: too far");
        key(&mut app, KeyCode::KeyW, true);
        run(&mut app, 0.8, frame_hz);
        key(&mut app, KeyCode::KeyW, false);
        run(&mut app, 0.3, frame_hz);
        assert!(position(&mut app).z < -3.1 && position(&mut app).z > -4.6);
        press_e(&mut app);
        run(&mut app, 0.2, frame_hz);
        assert_eq!(score(&app), 1, "{frame_hz} Hz: one press, one use");
        // Holding the key is not pressing it again.
        key(&mut app, KeyCode::KeyE, true);
        run(&mut app, 0.5, frame_hz);
        key(&mut app, KeyCode::KeyE, false);
        run(&mut app, 0.2, frame_hz);
        assert_eq!(score(&app), 2, "{frame_hz} Hz");
    }
}

#[test]
fn one_press_uses_only_the_nearest_thing() {
    let mut app = arena(
        60.0,
        "default",
        "",
        &[
            button(THING, -1.0, "press"),
            button(THING + 1, -1.8, "press"),
            // Walked into, not pressed: the key does nothing to it.
            button(THING + 2, 1.5, "trigger"),
        ],
    );
    press_e(&mut app);
    run(&mut app, 0.2, 60.0);
    assert_eq!(score(&app), 1);
}

#[test]
fn walking_into_a_trigger_counts_every_time() {
    let mut app = arena(60.0, "default", "", &[button(THING, -4.0, "trigger")]);
    for code in [KeyCode::KeyW, KeyCode::KeyS, KeyCode::KeyW] {
        key(&mut app, code, true);
        run(&mut app, 2.0, 60.0);
        key(&mut app, code, false);
        run(&mut app, 0.2, 60.0);
    }
    assert_eq!(score(&app), 3);
    // It is crossed, not bumped into.
    assert!(position(&mut app).z < -6.0);
}

#[test]
fn triggers_react_only_to_the_layer_they_affect() {
    let coin = |affects: &str| {
        zone(
            12,
            "Coin",
            [0.0, 1.0, -2.0],
            [20.0, 2.0, 0.5],
            &format!(
                r#""Collectible":{{"affects":"{affects}"}}{}"#,
                counts("Collectible", "collected")
            ),
        )
    };
    // (layer of the character, what the triggers affect) -> do they react?
    for (layer, affects, reacts) in [
        ("default", "anything", true),
        ("player", "anything", true),
        ("player", "player", true),
        ("default", "player", false),
        ("enemy", "player", false),
        ("enemy", "enemy", true),
    ] {
        let mut app = arena(60.0, layer, "", &[coin(affects), pit("respawn", affects)]);
        key(&mut app, KeyCode::KeyW, true);
        let mut respawns = 0;
        for _ in 0..90 {
            app.update();
            respawns += count::<Respawned>(&mut app);
        }
        let label = format!("{layer} character, triggers for {affects}");
        assert_eq!(score(&app) == 1, reacts, "{label}: the coin");
        assert_eq!(respawns > 0, reacts, "{label}: the zone");
        if !reacts {
            assert!(position(&mut app).z < -5.0, "{label}: it walked through");
        }
    }
}

#[test]
fn a_checkpoint_for_another_layer_is_not_taken() {
    let checkpoint = |affects: &str| {
        zone(
            12,
            "Checkpoint",
            [0.0, 1.0, -2.0],
            [20.0, 2.0, 0.5],
            &format!(r#""Checkpoint":{{"affects":"{affects}"}}"#),
        )
    };
    for (affects, taken) in [("player", true), ("enemy", false)] {
        let mut app = arena(60.0, "player", "", &[checkpoint(affects)]);
        key(&mut app, KeyCode::KeyW, true);
        let mut reached = 0;
        for _ in 0..60 {
            app.update();
            reached += count::<ReachedCheckpoint>(&mut app);
        }
        assert_eq!(reached == 1, taken, "{affects}");
    }
}

#[test]
fn a_first_person_controller_is_on_the_player_layer() {
    use engine_core::components::{FirstPersonControllerData, to_value};
    let scene = SceneFile::from_json(&format!(
        r#"{{"schemaVersion":1,"id":"scene-test","name":"Test","objects":[{}]}}"#,
        object(
            PLAYER,
            "Player",
            [0.0, 1.0, 0.0],
            &format!(
                r#","FirstPersonController":{}"#,
                to_value(&FirstPersonControllerData::default())
            )
        )
    ))
    .unwrap();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .init_resource::<ObjectIndex>();
    spawn_scene(app.world_mut(), &scene);
    assert_eq!(
        app.world().get::<Layer>(player(&app)),
        Some(&Layer(engine_core::components::CollisionLayer::Player))
    );
}
