//! The character in a real physics world, driven through the same input
//! path as in a game: key messages in, positions out.

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use engine_core::{SceneFile, Uuid};

use super::input::{send_key, send_mouse_motion};
use super::*;
use crate::scene::{ObjectIndex, spawn_scene};
use crate::simulation::SimulationPlugin;

pub(super) const PLAYER: u128 = 1;
pub(super) const CAMERA: u128 = 2;

pub(super) fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x00000000_0000_4000_8000_000000000000 + last)
}

pub(super) fn object(n: u128, name: &str, position: [f32; 3], components: &str) -> String {
    format!(
        r#"{{"id":"{}","name":"{name}","parent":null,"active":true,"components":{{"Transform":{{"position":[{},{},{}]}}{components}}}}}"#,
        id(n),
        position[0],
        position[1],
        position[2]
    )
}

pub(super) fn solid(n: u128, name: &str, position: [f32; 3], size: [f32; 3]) -> String {
    object(
        n,
        name,
        position,
        &format!(
            r#","Collider":{{"shape":{{"box":{{"size":[{},{},{}]}}}}}}"#,
            size[0], size[1], size[2]
        ),
    )
}

/// A wide floor with its top at y = 0, a player standing on it, and whatever else is given.
pub(super) fn world(frame_hz: f64, motor: &str, extra: &[String]) -> App {
    let mut objects = vec![
        solid(10, "Floor", [0.0, -0.5, 0.0], [200.0, 1.0, 200.0]),
        object(
            PLAYER,
            "Player",
            [0.0, 0.95, 0.0],
            &format!(
                r#","Collider":{{"shape":{{"capsule":{{"radius":0.35,"height":1.8}}}}}},"CharacterMotor":{motor},"PlayerInput":{{}}"#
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
    // As a loaded game keeps it: Restart starts again from it.
    app.insert_resource(crate::scene::SceneDocument {
        project: engine_core::ProjectFile {
            schema_version: 1,
            name: "Test".into(),
            main_scene: "scenes/Main.scene.json".into(),
            made_with_hydro: true,
        },
        scene,
    });
    // Let the character settle on the floor.
    run(&mut app, 0.5, frame_hz);
    app
}

pub(super) fn run(app: &mut App, seconds: f64, frame_hz: f64) {
    for _ in 0..(seconds * frame_hz).round() as u32 {
        app.update();
    }
}

pub(super) fn key(app: &mut App, code: KeyCode, pressed: bool) {
    send_key(app.world_mut(), code, pressed, Entity::PLACEHOLDER);
}

pub(super) fn player(app: &App) -> Entity {
    app.world()
        .resource::<ObjectIndex>()
        .get(id(PLAYER))
        .unwrap()
}

/// Where the player is drawn. At 60 pictures a second every picture ends on
/// a physics step, so this is also where the simulation has it.
pub(super) fn position(app: &mut App) -> Vec3 {
    app.world()
        .get::<Transform>(player(app))
        .unwrap()
        .translation
}

pub(super) fn motor(app: &App) -> CharacterMotor {
    app.world()
        .get::<CharacterMotor>(player(app))
        .unwrap()
        .clone()
}

pub(super) const DEFAULTS: &str = "{}";

#[test]
fn stands_on_the_floor() {
    let mut app = world(60.0, DEFAULTS, &[]);
    let y = position(&mut app).y;
    // Capsule 1.8 m tall: its center rests 0.9 m above the floor, plus the controller's skin.
    assert!((y - 0.92).abs() < 0.03, "y = {y}");
    assert!(motor(&app).is_grounded());
}

#[test]
fn walks_at_its_speed_and_sprints_faster() {
    let mut app = world(60.0, DEFAULTS, &[]);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 2.0, 60.0);
    let walked = position(&mut app);
    assert!(
        (motor(&app).ground_speed() - 5.0).abs() < 0.05,
        "{}",
        motor(&app).ground_speed()
    );
    // Without a camera, forward is -Z. 2 s at 5 m/s, less the 0.2 s of acceleration.
    assert!(walked.z < -9.0 && walked.z > -10.0, "z = {}", walked.z);
    assert!(walked.x.abs() < 0.01);

    key(&mut app, KeyCode::ShiftLeft, true);
    run(&mut app, 1.0, 60.0);
    assert!((motor(&app).ground_speed() - 8.0).abs() < 0.05);

    key(&mut app, KeyCode::KeyW, false);
    run(&mut app, 1.0, 60.0);
    assert!(
        motor(&app).ground_speed() < 0.01,
        "it stops when the key is released"
    );
}

#[test]
fn a_diagonal_is_not_faster_and_opposite_keys_cancel() {
    let mut app = world(60.0, DEFAULTS, &[]);
    key(&mut app, KeyCode::KeyW, true);
    key(&mut app, KeyCode::KeyD, true);
    run(&mut app, 1.5, 60.0);
    assert!((motor(&app).ground_speed() - 5.0).abs() < 0.05);
    let place = position(&mut app);
    assert!(place.x > 1.0 && place.z < -1.0, "{place}");

    key(&mut app, KeyCode::KeyA, true);
    key(&mut app, KeyCode::KeyS, true);
    run(&mut app, 1.0, 60.0);
    assert!(motor(&app).ground_speed() < 0.01);
}

#[test]
fn jumps_to_the_height_its_speed_gives_and_lands() {
    let mut app = world(60.0, DEFAULTS, &[]);
    let ground = position(&mut app).y;
    key(&mut app, KeyCode::Space, true);
    let mut top = ground;
    for _ in 0..90 {
        app.update();
        top = top.max(position(&mut app).y);
    }
    // v² / 2g = 25 / 19.62 = 1.27 m.
    assert!(
        (top - ground - 1.27).abs() < 0.08,
        "rose {} m",
        top - ground
    );
    assert!(motor(&app).is_grounded(), "landed");
    assert!((position(&mut app).y - ground).abs() < 0.03);

    // Holding the key does not jump again.
    run(&mut app, 1.0, 60.0);
    assert!((position(&mut app).y - ground).abs() < 0.03);
}

#[test]
fn a_jump_pressed_between_two_physics_steps_is_not_lost() {
    // 240 pictures a second: three frames out of four have no physics step.
    let mut app = world(240.0, DEFAULTS, &[]);
    let ground = position(&mut app).y;
    for offset in 0..4 {
        for _ in 0..offset {
            app.update();
        }
        key(&mut app, KeyCode::Space, true);
        app.update();
        key(&mut app, KeyCode::Space, false);
        let mut top = ground;
        for _ in 0..360 {
            app.update();
            top = top.max(position(&mut app).y);
        }
        assert!(
            top - ground > 1.0,
            "press at frame offset {offset} rose {} m",
            top - ground
        );
    }
}

#[test]
fn a_wall_stops_it_and_takes_its_speed() {
    let wall = solid(11, "Wall", [0.0, 1.5, -5.0], [20.0, 3.0, 0.5]);
    let mut app = world(60.0, DEFAULTS, &[wall]);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 3.0, 60.0);
    let z = position(&mut app).z;
    // Wall face at -4.75, capsule radius 0.35.
    assert!(z > -4.45 && z < -4.3, "z = {z}");
    assert!(
        motor(&app).ground_speed() < 0.6,
        "{}",
        motor(&app).ground_speed()
    );
    // Sliding along it still works.
    key(&mut app, KeyCode::KeyD, true);
    run(&mut app, 1.0, 60.0);
    assert!(position(&mut app).x > 1.0);
    assert!(position(&mut app).z > -4.45);
}

#[test]
fn climbs_steps_up_to_its_step_height_and_no_higher() {
    // Step height is 0.25 m by default. Straight on and at an angle. Between
    // 0.25 and about 0.35 m the rounded bottom of the capsule can still get
    // over at an angle: the limit is not sharp, so that range is not tested.
    for diagonal in [false, true] {
        for (height, climbs) in [
            (0.05, true),
            (0.1, true),
            (0.15, true),
            (0.2, true),
            (0.24, true),
            (0.45, false),
            (0.6, false),
        ] {
            let step = solid(11, "Step", [0.0, height / 2.0, -6.0], [40.0, height, 8.0]);
            let mut app = world(60.0, DEFAULTS, &[step]);
            key(&mut app, KeyCode::KeyW, true);
            if diagonal {
                key(&mut app, KeyCode::KeyD, true);
            }
            run(&mut app, 1.5, 60.0);
            let place = position(&mut app);
            let label = format!("step of {height} m, diagonal: {diagonal}, at {place}");
            if climbs {
                assert!(place.z < -3.0, "should climb the {label}");
                assert!(
                    (place.y - (0.92 + height)).abs() < 0.05,
                    "should stand on the {label}"
                );
            } else {
                assert!(place.z > -1.7, "should be stopped by the {label}");
                assert!(place.y < 1.0, "should stay on the floor before the {label}");
            }
        }
    }
}

#[test]
fn a_trigger_is_crossed_not_bumped_into() {
    let sensor = object(
        11,
        "Zone",
        [0.0, 1.0, -3.0],
        r#","Collider":{"shape":{"box":{"size":[10,2,1]}},"sensor":true}"#,
    );
    let mut app = world(60.0, DEFAULTS, &[sensor]);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 2.0, 60.0);
    assert!(position(&mut app).z < -8.0, "z = {}", position(&mut app).z);
}

