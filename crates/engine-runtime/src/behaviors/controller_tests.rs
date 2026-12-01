//! The First Person Controller and its presets in a real physics world,
//! driven by key messages like a game: speeds, jumps, crouching, camera.
//!
//! The lab every test starts from: a wide flat floor with its top at y = 0,
//! and whatever the test adds to it (a platform, a low ceiling, a step, a slope).

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use engine_core::SceneFile;
use engine_core::components::{FirstPersonControllerData, to_value};
use engine_core::first_person::{FirstPersonPreset, MovementModel};

use super::tests::{
    CAMERA, PLAYER, count, id, key, motor, object, player, position, run, slope, solid, zone,
};
use super::*;
use crate::scene::{ObjectIndex, spawn_scene};
use crate::simulation::SimulationPlugin;

use FirstPersonPreset::{Arena, Modern, Realistic, Retro, Tactical};

const STEP: f32 = 1.0 / 60.0;

fn preset(preset: FirstPersonPreset) -> FirstPersonControllerData {
    FirstPersonControllerData::preset(preset)
}

/// The floor, a camera, and a player with this controller whose feet start at `feet`.
fn lab_at(
    frame_hz: f64,
    data: &FirstPersonControllerData,
    feet: [f32; 3],
    extra: &[String],
) -> App {
    let mut data = *data;
    data.camera = Some(id(CAMERA));
    let center = [
        feet[0],
        feet[1] + data.collision.height / 2.0 + 0.02,
        feet[2],
    ];
    let mut objects = vec![
        solid(10, "Floor", [0.0, -0.5, 0.0], [400.0, 1.0, 400.0]),
        object(
            PLAYER,
            "Player",
            center,
            &format!(r#","FirstPersonController":{}"#, to_value(&data)),
        ),
        object(CAMERA, "Camera", [0.0, 5.0, 5.0], r#","Camera":{}"#),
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

fn lab(data: &FirstPersonControllerData, extra: &[String]) -> App {
    lab_at(60.0, data, [0.0; 3], extra)
}

fn speed(app: &App) -> f32 {
    motor(app).ground_speed()
}

/// Holds these keys for a while and gives the speed reached.
fn speed_holding(app: &mut App, keys: &[KeyCode], seconds: f64) -> f32 {
    for code in keys {
        key(app, *code, true);
    }
    run(app, seconds, 60.0);
    let reached = speed(app);
    for code in keys {
        key(app, *code, false);
    }
    reached
}

/// Presses Space on the ground and follows the jump: how high the feet
/// went and how long they were off the ground. `None` when nothing happened.
fn jump(app: &mut App, frame_hz: f64) -> Option<(f32, f32)> {
    let start = position(app).y;
    key(app, KeyCode::Space, true);
    app.update();
    key(app, KeyCode::Space, false);
    // A picture drawn faster than the physics may hold no step at all.
    for _ in 0..4 {
        if !motor(app).is_grounded() {
            break;
        }
        app.update();
    }
    let mut highest = position(app).y;
    let mut airborne = 0.0;
    for _ in 0..(3.0 * frame_hz) as u32 {
        if motor(app).is_grounded() {
            break;
        }
        airborne += 1.0 / frame_hz as f32;
        app.update();
        highest = highest.max(position(app).y);
    }
    (highest - start > 0.01).then_some((highest - start, airborne))
}

fn camera(app: &App) -> Entity {
    app.world()
        .resource::<ObjectIndex>()
        .get(id(CAMERA))
        .unwrap()
}

fn eyes(app: &App) -> Vec3 {
    app.world()
        .get::<Transform>(camera(app))
        .unwrap()
        .translation
}

fn fov_degrees(app: &App) -> f32 {
    match app.world().get::<Projection>(camera(app)).unwrap() {
        Projection::Perspective(perspective) => perspective.fov.to_degrees(),
        _ => panic!("a perspective camera"),
    }
}

#[test]
fn every_preset_walks_sprints_and_crouches_at_its_speeds() {
    for name in FirstPersonPreset::NAMED {
        let data = preset(name);
        let m = data.movement;
        let mut app = lab(&data, &[]);
        assert!(motor(&app).is_grounded(), "{name:?} stands on the floor");

        let walked = speed_holding(&mut app, &[KeyCode::KeyW], 2.0);
        assert!(
            (walked - m.walk_speed).abs() < 0.05,
            "{name:?} walks at {walked}"
        );

        // A feature that is off does nothing: Shift and C leave the walk as it is.
        let sprinted = speed_holding(&mut app, &[KeyCode::KeyW, KeyCode::ShiftLeft], 2.0);
        let expected = if m.sprint {
            m.sprint_speed
        } else {
            m.walk_speed
        };
        assert!(
            (sprinted - expected).abs() < 0.05,
            "{name:?} sprints at {sprinted}"
        );
        assert_eq!(m.sprint, sprinted > walked + 0.5, "{name:?}");

        let crouched = speed_holding(&mut app, &[KeyCode::KeyW, KeyCode::KeyC], 2.0);
        let expected = if m.crouch {
            m.crouch_speed
        } else {
            m.walk_speed
        };
        assert!(
            (crouched - expected).abs() < 0.05,
            "{name:?} crouches at {crouched}"
        );

        run(&mut app, 1.0, 60.0);
        assert!(speed(&app) < 0.01, "{name:?} stops");
        assert!(!motor(&app).is_crouched());
    }
}

#[test]
fn sideways_and_backward_are_slowed_and_a_diagonal_is_never_faster() {
    // Modern: 5 m/s forward, 0.9 sideways, 0.8 backward.
    let mut app = lab(&preset(Modern), &[]);
    let forward = speed_holding(&mut app, &[KeyCode::KeyW], 1.5);
    let sideways = speed_holding(&mut app, &[KeyCode::KeyD], 1.5);
    let backward = speed_holding(&mut app, &[KeyCode::KeyS], 1.5);
    assert!((sideways - 4.5).abs() < 0.05, "sideways {sideways}");
    assert!((backward - 4.0).abs() < 0.05, "backward {backward}");

    let diagonal = speed_holding(&mut app, &[KeyCode::KeyW, KeyCode::KeyD], 1.5);
    // Half of the direction goes forward at 1, half sideways at 0.9.
    let expected = 5.0 * (0.5_f32 + 0.5 * 0.81).sqrt();
    assert!((diagonal - expected).abs() < 0.05, "diagonal {diagonal}");
    assert!(diagonal < forward + 0.01, "no diagonal bonus");

    let back_diagonal = speed_holding(&mut app, &[KeyCode::KeyS, KeyCode::KeyA], 1.5);
    assert!(back_diagonal < forward, "{back_diagonal}");

    // Tactical: every direction at the same speed, the diagonal too.
    let mut app = lab(&preset(Tactical), &[]);
    for keys in [
        &[KeyCode::KeyD][..],
        &[KeyCode::KeyS],
        &[KeyCode::KeyW, KeyCode::KeyA],
    ] {
        let reached = speed_holding(&mut app, keys, 1.5);
        assert!((reached - 4.5).abs() < 0.05, "{keys:?}: {reached}");
    }
}

#[test]
fn it_speeds_up_and_slows_down_at_the_rates_of_the_preset() {
    // Modern: 35 m/s² up, 45 m/s² down. The speed shown is the one of the
    // step before: after six steps, five of them count.
    let mut app = lab(&preset(Modern), &[]);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 0.1, 60.0);
    assert!(
        (speed(&app) - 35.0 * 5.0 / 60.0).abs() < 0.05,
        "{}",
        speed(&app)
    );
    run(&mut app, 1.0, 60.0);
    key(&mut app, KeyCode::KeyW, false);
    run(&mut app, 4.0 / 60.0, 60.0);
    assert!(
        (speed(&app) - (5.0 - 45.0 * 3.0 / 60.0)).abs() < 0.05,
        "{}",
        speed(&app)
    );
    run(&mut app, 0.1, 60.0);
    assert!(speed(&app) < 0.01);

    // Realistic is heavy: 15 m/s², still under walking speed after 0.1 s.
    let mut app = lab(&preset(Realistic), &[]);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 0.1, 60.0);
    assert!(speed(&app) < 2.0, "{}", speed(&app));
}

#[test]
fn a_jump_reaches_the_height_and_lasts_the_time_its_values_give() {
    for name in [Tactical, Modern, Arena, Realistic] {
        let data = preset(name);
        let mut app = lab(&data, &[]);
        let (height, duration) = jump(&mut app, 60.0).unwrap_or_else(|| panic!("{name:?} jumps"));
        // The movement of a step is the average of the speed before and
        // after it, so the height is the theoretical one. What is left: the
        // top can fall between two steps (g·dt²/8, under 1 mm), and the
        // ground is seen one step after it is touched.
        assert!(
            (height - data.jump_height()).abs() < 0.01,
            "{name:?}: {height} m for {} m",
            data.jump_height()
        );
        assert!(
            (duration - data.jump_duration()).abs() <= 2.0 * STEP + 1e-4,
            "{name:?}: {duration} s for {} s",
            data.jump_duration()
        );
        assert!(motor(&app).is_grounded());
    }
}

#[test]
fn a_preset_without_jump_does_not_jump_but_still_falls() {
    let data = preset(Retro);
    let platform = solid(20, "Platform", [0.0, 1.0, 0.0], [4.0, 2.0, 4.0]);
    let mut app = lab_at(60.0, &data, [0.0, 2.0, 0.0], &[platform]);
    assert!(jump(&mut app, 60.0).is_none(), "Space does nothing");
    assert!(motor(&app).is_grounded());

    // Running off the platform: gravity applies, and with no air control
    // the speed it left with is kept, keys released or not.
    key(&mut app, KeyCode::KeyW, true);
    while motor(&app).is_grounded() {
        app.update();
    }
    key(&mut app, KeyCode::KeyW, false);
    run(&mut app, 0.2, 60.0);
    assert!(motor(&app).vertical_speed() < -3.0, "it falls");
    assert!(
        (speed(&app) - 8.0).abs() < 0.05,
        "speed kept: {}",
        speed(&app)
    );
    run(&mut app, 1.0, 60.0);
    let landed = position(&mut app);
    assert!(
        motor(&app).is_grounded() && landed.y < 1.0,
        "y {}",
        landed.y
    );
}

/// Walks off the edge of a platform and gives the app at the first step in the air.
fn off_the_edge(data: &FirstPersonControllerData) -> App {
    let platform = solid(20, "Platform", [0.0, 1.0, 0.0], [4.0, 2.0, 4.0]);
    let mut app = lab_at(60.0, data, [0.0, 2.0, 0.0], &[platform]);
    key(&mut app, KeyCode::KeyW, true);
    for _ in 0..600 {
        if !motor(&app).is_grounded() {
            return app;
        }
        app.update();
    }
    panic!("never left the platform");
}

fn press_jump(app: &mut App) {
    key(app, KeyCode::Space, true);
    app.update();
    key(app, KeyCode::Space, false);
    app.update();
}

#[test]
fn coyote_time_lets_a_late_jump_through_and_only_once() {
    // Modern: 0.08 s. Three steps after the edge is 0.05 s.
    let mut app = off_the_edge(&preset(Modern));
    run(&mut app, 2.0 / 60.0, 60.0);
    press_jump(&mut app);
    assert!(motor(&app).vertical_speed() > 3.0, "the late jump works");
    // A second press, still within 0.08 s of the edge, must not jump again.
    let before = motor(&app).vertical_speed();
    press_jump(&mut app);
    assert!(motor(&app).vertical_speed() < before, "no double jump");

    // Too late: 0.2 s after the edge.
    let mut app = off_the_edge(&preset(Modern));
    run(&mut app, 0.2, 60.0);
    press_jump(&mut app);
    assert!(motor(&app).vertical_speed() < 0.0);

    // Tactical has none: one step after the edge is already too late.
    let mut app = off_the_edge(&preset(Tactical));
    app.update();
    press_jump(&mut app);
    assert!(motor(&app).vertical_speed() < 0.0, "no coyote time");

    // A jump from the ground is not followed by a free one in the air.
    let mut app = lab(&preset(Modern), &[]);
    press_jump(&mut app);
    let rising = motor(&app).vertical_speed();
    press_jump(&mut app);
    assert!(motor(&app).vertical_speed() < rising);
}

/// Jumps, presses Space again this long before landing, and tells whether
/// the character left the ground a second time.
fn jumps_again_when_pressed_before_landing(data: &FirstPersonControllerData, early: f32) -> bool {
    let mut app = lab(data, &[]);
    key(&mut app, KeyCode::Space, true);
    app.update();
    key(&mut app, KeyCode::Space, false);
    run(&mut app, f64::from(data.jump_duration() - early), 60.0);
    assert!(!motor(&app).is_grounded(), "still in the air");
    key(&mut app, KeyCode::Space, true);
    app.update();
    key(&mut app, KeyCode::Space, false);
    let (landings, _) = motor(&app).landing();
    for _ in 0..30 {
        app.update();
        if motor(&app).landing().0 > landings {
            break;
        }
    }
    run(&mut app, 0.1, 60.0);
    !motor(&app).is_grounded() && motor(&app).landing().0 > landings
}

#[test]
fn the_jump_buffer_keeps_an_early_press_for_its_time_only() {
    // Modern keeps a press 0.1 s.
    assert!(jumps_again_when_pressed_before_landing(
        &preset(Modern),
        0.06
    ));
    assert!(!jumps_again_when_pressed_before_landing(
        &preset(Modern),
        0.25
    ));
    // Realistic keeps none.
    assert!(!jumps_again_when_pressed_before_landing(
        &preset(Realistic),
        0.06
    ));
}

#[test]
fn a_press_is_never_lost_between_two_steps_even_without_buffer() {
    // Realistic has no buffer. Pictures faster and slower than the physics.
    let data = preset(Realistic);
    for frame_hz in [30.0, 60.0, 120.0, 144.0] {
        let mut app = lab_at(frame_hz, &data, [0.0; 3], &[]);
        // Press and release within one picture.
        key(&mut app, KeyCode::Space, true);
        app.update();
        key(&mut app, KeyCode::Space, false);
        let mut highest = 0.0_f32;
        for _ in 0..(1.5 * frame_hz) as u32 {
            app.update();
            highest = highest.max(motor(&app).vertical_speed());
        }
        assert!(highest > 2.0, "{frame_hz} Hz: the jump happened");
        assert!(
            motor(&app).is_grounded(),
            "{frame_hz} Hz: and it jumped once"
        );
    }
}

#[test]
fn holding_jump_hops_again_only_with_auto_bunny_hop() {
    let hops = |data: &FirstPersonControllerData| {
        let mut app = lab(data, &[]);
        // Settling on the floor at the start was a landing too.
        let before = motor(&app).landing().0;
        key(&mut app, KeyCode::Space, true);
        run(&mut app, 3.0, 60.0);
        motor(&app).landing().0 - before
    };
    // Arena: a jump lasts 0.7 s, so four landings in 3 s.
    assert!(hops(&preset(Arena)) >= 3, "{}", hops(&preset(Arena)));
    assert_eq!(hops(&preset(Modern)), 1, "one press, one jump");
    let mut manual = preset(Arena);
    manual.jump.auto_bunny_hop = false;
    assert_eq!(hops(&manual), 1);
}

#[test]
fn arena_keeps_its_momentum_in_the_air_and_through_a_bunny_hop() {
    let mut app = lab(&preset(Arena), &[]);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 1.0, 60.0);
    assert!((speed(&app) - 8.0).abs() < 0.05);
    // Jump, let go of forward: nothing slows it down in the air.
    key(&mut app, KeyCode::Space, true);
    app.update();
    key(&mut app, KeyCode::KeyW, false);
    run(&mut app, 0.5, 60.0);
    assert!(!motor(&app).is_grounded());
    assert!(
        (speed(&app) - 8.0).abs() < 0.05,
        "in the air: {}",
        speed(&app)
    );
    // Space is still down: it hops on landing, and loses no speed doing so.
    run(&mut app, 0.5, 60.0);
    assert!(motor(&app).landing().0 >= 1 && !motor(&app).is_grounded());
    assert!(
        (speed(&app) - 8.0).abs() < 0.2,
        "after the hop: {}",
        speed(&app)
    );
    // On the ground with no key, friction stops it.
    key(&mut app, KeyCode::Space, false);
    run(&mut app, 1.5, 60.0);
    assert!(motor(&app).is_grounded() && speed(&app) < 0.01);

    // Modern in the same jump slows down: 8 m/s² toward standing still.
    let mut app = lab(&preset(Modern), &[]);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 1.0, 60.0);
    key(&mut app, KeyCode::Space, true);
    app.update();
    key(&mut app, KeyCode::KeyW, false);
    key(&mut app, KeyCode::Space, false);
    run(&mut app, 0.4, 60.0);
    assert!(!motor(&app).is_grounded());
    assert!(
        (speed(&app) - (5.0 - 8.0 * 0.4)).abs() < 0.3,
        "{}",
        speed(&app)
    );
}

