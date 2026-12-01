//! Activate and Deactivate in a real physics world.

use bevy::prelude::*;
use bevy_rapier3d::prelude::{ColliderDisabled, RigidBodyDisabled};

use super::tests::{id, object, run, world};
use super::*;
use crate::scene::ObjectIndex;

const PLATFORM: u128 = 60;
const STEP: u128 = 61;
const HIDDEN: u128 = 62;
const CRATE: u128 = 63;

fn entity(app: &App, n: u128) -> Entity {
    app.world().resource::<ObjectIndex>().get(id(n)).unwrap()
}

fn ask(app: &mut App, n: u128, action: &str) {
    let target = entity(app, n);
    app.world_mut().write_message(ActionRequest {
        target,
        component: "Transform".into(),
        action: action.into(),
        parameters: Default::default(),
    });
}

fn has<C: Component>(app: &App, n: u128) -> bool {
    app.world().get::<C>(entity(app, n)).is_some()
}

/// A platform at 5 m with a crate on it, a step under the platform (its
/// child), and a hidden piece under it that the scene made inactive.
fn scene() -> App {
    let box_collider = r#""Collider":{"shape":{"box":{"size":[1,1,1]}}}"#;
    let platform = object(
        PLATFORM,
        "Platform",
        [10.0, 5.0, 0.0],
        &format!(r#",{box_collider}"#),
    )
    .replace(
        r#""Transform":{"position":[10,5,0]}"#,
        r#""Transform":{"position":[10,5,0],"scale":[4,0.5,4]}"#,
    );
    let step = object(
        STEP,
        "Step",
        [0.0, 1.0, 0.0],
        &format!(r#",{box_collider}"#),
    )
    .replace(
        r#""parent":null"#,
        &format!(r#""parent":"{}""#, id(PLATFORM)),
    );
    let hidden = object(
        HIDDEN,
        "Hidden",
        [0.0, 2.0, 0.0],
        &format!(r#",{box_collider}"#),
    )
    .replace(
        r#""parent":null"#,
        &format!(r#""parent":"{}""#, id(PLATFORM)),
    )
    .replace(r#""active":true"#, r#""active":false"#);
    let falling = object(
        CRATE,
        "Crate",
        [10.0, 6.0, 0.0],
        &format!(r#",{box_collider},"RigidBody":{{"type":"dynamic"}}"#),
    );
    world(60.0, "{}", &[platform, step, hidden, falling])
}

fn height(app: &App, n: u128) -> f32 {
    app.world()
        .get::<Transform>(entity(app, n))
        .unwrap()
        .translation
        .y
}

#[test]
fn deactivate_hides_and_lets_things_through_and_activate_brings_it_back() {
    let mut app = scene();
    run(&mut app, 0.5, 60.0);
    let resting = height(&app, CRATE);
    assert!(resting > 5.0, "the crate rests on the platform: {resting}");

    ask(&mut app, PLATFORM, "deactivate");
    run(&mut app, 0.1, 60.0);
    assert_eq!(
        app.world().get::<Visibility>(entity(&app, PLATFORM)),
        Some(&Visibility::Hidden)
    );
    assert!(has::<ColliderDisabled>(&app, PLATFORM));
    assert!(
        has::<ColliderDisabled>(&app, STEP),
        "everything under it too"
    );
    run(&mut app, 0.5, 60.0);
    assert!(
        height(&app, CRATE) < resting - 0.5,
        "the crate fell through"
    );

    ask(&mut app, PLATFORM, "activate");
    run(&mut app, 0.1, 60.0);
    assert_eq!(
        app.world().get::<Visibility>(entity(&app, PLATFORM)),
        Some(&Visibility::Inherited)
    );
    assert!(!has::<ColliderDisabled>(&app, PLATFORM) && !has::<RigidBodyDisabled>(&app, PLATFORM));
    assert!(!has::<ColliderDisabled>(&app, STEP));
    assert!(
        has::<ColliderDisabled>(&app, HIDDEN),
        "what the scene made inactive stays so"
    );
    assert_eq!(
        app.world().get::<Visibility>(entity(&app, HIDDEN)),
        Some(&Visibility::Hidden)
    );
}