#[test]
fn settings_from_the_scene_are_used() {
    let mut app = world(60.0, r#"{"speed":2,"jumpSpeed":0}"#, &[]);
    key(&mut app, KeyCode::KeyW, true);
    key(&mut app, KeyCode::Space, true);
    run(&mut app, 1.0, 60.0);
    assert!((motor(&app).ground_speed() - 2.0).abs() < 0.05);
    assert!(
        position(&mut app).y < 1.0,
        "a jump speed of 0 disables jumping"
    );
}

#[test]
fn a_switched_off_motor_leaves_the_object_alone() {
    let mut app = world(60.0, r#"{"enabled":false}"#, &[]);
    assert!(app.world().get::<CharacterMotor>(player(&app)).is_none());
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 1.0, 60.0);
    let place = app
        .world()
        .get::<Transform>(player(&app))
        .unwrap()
        .translation;
    assert_eq!(place, Vec3::new(0.0, 0.95, 0.0));
}

#[test]
fn drawing_more_often_than_simulating_does_not_change_the_simulation() {
    let walk = |frame_hz: f64| {
        let mut app = world(frame_hz, DEFAULTS, &[]);
        key(&mut app, KeyCode::KeyW, true);
        key(&mut app, KeyCode::KeyD, true);
        run(&mut app, 2.0, frame_hz);
        // Finish on a frame that ends exactly on a physics step.
        app.world()
            .get::<PhysicsPose>(player(&app))
            .copied()
            .unwrap()
    };
    let (at_60, at_120) = (walk(60.0), walk(120.0));
    assert_eq!(format!("{at_60:?}"), format!("{at_120:?}"));
}

#[test]
fn between_two_steps_the_object_is_drawn_in_between() {
    let mut app = world(120.0, DEFAULTS, &[]);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 1.0, 120.0);
    let mut distinct = std::collections::BTreeSet::new();
    let mut last = f32::MAX;
    for _ in 0..24 {
        app.update();
        let z = app
            .world()
            .get::<Transform>(player(&app))
            .unwrap()
            .translation
            .z;
        assert!(z < last, "it advances every picture, never back");
        last = z;
        distinct.insert((z * 10_000.0) as i64);
    }
    assert_eq!(
        distinct.len(),
        24,
        "one new position per picture, not one per physics step"
    );
}

