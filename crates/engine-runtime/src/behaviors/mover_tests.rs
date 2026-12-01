//! Mover, and the prompt of an Interactable, in a running world.

use bevy::prelude::*;

use super::interface::InteractionPrompt;
use super::tests::{id, object, run, world};
use super::*;
use crate::scene::ObjectIndex;

const GATE: u128 = 70;
const LEVER: u128 = 71;
const FAR: u128 = 72;

fn entity(app: &App, n: u128) -> Entity {
    app.world().resource::<ObjectIndex>().get(id(n)).unwrap()
}

fn ask(app: &mut App, n: u128, component: &str, action: &str) {
    let target = entity(app, n);
    app.world_mut().write_message(ActionRequest {
        target,
        component: component.into(),
        action: action.into(),
        parameters: Default::default(),
    });
}

/// Every Mover event seen, in order: messages last two frames only.
#[derive(Resource, Default)]
struct Seen(Vec<&'static str>);

fn record(mut seen: ResMut<Seen>, mut events: MessageReader<BehaviorEvent>) {
    seen.0.extend(
        events
            .read()
            .filter(|event| event.component == "Mover")
            .map(|event| event.event),
    );
}

fn height(app: &App, n: u128) -> f32 {
    app.world()
        .get::<Transform>(entity(app, n))
        .unwrap()
        .translation
        .y
}

#[test]
fn a_mover_slides_open_and_closed_smoothly_and_says_so_once() {
    let gate = object(
        GATE,
        "Gate",
        [5.0, 1.0, 0.0],
        r#","Collider":{"shape":{"box":{"size":[1,1,1]}}},"Mover":{"offset":[0,4,0],"duration":1}"#,
    );
    let mut app = world(60.0, "{}", &[gate]);
    app.init_resource::<Seen>().add_systems(Last, record);
    assert_eq!(height(&app, GATE), 1.0);

    ask(&mut app, GATE, "Mover", "open");
    run(&mut app, 0.5, 60.0);
    let halfway = height(&app, GATE);
    assert!((halfway - 3.0).abs() < 0.2, "halfway up: {halfway}");
    run(&mut app, 0.6, 60.0);
    assert!((height(&app, GATE) - 5.0).abs() < 1e-4, "at its offset");
    assert_eq!(app.world().resource::<Seen>().0, ["opened"]);

    // Open again: already there, nothing happens.
    ask(&mut app, GATE, "Mover", "open");
    run(&mut app, 0.2, 60.0);
    assert_eq!(app.world().resource::<Seen>().0, ["opened"]);

    ask(&mut app, GATE, "Mover", "toggle");
    run(&mut app, 1.2, 60.0);
    assert!(
        (height(&app, GATE) - 1.0).abs() < 1e-4,
        "back where it started"
    );
    assert_eq!(app.world().resource::<Seen>().0, ["opened", "closed"]);
    let live = live_values(app.world_mut());
    assert_eq!(live[id(GATE).to_string()]["Mover"]["open"], false);
}

#[test]
fn the_prompt_shows_what_the_player_can_use_and_not_a_deactivated_one() {
    // The player stands at the origin, facing -Z.
    let lever = object(
        LEVER,
        "Lever",
        [0.0, 1.0, -1.5],
        r#","Interactable":{"prompt":"E  OPEN"}"#,
    );
    let far = object(
        FAR,
        "Far",
        [0.0, 1.0, -12.0],
        r#","Interactable":{"prompt":"E  FAR"}"#,
    );
    let mut app = world(60.0, "{}", &[lever, far]);
    run(&mut app, 0.1, 60.0);
    assert_eq!(
        app.world().resource::<InteractionPrompt>().shown(),
        Some("E  OPEN")
    );

    // Deactivated, like an opened door: no prompt, and E uses nothing.
    ask(&mut app, LEVER, "Transform", "deactivate");
    run(&mut app, 0.1, 60.0);
    assert_eq!(app.world().resource::<InteractionPrompt>().shown(), None);
}