#[test]
fn falling_never_goes_faster_than_the_maximum() {
    let mut data = preset(Modern);
    data.jump.max_fall_speed = 6.0;
    let mut app = lab_at(60.0, &data, [0.0, 30.0, 0.0], &[]);
    let mut fastest = 0.0_f32;
    for _ in 0..120 {
        app.update();
        fastest = fastest.min(motor(&app).vertical_speed());
    }
    assert!((fastest + 6.0).abs() < 1e-3, "{fastest}");
}

#[test]
fn crouching_lowers_the_capsule_and_standing_up_needs_room() {
    // A slab 1.4 m above the floor, from z = -3 to z = -9: too low to walk
    // under (1.8 m), high enough crouched (1.1 m).
    let slab = solid(20, "Low Ceiling", [0.0, 1.65, -6.0], [6.0, 0.5, 6.0]);
    let data = preset(Modern);

    let mut standing = lab(&data, std::slice::from_ref(&slab));
    key(&mut standing, KeyCode::KeyW, true);
    run(&mut standing, 3.0, 60.0);
    let stopped = position(&mut standing);
    assert!(
        stopped.z > -3.0,
        "standing, the slab stops it: z {}",
        stopped.z
    );

    let mut app = lab(&data, &[slab]);
    let height = position(&mut app).y;
    key(&mut app, KeyCode::KeyC, true);
    run(&mut app, 0.2, 60.0);
    assert!(motor(&app).is_crouched() && motor(&app).is_grounded());
    // The feet stay where they are: the object does not move when crouching.
    assert!((position(&mut app).y - height).abs() < 0.01);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 3.0, 60.0);
    let under = position(&mut app);
    assert!(
        under.z < -5.0 && under.z > -8.5,
        "under the slab: z {}",
        under.z
    );

    // Letting go of C under the slab: no room, it stays down and slow.
    key(&mut app, KeyCode::KeyW, false);
    key(&mut app, KeyCode::KeyC, false);
    run(&mut app, 0.5, 60.0);
    assert!(
        motor(&app).is_crouched(),
        "it cannot stand up under the slab"
    );
    assert!((position(&mut app).y - height).abs() < 0.01);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 0.5, 60.0);
    assert!((speed(&app) - 2.0).abs() < 0.05, "{}", speed(&app));

    // Out the other side, it stands up by itself and walks again.
    run(&mut app, 3.0, 60.0);
    assert!(position(&mut app).z < -9.5);
    assert!(!motor(&app).is_crouched());
    assert!((speed(&app) - 5.0).abs() < 0.05);
}

