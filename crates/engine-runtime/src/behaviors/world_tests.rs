//! Interactable and the layers triggers react to, in a real physics world.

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

fn pit(mode: &str, affects: &str) -> String {
    zone(
        11,
        "Pit",
        [0.0, 1.0, -4.0],
        [20.0, 2.0, 1.0],
        &format!(r#""KillZone":{{"mode":"{mode}","affects":"{affects}"}}"#),
    )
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
    // (layer of the character, what the trigger affects) -> does it react?
    for (layer, affects, reacts) in [
        ("default", "anything", true),
        ("player", "anything", true),
        ("player", "player", true),
        ("default", "player", false),
        ("enemy", "player", false),
        ("enemy", "enemy", true),
    ] {
        let mut app = arena(60.0, layer, "", &[pit("respawn", affects)]);
        key(&mut app, KeyCode::KeyW, true);
        let mut respawns = 0;
        for _ in 0..90 {
            app.update();
            respawns += count::<Respawned>(&mut app);
        }
        let label = format!("{layer} character, trigger for {affects}");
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