#[test]
fn losing_the_keyboard_releases_every_key() {
    let mut app = world(60.0, DEFAULTS, &[]);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 0.5, 60.0);
    input::release_all_keys(app.world_mut());
    run(&mut app, 1.0, 60.0);
    assert!(motor(&app).ground_speed() < 0.01);
}

#[test]
fn the_first_person_camera_rides_the_player_and_turns_it() {
    let camera = object(
        CAMERA,
        "Camera",
        [0.0, 5.0, 5.0],
        &format!(
            r#","Camera":{{}},"FirstPersonCamera":{{"target":"{}"}}"#,
            id(PLAYER)
        ),
    );
    let mut app = world(60.0, DEFAULTS, &[camera]);
    let view = app
        .world()
        .resource::<ObjectIndex>()
        .get(id(CAMERA))
        .unwrap();
    assert!(
        app.world().resource::<PointerCapture>().wanted,
        "a first person camera asks for the pointer"
    );

    let eyes = app.world().get::<Transform>(view).unwrap().translation;
    let feet = position(&mut app).y - 0.9;
    assert!(
        (eyes.y - feet - 1.65).abs() < 0.01,
        "eyes {} m above the feet",
        eyes.y - feet
    );
    assert!(eyes.x.abs() < 1e-4 && eyes.z.abs() < 1e-4);

    // The mouse does nothing until the pointer is captured.
    send_mouse_motion(app.world_mut(), Vec2::new(400.0, 0.0));
    app.update();
    assert_eq!(
        app.world().get::<FirstPersonCamera>(view).unwrap().yaw(),
        0.0
    );

    // Captured: a quarter turn to the right, then forward goes toward +X.
    app.world_mut().resource_mut::<PointerCapture>().granted = true;
    let quarter = std::f32::consts::FRAC_PI_2 / 0.0025;
    send_mouse_motion(app.world_mut(), Vec2::new(quarter, 0.0));
    app.update();
    let forward = app.world().get::<Transform>(view).unwrap().forward();
    assert!(forward.x > 0.99, "{forward:?}");
    let body = app
        .world()
        .get::<Transform>(player(&app))
        .unwrap()
        .forward();
    assert!(body.x > 0.99, "the player turned with the view");

    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 1.5, 60.0);
    let place = position(&mut app);
    assert!(place.x > 5.0 && place.z.abs() < 0.2, "{place}");
    let eyes = app.world().get::<Transform>(view).unwrap().translation;
    assert!((eyes.x - place.x).abs() < 0.1, "the camera followed");
}