#[test]
fn steps_and_slopes_follow_the_collision_values() {
    // Modern climbs 0.35 m: a 0.3 m step yes, a 0.5 m step no.
    let step = |height: f32| solid(20, "Step", [0.0, height / 2.0, -6.0], [6.0, height, 6.0]);
    let mut app = lab(&preset(Modern), &[step(0.3)]);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 1.2, 60.0);
    let on = position(&mut app);
    assert!(on.z < -4.0 && on.y > 1.15, "on the step: {on}");

    let mut app = lab(&preset(Modern), &[step(0.5)]);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 2.0, 60.0);
    assert!(position(&mut app).z > -3.0, "too tall");

    // A 40° slope starting 2 m ahead: over the 35° of Realistic, under the
    // 50° of Arena, which is halfway up it after a second.
    let climbed = |name, seconds| {
        let mut app = lab(&preset(name), &[slope(40.0)]);
        key(&mut app, KeyCode::KeyW, true);
        run(&mut app, seconds, 60.0);
        position(&mut app).y
    };
    assert!(climbed(Realistic, 4.0) < 1.5, "{}", climbed(Realistic, 4.0));
    assert!(climbed(Arena, 1.0) > 3.0, "{}", climbed(Arena, 1.0));
}

#[test]
fn a_ceiling_stops_a_jump() {
    // 2.2 m of room: a 1.8 m character can only rise 0.4 m of its 1.23 m jump.
    let slab = solid(20, "Ceiling", [0.0, 2.45, 0.0], [6.0, 0.5, 6.0]);
    let mut app = lab(&preset(Arena), &[slab]);
    let (height, duration) = jump(&mut app, 60.0).unwrap();
    assert!(height < 0.42, "{height}");
    assert!(duration < 0.6, "it comes straight back down: {duration}");
}

