//! Rules acting on a tag in a running world (ADR 0011). A Timer finishes
//! 1 s after the game starts, 0.5 s after the test world has settled.

use bevy::prelude::*;
use serde_json::{Value, json};

use super::tests::{id, object, run, world};
use super::*;
use crate::scene::ObjectIndex;

const CLOCK: u128 = 31;
const RULES: u128 = 32;

fn entity(app: &App, n: u128) -> Entity {
    app.world().resource::<ObjectIndex>().get(id(n)).unwrap()
}

fn score(app: &App, n: u128) -> i64 {
    app.world().get::<Score>(entity(app, n)).unwrap().value()
}

fn clock() -> String {
    object(
        CLOCK,
        "Clock",
        [0.0, 5.0, 0.0],
        r#","Timer":{"duration":1}"#,
    )
}

/// When the clock finishes, these actions run.
fn rules(actions: Value) -> String {
    let sheet = json!({"schemaVersion": 1, "rules": [{
        "id": "0b000000-0000-4000-8000-000000000001", "name": "Group",
        "when": {"op": "component.event", "source": id(CLOCK).to_string(), "component": "Timer", "event": "finished"},
        "do": actions,
    }]});
    object(
        RULES,
        "Rules",
        [0.0, 5.0, 0.0],
        &format!(r#","Logic":{sheet}"#),
    )
}

fn on_tag(tag: &str, component: &str, action: &str, parameters: Value) -> Value {
    json!({"op": "component.action", "target": {"tag": tag}, "component": component,
           "action": action, "parameters": parameters})
}

/// An object with a Score and these tags, active or not.
fn member(n: u128, name: &str, tags: &[&str], active: bool) -> String {
    let tags = if tags.is_empty() {
        String::new()
    } else {
        format!(r#","Tags":{}"#, json!({ "names": tags }))
    };
    object(n, name, [0.0, 5.0, 0.0], &format!(r#","Score":{{}}{tags}"#)).replacen(
        r#""active":true"#,
        &format!(r#""active":{active}"#),
        1,
    )
}

fn visible(app: &App, n: u128) -> bool {
    app.world().get::<Visibility>(entity(app, n)) != Some(&Visibility::Hidden)
}

#[test]
fn an_action_on_a_tag_reaches_every_object_of_the_tag_and_only_them() {
    let add = on_tag("lamp", "Score", "add", json!({"amount": {"value": 1}}));
    let wake = on_tag("lamp", "Transform", "activate", json!({}));
    let mut app = world(
        60.0,
        "{}",
        &[
            clock(),
            rules(json!([add, wake])),
            member(40, "Hidden lamp", &["lamp"], false),
            member(41, "Lamp", &["lamp", "kitchen"], true),
            member(42, "Fan", &["fan"], false),
            member(43, "Plain", &[], false),
            member(44, "Off", &["lamp"], false).replace(r#""names""#, r#""enabled":false,"names""#),
        ],
    );
    assert!(!visible(&app, 40));
    run(&mut app, 1.0, 60.0);
    assert_eq!(score(&app, 40), 1, "an inactive object of the tag too");
    assert_eq!(score(&app, 41), 1);
    assert_eq!(
        (score(&app, 42), score(&app, 43), score(&app, 44)),
        (0, 0, 0),
        "only them; switched-off tags do not count"
    );
    assert!(visible(&app, 40), "the hidden lamp woke");
    assert!(!visible(&app, 42) && !visible(&app, 43), "the others sleep");
    assert_eq!(app.world().resource::<LogicStats>().errors, 0);
}

#[test]
fn a_tag_is_resolved_when_the_action_runs() {
    // Add 1, wait 0.5 s, add 10: an object destroyed during the wait gets
    // nothing more, and an object of the tag without a Score ignores it.
    let actions = json!([
        on_tag("enemy", "Score", "add", json!({"amount": {"value": 1}})),
        {"op": "wait", "seconds": {"value": 0.5}},
        on_tag("enemy", "Score", "add", json!({"amount": {"value": 10}})),
    ]);
    let ghost = object(
        44,
        "Ghost",
        [0.0, 5.0, 0.0],
        r#","Tags":{"names":["enemy"]}"#,
    );
    let mut app = world(
        60.0,
        "{}",
        &[
            clock(),
            rules(actions),
            member(40, "First", &["enemy"], true),
            member(41, "Second", &["enemy"], true),
            ghost,
        ],
    );
    run(&mut app, 0.6, 60.0);
    assert_eq!((score(&app, 40), score(&app, 41)), (1, 1));
    let second = entity(&app, 41);
    app.world_mut().despawn(second);
    run(&mut app, 0.6, 60.0);
    assert_eq!(score(&app, 40), 11);
    assert_eq!(app.world().resource::<LogicStats>().errors, 0);
}

#[test]
fn objects_of_a_tag_come_in_spawn_order() {
    let mut app = world(
        60.0,
        "{}",
        &[
            member(40, "A", &["x"], true),
            member(41, "B", &["y"], true),
            member(42, "C", &["x", "y"], true),
        ],
    );
    let groups = {
        let world = app.world_mut();
        let mut query = world.query::<(Entity, &Tagged)>();
        tags::by_tag(query.iter(world))
    };
    let (a, b, c) = (entity(&app, 40), entity(&app, 41), entity(&app, 42));
    assert_eq!(groups["x"], [a, c]);
    assert_eq!(groups["y"], [b, c]);
}