#[test]
fn speed_and_jump_do_not_depend_on_the_picture_rate() {
    // From a slow machine (20 pictures a second, three physics steps each)
    // to a fast display.
    for frame_hz in [20.0, 30.0, 60.0, 120.0, 240.0] {
        let mut app = world(frame_hz, DEFAULTS, &[]);
        let ground = app
            .world()
            .get::<PhysicsPose>(player(&app))
            .copied()
            .unwrap();
        let _ = ground;
        let floor = position(&mut app).y;
        key(&mut app, KeyCode::Space, true);
        let mut top = floor;
        for _ in 0..(1.5 * frame_hz) as u32 {
            app.update();
            top = top.max(position(&mut app).y);
        }
        key(&mut app, KeyCode::Space, false);
        assert!(
            (top - floor - 1.27).abs() < 0.12,
            "at {frame_hz} Hz the jump rose {} m",
            top - floor
        );

        key(&mut app, KeyCode::KeyW, true);
        key(&mut app, KeyCode::ShiftLeft, true);
        run(&mut app, 1.0, frame_hz);
        let speed = motor(&app).ground_speed();
        assert!(
            (speed - 8.0).abs() < 0.05,
            "at {frame_hz} Hz the sprint reached {speed} m/s"
        );
    }
}

/// A slab whose top rises toward -Z at the given angle, starting on the floor at z = -2.
pub(super) fn slope(degrees: f32) -> String {
    let angle = degrees.to_radians();
    let length = 12.0_f32;
    // Rotation about X: positive lifts the far (-Z) end.
    let half = angle / 2.0;
    let center_y = (length / 2.0) * angle.sin() - 0.25 * angle.cos();
    let center_z = -2.0 - (length / 2.0) * angle.cos() - 0.25 * angle.sin();
    format!(
        r#"{{"id":"{}","name":"Slope","parent":null,"active":true,"components":{{"Transform":{{"position":[0,{center_y},{center_z}],"rotation":[{},0,0,{}],"scale":[1,1,1]}},"Collider":{{"shape":{{"box":{{"size":[20,0.5,{length}]}}}}}}}}}}"#,
        id(11),
        half.sin(),
        half.cos()
    )
}