#[test]
fn the_picture_rate_changes_nothing() {
    let data = preset(Modern);
    let mut results = Vec::new();
    for frame_hz in [30.0, 60.0, 120.0, 144.0] {
        let mut app = lab_at(frame_hz, &data, [0.0; 3], &[]);
        key(&mut app, KeyCode::KeyW, true);
        run(&mut app, 2.0, frame_hz);
        let walked = -position(&mut app).z;
        let reached = speed(&app);
        key(&mut app, KeyCode::KeyW, false);
        run(&mut app, 1.0, frame_hz);
        let (height, duration) = jump(&mut app, frame_hz).unwrap();
        results.push((frame_hz, walked, reached, height, duration));
    }
    let (_, walked, _, height, duration) = results[1];
    for (frame_hz, w, reached, h, d) in results {
        // The place drawn is between two steps: within one step of movement.
        assert!(
            (w - walked).abs() < 5.0 / 60.0 + 0.01,
            "{frame_hz} Hz: {w} m"
        );
        assert!((reached - 5.0).abs() < 0.05, "{frame_hz} Hz: {reached} m/s");
        assert!((h - height).abs() < 0.02, "{frame_hz} Hz: {h} m");
        assert!((d - duration).abs() < 0.07, "{frame_hz} Hz: {d} s");
    }
}

