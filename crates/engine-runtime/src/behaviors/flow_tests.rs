//! Game Flow in a real physics world: End Game freezes the game but not
//! the frame, Restart starts the scene again with the same objects.

use bevy::prelude::*;
use bevy_rapier3d::prelude::RapierContextColliders;

use super::tests::{id, key, object, player, position, run, world};
use super::*;
use crate::scene::ObjectIndex;

const FLOW: u128 = 50;
const CRATE: u128 = 51;
const GAME: u128 = 52;

fn entity(app: &App, n: u128) -> Option<Entity> {
    app.world().resource::<ObjectIndex>().get(id(n))
}

fn ask(app: &mut App, n: u128, component: &str, action: &str, parameter: Option<(&str, f32)>) {
    let target = entity(app, n).unwrap();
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

fn colliders(app: &mut App) -> usize {
    let mut query = app.world_mut().query::<&RapierContextColliders>();
    query.single(app.world()).unwrap().colliders.len()
}

/// A floor, the player with health, the Game Flow object, a crate that
/// falls, and a score.
fn game() -> App {
    let flow = object(FLOW, "Game", [0.0, 0.0, 0.0], r#","GameFlow":{}"#);
    let falling = object(
        CRATE,
        "Crate",
        [3.0, 10.0, 0.0],
        r#","Collider":{"shape":{"box":{"size":[1,1,1]}}},"RigidBody":{"type":"dynamic"}"#,
    );
    let score = object(GAME, "Score", [0.0, 0.0, 0.0], r#","Score":{}"#);
    world(60.0, r#"{},"Health":{"max":100}"#, &[flow, falling, score])
}

fn height(app: &App, n: u128) -> f32 {
    app.world()
        .get::<Transform>(entity(app, n).unwrap())
        .unwrap()
        .translation
        .y
}

#[test]
fn end_game_freezes_physics_behaviors_and_keys_but_not_the_frame() {
    let mut app = game();
    ask(&mut app, FLOW, "GameFlow", "end", None);
    run(&mut app, 0.05, 60.0);
    assert!(state(&app).is_ended());
    let crate_at = height(&app, CRATE);
    let player_at = position(&mut app);
    let frames = app.world().resource::<bevy::diagnostic::FrameCount>().0;

    key(&mut app, KeyCode::KeyW, true);
    ask(&mut app, GAME, "Score", "add", Some(("amount", 5.0)));
    run(&mut app, 1.0, 60.0);
    key(&mut app, KeyCode::KeyW, false);

    assert_eq!(height(&app, CRATE), crate_at, "the crate no longer falls");
    assert_eq!(position(&mut app), player_at, "the player no longer walks");
    let score = app
        .world()
        .get::<Score>(entity(&app, GAME).unwrap())
        .unwrap();
    assert_eq!(score.value(), 0, "behaviors no longer run");
    let now = app.world().resource::<bevy::diagnostic::FrameCount>().0;
    assert!(now >= frames + 59, "frames go on: {frames} -> {now}");
    let live = live_values(app.world_mut());
    assert_eq!(live[id(FLOW).to_string()]["GameFlow"]["ended"], true);
}

#[test]
fn restart_starts_the_scene_again_with_the_same_objects_and_no_ghost() {
    let mut app = game();
    let bodies = colliders(&mut app);
    let start = position(&mut app);
    let player_before = player(&app);
    // Changes a restart must undo: health, score, a walk, a lost crate.
    let target = player(&app);
    app.world_mut().write_message(DamageRequest {
        target,
        amount: 40.0,
        source: None,
        kind: Default::default(),
    });
    ask(&mut app, GAME, "Score", "add", Some(("amount", 7.0)));
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 0.5, 60.0);
    key(&mut app, KeyCode::KeyW, false);
    let crate_entity = entity(&app, CRATE).unwrap();
    app.world_mut().entity_mut(crate_entity).despawn();
    ask(&mut app, FLOW, "GameFlow", "end", None);
    ask(&mut app, FLOW, "GameFlow", "restart", Some(("delay", 0.5)));
    run(&mut app, 0.3, 60.0);
    assert!(
        state(&app).is_ended(),
        "not yet: the delay runs while ended"
    );
    let left = state(&app).restart_in().unwrap();
    assert!((left - 0.2).abs() < 0.03, "{left} s left");

    run(&mut app, 0.3, 60.0);
    assert_eq!(state(&app), GameFlowState::default(), "the end is lifted");
    assert_ne!(player(&app), player_before, "new objects");
    assert!(entity(&app, CRATE).is_some(), "the destroyed crate is back");
    let health = app.world().get::<Health>(player(&app)).unwrap().current();
    assert_eq!(health, 100.0);
    let score = app
        .world()
        .get::<Score>(entity(&app, GAME).unwrap())
        .unwrap();
    assert_eq!(score.value(), 0);
    // Settle as at the start, then compare.
    run(&mut app, 0.5, 60.0);
    let again = position(&mut app);
    assert!(again.distance(start) < 0.05, "{start} -> {again}");
    assert_eq!(colliders(&mut app), bodies, "Rapier forgot the old bodies");
    // The game runs again.
    let crate_at = height(&app, CRATE);
    run(&mut app, 0.2, 60.0);
    assert!(height(&app, CRATE) < crate_at, "the new crate falls");
}

#[test]
fn a_second_restart_is_ignored_and_studio_pause_holds_the_delay() {
    let mut app = game();
    ask(&mut app, FLOW, "GameFlow", "restart", Some(("delay", 1.0)));
    run(&mut app, 0.05, 60.0);
    ask(&mut app, FLOW, "GameFlow", "restart", Some(("delay", 0.0)));
    run(&mut app, 0.1, 60.0);
    let left = state(&app).restart_in().unwrap();
    assert!(left > 0.8, "the second request changed nothing: {left}");

    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    run(&mut app, 2.0, 60.0);
    assert_eq!(state(&app).restart_in(), Some(left), "paused");
    app.world_mut().resource_mut::<Time<Virtual>>().unpause();
    let before = player(&app);
    run(&mut app, 1.0, 60.0);
    assert_eq!(state(&app).restart_in(), None);
    assert_ne!(player(&app), before, "restarted after the pause");
}

#[test]
fn a_restart_happens_even_if_the_object_that_asked_is_destroyed() {
    let mut app = game();
    ask(&mut app, FLOW, "GameFlow", "restart", Some(("delay", 0.2)));
    run(&mut app, 0.05, 60.0);
    let carrier = entity(&app, FLOW).unwrap();
    app.world_mut().entity_mut(carrier).despawn();
    let before = player(&app);
    run(&mut app, 0.3, 60.0);
    assert_ne!(player(&app), before);
    assert!(entity(&app, FLOW).is_some(), "the carrier is back too");
}

/// End Game and another action asked together, as two links of one event:
/// both happen, whatever frame of the picture rate they arrive on.
#[test]
fn actions_asked_with_end_game_still_happen() {
    for skipped in 0..2 {
        let flow = object(FLOW, "Game", [0.0, 0.0, 0.0], r#","GameFlow":{}"#);
        let text = object(
            GAME,
            "Win",
            [0.0, 0.0, 0.0],
            r#","UIText":{"text":"YOU WIN","visible":false}"#,
        );
        let mut app = world(120.0, "{}", &[flow, text]);
        run(&mut app, skipped as f64 / 120.0, 120.0);
        ask(&mut app, FLOW, "GameFlow", "end", None);
        ask(&mut app, GAME, "UIText", "show", None);
        run(&mut app, 0.2, 120.0);
        assert!(state(&app).is_ended(), "frame {skipped}: ended");
        let shown = app
            .world()
            .get::<UiText>(entity(&app, GAME).unwrap())
            .unwrap();
        assert!(shown.is_visible(), "frame {skipped}: the text was shown");
    }
}