#[test]
fn climbs_a_gentle_slope_and_walks_down_it_without_leaving_the_ground() {
    let mut app = world(60.0, DEFAULTS, &[slope(15.0)]);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 2.0, 60.0);
    let up = position(&mut app);
    // About 1.5 s on the slope at 5 m/s: 7 m along it, 1.8 m higher.
    assert!(up.z < -7.0 && up.y > 2.2, "should have climbed, at {up}");
    assert!(motor(&app).is_grounded());
    assert!((motor(&app).ground_speed() - 5.0 * 15.0_f32.to_radians().cos()).abs() < 0.3);

    // Back down: on the ground at every step, so a jump is always possible.
    key(&mut app, KeyCode::KeyW, false);
    key(&mut app, KeyCode::KeyS, true);
    let mut airborne = 0;
    for _ in 0..60 {
        app.update();
        if !motor(&app).is_grounded() {
            airborne += 1;
        }
    }
    let down = position(&mut app);
    assert!(
        down.y < up.y - 0.6 && airborne == 0,
        "from {up} to {down} in one second, {airborne} steps in the air, speed {}",
        motor(&app).ground_speed()
    );
}

#[test]
fn a_slope_steeper_than_the_limit_stops_it() {
    // The limit is 45 degrees by default.
    let mut app = world(60.0, DEFAULTS, &[slope(60.0)]);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 2.0, 60.0);
    let place = position(&mut app);
    assert!(place.y < 1.4, "should not have climbed, at {place}");
    assert!(
        place.z > -3.2,
        "should be held at the foot of the slope, at {place}"
    );

    // With the limit raised in the scene, the same slope is climbed.
    let mut app = world(60.0, r#"{"slopeLimit":1.2}"#, &[slope(60.0)]);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 2.0, 60.0);
    assert!(position(&mut app).y > 2.5, "at {}", position(&mut app));
}

#[test]
fn walking_never_loses_a_step() {
    // A character that stops for one physics step now and then stutters on
    // screen. Five seconds of walking, at several picture rates.
    for frame_hz in [45.0, 60.0, 97.0, 120.0] {
        let mut app = world(frame_hz, DEFAULTS, &[]);
        key(&mut app, KeyCode::KeyW, true);
        run(&mut app, 1.0, frame_hz);
        for _ in 0..(5.0 * frame_hz) as u32 {
            app.update();
            let speed = motor(&app).ground_speed();
            assert!(
                (speed - 5.0).abs() < 0.05,
                "at {frame_hz} Hz a step moved at {speed} m/s"
            );
        }
    }
}

pub(super) fn zone(
    n: u128,
    name: &str,
    position: [f32; 3],
    size: [f32; 3],
    component: &str,
) -> String {
    object(
        n,
        name,
        position,
        &format!(
            r#","Collider":{{"shape":{{"box":{{"size":[{},{},{}]}}}}}},{component}"#,
            size[0], size[1], size[2]
        ),
    )
}

pub(super) fn count<M: Message>(app: &mut App) -> usize {
    app.world_mut()
        .resource_mut::<Messages<M>>()
        .drain()
        .count()
}