#[test]
fn the_camera_sits_at_the_eyes_and_takes_the_field_of_view_of_the_controller() {
    let data = preset(Modern);
    let mut app = lab(&data, &[]);
    assert!(app.world().resource::<PointerCapture>().wanted);
    let feet = position(&mut app).y - 0.9;
    assert!(
        (eyes(&app).y - feet - 1.65).abs() < 0.01,
        "{}",
        eyes(&app).y
    );
    assert!(
        (fov_degrees(&app) - 65.0).abs() < 0.01,
        "{}",
        fov_degrees(&app)
    );

    // Sprinting opens the view by 8°; it closes again afterward.
    key(&mut app, KeyCode::KeyW, true);
    key(&mut app, KeyCode::ShiftLeft, true);
    run(&mut app, 1.5, 60.0);
    assert!(
        (fov_degrees(&app) - 73.0).abs() < 0.1,
        "{}",
        fov_degrees(&app)
    );
    key(&mut app, KeyCode::ShiftLeft, false);
    run(&mut app, 1.5, 60.0);
    assert!((fov_degrees(&app) - 65.0).abs() < 0.1);
    key(&mut app, KeyCode::KeyW, false);
    run(&mut app, 1.0, 60.0);

    // Crouching brings the eyes down with the head: 1.8 m to 1.1 m.
    key(&mut app, KeyCode::KeyC, true);
    run(&mut app, 1.0, 60.0);
    // Walking settled the body a little lower: measure from where it is now.
    let feet = position(&mut app).y - 0.9;
    assert!(
        (eyes(&app).y - feet - 0.95).abs() < 0.01,
        "{}",
        eyes(&app).y - feet
    );
    key(&mut app, KeyCode::KeyC, false);
    run(&mut app, 1.0, 60.0);
    assert!((eyes(&app).y - feet - 1.65).abs() < 0.01);

    // Each preset has its own field of view.
    for (name, degrees) in [(Tactical, 60.0), (Arena, 80.0), (Retro, 75.0)] {
        let app = lab(&preset(name), &[]);
        assert!((fov_degrees(&app) - degrees).abs() < 0.01, "{name:?}");
    }
}

