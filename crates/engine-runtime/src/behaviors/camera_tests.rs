//! Third Person Camera, Top Down Camera and Aim Controller around a
//! character in a real physics world.

use bevy::prelude::*;

use super::input::send_mouse_motion;
use super::tests::{
    CAMERA, DEFAULTS, PLAYER, id, key, object, player, position, run, solid, world,
};
use super::*;
use crate::scene::ObjectIndex;

/// Radians of view per point of mouse, as in the cameras.
const RADIANS_PER_POINT: f32 = 0.0025;

fn camera_object(components: &str) -> String {
    object(
        CAMERA,
        "Camera",
        [0.0, 5.0, 5.0],
        &format!(
            r#","Camera":{{}},{}"#,
            components.replace("PLAYER", &id(PLAYER).to_string())
        ),
    )
}

/// The player of the test world with an Aim Controller on top.
fn aiming(mode: &str) -> String {
    format!(r#"{{"speed":4}},"AimController":{{"mode":"{mode}"}}"#)
}

fn view(app: &App) -> Transform {
    let camera = app
        .world()
        .resource::<ObjectIndex>()
        .get(id(CAMERA))
        .unwrap();
    *app.world().get::<Transform>(camera).unwrap()
}

fn facing(app: &App) -> Vec3 {
    app.world()
        .get::<Transform>(player(app))
        .unwrap()
        .forward()
        .as_vec3()
}

#[test]
fn the_third_person_camera_stays_behind_its_target_and_looks_at_it() {
    let camera = camera_object(r#""ThirdPersonCamera":{"target":"PLAYER"}"#);
    let mut app = world(60.0, &aiming("moveDirection"), &[camera]);
    assert!(app.world().resource::<PointerCapture>().wanted);

    let pivot = position(&mut app) + Vec3::Y * 0.6;
    let eye = view(&app);
    assert!(
        (eye.translation.distance(pivot) - 4.0).abs() < 0.02,
        "{}",
        eye.translation.distance(pivot)
    );
    assert!(
        eye.translation.z > pivot.z + 3.5,
        "behind: {}",
        eye.translation
    );
    assert!(eye.translation.y > pivot.y + 0.5, "and a little above");
    let to_pivot = (pivot - eye.translation).normalize();
    assert!(eye.forward().dot(to_pivot) > 0.999, "looking at it");

    // D goes right on the screen, and the character turns to face that way.
    key(&mut app, KeyCode::KeyD, true);
    run(&mut app, 1.5, 60.0);
    let place = position(&mut app);
    assert!(place.x > 4.0 && place.z.abs() < 0.2, "{place}");
    assert!(
        facing(&app).x > 0.99,
        "faces where it goes: {}",
        facing(&app)
    );
    // The camera followed without turning: the mouse turns it, not the keys.
    // At 4 m/s with a damping of 12 it trails by 4 / 12 = 0.33 m.
    let eye = view(&app);
    let trail = place.x - eye.translation.x;
    assert!((trail - 4.0 / 12.0).abs() < 0.05, "trailing by {trail} m");
    assert!(eye.forward().x.abs() < 1e-4);
    // Stopping keeps the direction it faced.
    key(&mut app, KeyCode::KeyD, false);
    run(&mut app, 0.5, 60.0);
    assert!(facing(&app).x > 0.99);
}

#[test]
fn the_mouse_orbits_and_forward_follows_the_view() {
    let camera = camera_object(r#""ThirdPersonCamera":{"target":"PLAYER"}"#);
    let mut app = world(60.0, &aiming("moveDirection"), &[camera]);
    // Nothing until the pointer is captured.
    send_mouse_motion(app.world_mut(), Vec2::new(400.0, 0.0));
    app.update();
    assert!(view(&app).forward().x.abs() < 1e-4);

    app.world_mut().resource_mut::<PointerCapture>().granted = true;
    let quarter = std::f32::consts::FRAC_PI_2 / RADIANS_PER_POINT;
    send_mouse_motion(app.world_mut(), Vec2::new(quarter, 0.0));
    app.update();
    let eye = view(&app);
    let pivot = position(&mut app) + Vec3::Y * 0.6;
    assert!(eye.forward().x > 0.9, "the view looks toward +X");
    assert!(eye.translation.x < pivot.x - 3.5, "from the other side");
    assert!((eye.translation.distance(pivot) - 4.0).abs() < 0.05);
    // The character did not turn with the view: only moving turns it.
    assert!(facing(&app).z < -0.99);

    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 1.5, 60.0);
    let place = position(&mut app);
    assert!(place.x > 4.0 && place.z.abs() < 0.2, "{place}");
    assert!(facing(&app).x > 0.99);

    // Looking up and down stops at the limits: 70° down, 30° up.
    send_mouse_motion(app.world_mut(), Vec2::new(0.0, 100_000.0));
    app.update();
    assert!((view(&app).forward().y + 70.0_f32.to_radians().sin()).abs() < 1e-3);
    send_mouse_motion(app.world_mut(), Vec2::new(0.0, -200_000.0));
    app.update();
    assert!((view(&app).forward().y - 30.0_f32.to_radians().sin()).abs() < 1e-3);
}

#[test]
fn a_wall_behind_brings_the_camera_closer_instead_of_hiding_the_target() {
    // A wall whose face is 1.75 m behind the player; the camera wants 4 m.
    let wall = solid(20, "Wall", [0.0, 2.0, 2.0], [12.0, 4.0, 0.5]);
    let camera = camera_object(r#""ThirdPersonCamera":{"target":"PLAYER"}"#);
    let mut app = world(60.0, &aiming("moveDirection"), &[camera, wall]);
    let eye = view(&app).translation;
    // A sphere of 0.2 m around the camera stays on the player's side.
    assert!(
        eye.z < 1.75 - 0.2 + 0.02,
        "in front of the wall: z {}",
        eye.z
    );
    assert!(eye.z > 0.5, "but as far back as it can: z {}", eye.z);

    // Walking away from the wall: the camera goes back out to 4 m.
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 2.0, 60.0);
    key(&mut app, KeyCode::KeyW, false);
    run(&mut app, 1.0, 60.0);
    let pivot = position(&mut app) + Vec3::Y * 0.6;
    assert!((view(&app).translation.distance(pivot) - 4.0).abs() < 0.05);

    // Backing into the wall again: closer at once, never through it.
    key(&mut app, KeyCode::KeyS, true);
    let mut farthest = f32::MIN;
    for _ in 0..180 {
        app.update();
        farthest = farthest.max(view(&app).translation.z);
    }
    assert!(
        farthest < 1.75 - 0.2 + 0.05,
        "never through the wall: z {farthest}"
    );
}

#[test]
fn the_top_down_camera_follows_from_above_and_leaves_the_pointer_free() {
    let camera = camera_object(r#""TopDownCamera":{"target":"PLAYER"}"#);
    let mut app = world(60.0, &aiming("cursorGround"), &[camera]);
    assert!(!app.world().resource::<PointerCapture>().wanted);

    let offset = |app: &mut App| view(app).translation - position(app);
    let rest = offset(&mut app);
    assert!((rest.y - 12.0).abs() < 0.01, "{rest}");
    assert!(
        rest.x.abs() < 1e-3 && rest.z > 8.0,
        "south of the target: {rest}"
    );
    assert!((view(&app).forward().y + 55.0_f32.to_radians().sin()).abs() < 1e-3);

    // Walking: W goes up the screen (-Z), a diagonal is not faster.
    key(&mut app, KeyCode::KeyW, true);
    key(&mut app, KeyCode::KeyD, true);
    run(&mut app, 2.0, 60.0);
    let place = position(&mut app);
    assert!(place.x > 4.0 && place.z < -4.0, "{place}");
    let speed = app
        .world()
        .get::<CharacterMotor>(player(&app))
        .unwrap()
        .ground_speed();
    assert!((speed - 4.0).abs() < 0.05, "{speed}");
    // The camera trails a little while moving, and never turns.
    let trailing = offset(&mut app);
    assert!(
        trailing.distance(rest) > 0.1 && trailing.distance(rest) < 1.0,
        "{trailing}"
    );
    assert!(view(&app).forward().x.abs() < 1e-5);
    key(&mut app, KeyCode::KeyW, false);
    key(&mut app, KeyCode::KeyD, false);
    run(&mut app, 1.5, 60.0);
    assert!(
        offset(&mut app).distance(rest) < 0.01,
        "back in place when it stops"
    );

    // Aiming at the pointer: the keys did not turn the character, and with
    // no pointer to aim at it keeps facing where it faced.
    assert!(facing(&app).z < -0.99, "{}", facing(&app));
}

#[test]
fn an_orthographic_top_down_view_shows_its_height_in_meters() {
    let camera = camera_object(
        r#""TopDownCamera":{"target":"PLAYER","orthographic":true,"height":20,"tilt":1.5707964}"#,
    );
    let app = world(60.0, DEFAULTS, &[camera]);
    let entity = app
        .world()
        .resource::<ObjectIndex>()
        .get(id(CAMERA))
        .unwrap();
    match app.world().get::<Projection>(entity).unwrap() {
        Projection::Orthographic(orthographic) => assert!(
            matches!(
                orthographic.scaling_mode,
                bevy::camera::ScalingMode::FixedVertical { viewport_height } if viewport_height == 20.0
            ),
            "{:?}",
            orthographic.scaling_mode
        ),
        other => panic!("{other:?}"),
    }
    // Straight down from 20 m.
    assert!(view(&app).forward().y < -0.9999);
}

#[test]
fn aiming_with_the_camera_faces_where_it_looks() {
    let camera = camera_object(r#""ThirdPersonCamera":{"target":"PLAYER"}"#);
    let mut app = world(60.0, &aiming("cameraForward"), &[camera]);
    app.world_mut().resource_mut::<PointerCapture>().granted = true;
    let quarter = std::f32::consts::FRAC_PI_2 / RADIANS_PER_POINT;
    send_mouse_motion(app.world_mut(), Vec2::new(-quarter, 0.0));
    // A quarter turn at 720°/s takes an eighth of a second.
    run(&mut app, 0.05, 60.0);
    assert!(
        facing(&app).x < -0.1 && facing(&app).x > -0.99,
        "on its way"
    );
    run(&mut app, 0.3, 60.0);
    assert!(facing(&app).x < -0.99, "{}", facing(&app));
    let values = live_values(app.world_mut());
    let shown = values[id(PLAYER).to_string()]["AimController"]["facing"]
        .as_f64()
        .unwrap();
    assert!((shown - 90.0).abs() < 0.5, "{shown}");
}