#[test]
fn a_kill_zone_sends_the_character_back_to_where_it_started() {
    // A zone across the way, 4 m ahead. Its collider is not marked as a
    // sensor in the scene: the zone makes it one.
    let pit = zone(
        11,
        "Pit",
        [0.0, 1.0, -4.0],
        [20.0, 2.0, 1.0],
        r#""KillZone":{}"#,
    );
    let mut app = world(60.0, DEFAULTS, &[pit]);
    key(&mut app, KeyCode::KeyW, true);
    let mut respawns = 0;
    let mut farthest = 0.0_f32;
    for _ in 0..180 {
        app.update();
        farthest = farthest.min(position(&mut app).z);
        respawns += count::<Respawned>(&mut app);
    }
    assert!(
        respawns >= 2,
        "walking into it again and again: {respawns} respawns in 3 s"
    );
    assert!(
        farthest > -4.0,
        "never got through the zone, farthest z = {farthest}"
    );
    assert!(position(&mut app).z > -3.6);

    // Put back standing still, even with the key held: the speed starts from zero.
    let mut app = world(
        60.0,
        DEFAULTS,
        &[zone(
            11,
            "Pit",
            [0.0, 1.0, -4.0],
            [20.0, 2.0, 1.0],
            r#""KillZone":{}"#,
        )],
    );
    key(&mut app, KeyCode::KeyW, true);
    loop {
        app.update();
        if count::<Respawned>(&mut app) > 0 {
            break;
        }
    }
    let place = position(&mut app);
    assert!(
        place.distance(Vec3::new(0.0, 0.95, 0.0)) < 0.05,
        "respawned at {place}"
    );
}

#[test]
fn a_checkpoint_becomes_the_respawn_point() {
    let flag = zone(
        11,
        "Flag",
        [0.0, 0.95, -3.0],
        [4.0, 2.0, 1.0],
        r#""Checkpoint":{}"#,
    );
    let pit = zone(
        12,
        "Pit",
        [0.0, 1.0, -8.0],
        [20.0, 2.0, 1.0],
        r#""KillZone":{}"#,
    );
    let mut app = world(60.0, DEFAULTS, &[flag, pit]);
    key(&mut app, KeyCode::KeyW, true);
    let mut reached = 0;
    loop {
        app.update();
        reached += count::<ReachedCheckpoint>(&mut app);
        if count::<Respawned>(&mut app) > 0 {
            break;
        }
    }
    assert_eq!(
        reached, 1,
        "the checkpoint is taken once, and is crossed, not bumped into"
    );
    let place = position(&mut app);
    assert!(
        place.distance(Vec3::new(0.0, 0.95, -3.0)) < 0.05,
        "respawned at {place}, not at the start"
    );
}

#[test]
fn a_kill_zone_in_kill_mode_takes_the_health_instead() {
    let pit = zone(
        11,
        "Lava",
        [0.0, 1.0, -4.0],
        [20.0, 2.0, 1.0],
        r#""KillZone":{"mode":"kill"}"#,
    );
    let mut objects = vec![pit];
    // A second character, without health, to show the fallback.
    objects.push(object(
        13,
        "Bystander",
        [8.0, 0.95, -3.4],
        r#","Collider":{"shape":{"capsule":{"radius":0.35,"height":1.8}}},"CharacterMotor":{}"#,
    ));
    let mut app = world(60.0, r#"{},"Health":{"max":80,"initial":80}"#, &objects);
    key(&mut app, KeyCode::KeyW, true);
    let mut deaths = 0;
    for _ in 0..120 {
        app.update();
        deaths += count::<Died>(&mut app);
    }
    assert_eq!(deaths, 1, "it dies once, even though it stays in the zone");
    let health = app.world().get::<Health>(player(&app)).unwrap();
    assert!(health.is_dead() && health.current() == 0.0);
    assert!(
        position(&mut app).z < -3.0,
        "it is not sent back: it died there"
    );
}

#[test]
fn zones_do_nothing_when_switched_off() {
    let pit = zone(
        11,
        "Pit",
        [0.0, 1.0, -4.0],
        [20.0, 2.0, 1.0],
        r#""KillZone":{"enabled":false}"#,
    );
    let mut app = world(60.0, DEFAULTS, &[pit]);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 1.5, 60.0);
    assert_eq!(count::<Respawned>(&mut app), 0);
    // Switched off, it is a plain solid box again: the character is stopped by it.
    assert!(position(&mut app).z > -3.3, "z = {}", position(&mut app).z);
}