/// Walks, strafes, jumps and lands, and gives where the body ended and how
/// far the view moved away from its resting place on the way.
fn a_walk(data: &FirstPersonControllerData) -> (Vec3, f32, f32, f32) {
    let mut app = lab(data, &[]);
    let rest = eyes(&app).y - position(&mut app).y;
    let (mut bob, mut roll, mut fov) = (0.0_f32, 0.0_f32, 0.0_f32);
    let base = fov_degrees(&app);
    let mut watch = |app: &mut App, seconds: f64| {
        for _ in 0..(seconds * 60.0) as u32 {
            app.update();
            let view = app.world().get::<FirstPersonCamera>(camera(app)).unwrap();
            roll = if view.roll().abs() > roll.abs() {
                view.roll()
            } else {
                roll
            };
            bob = bob.max((eyes(app).y - position(app).y - rest).abs());
            fov = fov.max((fov_degrees(app) - base).abs());
        }
    };
    key(&mut app, KeyCode::KeyW, true);
    key(&mut app, KeyCode::ShiftLeft, true);
    watch(&mut app, 1.0);
    key(&mut app, KeyCode::KeyW, false);
    key(&mut app, KeyCode::ShiftLeft, false);
    key(&mut app, KeyCode::KeyD, true);
    watch(&mut app, 1.0);
    key(&mut app, KeyCode::Space, true);
    watch(&mut app, 0.05);
    key(&mut app, KeyCode::Space, false);
    watch(&mut app, 1.0);
    key(&mut app, KeyCode::KeyD, false);
    watch(&mut app, 0.5);
    (position(&mut app), bob, roll, fov)
}

#[test]
fn camera_effects_show_and_never_move_the_body() {
    let with = preset(Modern);
    let mut without = with;
    without.view.head_bob = false;
    without.view.tilt = false;
    without.view.fov_effects = false;
    without.view.landing_dip = 0.0;

    let (body, bob, roll, fov) = a_walk(&with);
    assert!(bob > 0.02 && bob < 0.09, "bob and landing dip: {bob}");
    // Strafing right leans right: a negative roll, about 1.5° at 0.9 of walking speed.
    assert!(roll < -0.02 && roll > -0.03, "roll {roll}");
    assert!((fov - 8.0).abs() < 0.2, "fov {fov}");

    let (plain_body, bob, roll, fov) = a_walk(&without);
    assert!(bob < 1e-4, "no bob, no dip: {bob}");
    assert!(roll.abs() < 1e-6 && fov < 1e-3);
    // Same keys, same place, to the last digit: the effects are drawn only.
    assert_eq!(body, plain_body);
}

#[test]
fn a_switched_off_controller_leaves_the_object_alone() {
    let mut data = to_value(&preset(Modern));
    data["enabled"] = false.into();
    let scene = SceneFile::from_json(&format!(
        r#"{{"schemaVersion":1,"id":"scene-test","name":"Test","objects":[{}]}}"#,
        object(
            PLAYER,
            "Player",
            [0.0, 3.0, 0.0],
            &format!(r#","FirstPersonController":{data}"#)
        )
    ))
    .unwrap();
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        bevy::input::InputPlugin,
        SimulationPlugin,
        BehaviorsPlugin,
    ))
    .init_resource::<ObjectIndex>();
    spawn_scene(app.world_mut(), &scene);
    for _ in 0..30 {
        app.update();
    }
    assert!(app.world().get::<CharacterMotor>(player(&app)).is_none());
    assert_eq!(position(&mut app).y, 3.0);
}

#[test]
fn live_values_come_under_the_name_of_the_controller() {
    let mut app = lab(&preset(Modern), &[]);
    key(&mut app, KeyCode::KeyC, true);
    run(&mut app, 0.2, 60.0);
    let values = live_values(app.world_mut());
    let mine = &values[id(PLAYER).to_string()];
    assert_eq!(mine["FirstPersonController"]["grounded"], true);
    assert_eq!(mine["FirstPersonController"]["crouched"], true);
    assert!(mine.get("CharacterMotor").is_none());
}

#[test]
fn the_models_are_what_the_presets_say() {
    assert_eq!(preset(Arena).movement.model, MovementModel::Arena);
    assert_eq!(preset(Modern).movement.model, MovementModel::Standard);
}

#[test]
fn a_kill_zone_sends_the_controller_back_standing_and_still() {
    // A zone across the way, 4 m ahead, as in the First Person template.
    let pit = zone(
        11,
        "Pit",
        [0.0, 1.0, -4.0],
        [20.0, 2.0, 1.0],
        r#""KillZone":{}"#,
    );
    let mut app = lab(&preset(Modern), &[pit]);
    let start = position(&mut app);
    // Crouched and walking: the lower capsule is caught like the standing one.
    key(&mut app, KeyCode::KeyC, true);
    key(&mut app, KeyCode::KeyW, true);
    let mut respawns = 0;
    let mut farthest = 0.0_f32;
    for _ in 0..360 {
        app.update();
        farthest = farthest.min(position(&mut app).z);
        respawns += count::<Respawned>(&mut app);
    }
    assert!(respawns >= 1, "{respawns} respawns in 6 s");
    assert!(farthest > -4.0, "never through the zone: z {farthest}");
    key(&mut app, KeyCode::KeyW, false);
    key(&mut app, KeyCode::KeyC, false);
    run(&mut app, 1.0, 60.0);
    assert!(!motor(&app).is_crouched() && motor(&app).is_grounded());
    assert!((position(&mut app).y - start.y).abs() < 0.03);

    // Running into it: put back at the start, the speed starting from zero.
    key(&mut app, KeyCode::KeyW, true);
    key(&mut app, KeyCode::ShiftLeft, true);
    let mut seen = false;
    for _ in 0..180 {
        app.update();
        if count::<Respawned>(&mut app) > 0 {
            seen = true;
            break;
        }
    }
    assert!(seen, "the sprint reached the zone");
    // The speed shown is the one of the step before: look two steps later.
    app.update();
    app.update();
    assert!(position(&mut app).z > -0.5, "z {}", position(&mut app).z);
    assert!(speed(&app) < 1.5, "not at sprint speed: {}", speed(&app));
}
