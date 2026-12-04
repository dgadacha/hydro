//! Spawner in a running world: copies of a prefab created around it, each
//! with its own objects and links, gone on Restart.

use bevy::prelude::*;
use engine_core::{PrefabFile, Uuid};

use super::tests::{PLAYER, id, object, run, world};
use super::*;
use crate::scene::{ObjectId, ObjectIndex};

const SPAWNER: u128 = 60;
const FLOW: u128 = 61;
const PATH: &str = "prefabs/Zombie.prefab.json";

/// A zombie that follows the player, with a bite under it that names it.
fn zombie_prefab() -> PrefabFile {
    let (root, bite) = (Uuid::from_u128(900), Uuid::from_u128(901));
    PrefabFile::from_json(&format!(
        r#"{{"schemaVersion": 1, "objects": [
        {{"id": "{root}", "name": "Zombie", "components": {{
            "Transform": {{}},
            "Collider": {{"shape": {{"capsule": {{"radius": 0.35, "height": 1.8}}}}, "layer": "enemy"}},
            "CharacterMotor": {{}}, "FollowTarget": {{}}, "Score": {{}}}}}},
        {{"id": "{bite}", "name": "Bite", "parent": "{root}", "components": {{
            "Transform": {{}},
            "Bindings": {{"links": [{{"component": "Score", "event": "changed", "target": "{root}",
                "targetComponent": "Score", "action": "reset"}}]}}}}}}]}}"#
    ))
    .unwrap()
}

fn game(radius: f32) -> App {
    let spawner = object(
        SPAWNER,
        "Spawner",
        [0.0, 0.95, -8.0],
        &format!(r#","Spawner":{{"prefab":"{PATH}","radius":{radius}}}"#),
    );
    let flow = object(FLOW, "Game", [0.0, 0.0, 0.0], r#","GameFlow":{}"#);
    let mut app = world(60.0, "{}", &[spawner, flow]);
    app.world_mut()
        .resource_mut::<PrefabCache>()
        .insert(PATH, zombie_prefab());
    app
}

fn entity(app: &App, n: u128) -> Entity {
    app.world().resource::<ObjectIndex>().get(id(n)).unwrap()
}

fn ask(app: &mut App, n: u128, component: &str, action: &str, parameter: Option<(&str, f32)>) {
    let target = entity(app, n);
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

/// The zombies of the world: their entity and position.
fn zombies(app: &mut App) -> Vec<(Entity, Vec3)> {
    let world = app.world_mut();
    let mut query = world.query::<(Entity, &Name, &Transform, &FollowTarget)>();
    query
        .iter(world)
        .filter(|(_, name, _, _)| name.as_str() == "Zombie")
        .map(|(entity, _, transform, _)| (entity, transform.translation))
        .collect()
}

#[test]
fn spawn_creates_copies_around_the_spawner_that_chase_the_player() {
    let mut app = game(2.0);
    assert!(zombies(&mut app).is_empty(), "nothing before it is asked");
    ask(&mut app, SPAWNER, "Spawner", "spawn", Some(("count", 3.0)));
    run(&mut app, 0.1, 60.0);
    let found = zombies(&mut app);
    assert_eq!(found.len(), 3);
    for (_, at) in &found {
        let flat = Vec2::new(at.x, at.z + 8.0).length();
        assert!(flat <= 2.0 + 0.1, "within the radius: {flat}");
    }
    assert!(
        found[0].1.distance(found[1].1) > 0.01,
        "not on top of each other"
    );
    let live = live_values(app.world_mut());
    assert_eq!(live[id(SPAWNER).to_string()]["Spawner"]["spawned"], 3);
    // Without a count, one; and they walk toward the player.
    ask(&mut app, SPAWNER, "Spawner", "spawn", None);
    run(&mut app, 2.0, 60.0);
    let found = zombies(&mut app);
    assert_eq!(found.len(), 4);
    let player = app
        .world()
        .resource::<ObjectIndex>()
        .get(id(PLAYER))
        .unwrap();
    let target = app.world().get::<Transform>(player).unwrap().translation;
    assert!(
        found.iter().all(|(_, at)| at.distance(target) < 7.0),
        "they come closer: {found:?}"
    );
}

#[test]
fn each_copy_has_its_own_objects_and_links() {
    let mut app = game(1.0);
    ask(&mut app, SPAWNER, "Spawner", "spawn", Some(("count", 2.0)));
    run(&mut app, 0.1, 60.0);
    let found = zombies(&mut app);
    assert_eq!(found.len(), 2);
    let ids: Vec<Uuid> = found
        .iter()
        .map(|(entity, _)| app.world().get::<ObjectId>(*entity).unwrap().0)
        .collect();
    assert_ne!(ids[0], ids[1]);
    for (zombie, _) in &found {
        // Its bite is under it, and its link points at it, not at the other.
        let children = app.world().get::<Children>(*zombie).unwrap();
        let bite = children[0];
        let links = app.world().get::<Bindings>(bite).unwrap();
        let targets: Vec<Option<Entity>> = links.0.iter().map(|link| link.target).collect();
        assert_eq!(targets, vec![Some(*zombie)]);
    }
}

#[test]
fn restart_takes_the_copies_away_and_counts_again() {
    let mut app = game(1.0);
    ask(&mut app, SPAWNER, "Spawner", "spawn", Some(("count", 2.0)));
    run(&mut app, 0.1, 60.0);
    assert_eq!(zombies(&mut app).len(), 2);
    ask(&mut app, FLOW, "GameFlow", "restart", None);
    run(&mut app, 0.2, 60.0);
    assert!(zombies(&mut app).is_empty());
    let live = live_values(app.world_mut());
    assert_eq!(live[id(SPAWNER).to_string()]["Spawner"]["spawned"], 0);
}

#[test]
fn a_missing_prefab_creates_nothing() {
    let spawner = object(
        SPAWNER,
        "Spawner",
        [0.0, 0.95, -8.0],
        r#","Spawner":{"prefab":"prefabs/Gone.prefab.json"}"#,
    );
    let mut app = world(60.0, "{}", &[spawner]);
    ask(&mut app, SPAWNER, "Spawner", "spawn", Some(("count", 2.0)));
    run(&mut app, 0.1, 60.0);
    assert!(zombies(&mut app).is_empty());
}

#[test]
fn a_prefab_named_by_identity_is_found_after_a_rename() {
    // The prefab was saved as Old, named by identity, then renamed: the
    // scene still carries the old path as its hint (ADR 0007).
    let root = std::env::temp_dir().join(format!("hydro-spawner-identity-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let old = "prefabs/Old.prefab.json";
    let file = root.join("assets").join(old);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, zombie_prefab().to_json()).unwrap();
    let mut registry = engine_core::assets::AssetRegistry::scan(&root);
    let asset = registry.ensure_id(old).unwrap();
    registry.rename(old, PATH).unwrap();

    let spawner = object(
        SPAWNER,
        "Spawner",
        [0.0, 0.95, -8.0],
        &format!(r#","Spawner":{{"prefab":{{"asset":"{asset}","path":"{old}"}}}}"#),
    );
    let mut app = world(60.0, "{}", &[spawner]);
    app.world_mut()
        .insert_resource(crate::ProjectAssets(registry));
    app.world_mut()
        .resource_mut::<PrefabCache>()
        .insert(PATH, zombie_prefab());
    ask(&mut app, SPAWNER, "Spawner", "spawn", Some(("count", 2.0)));
    run(&mut app, 0.1, 60.0);
    assert_eq!(
        zombies(&mut app).len(),
        2,
        "the identity reaches the renamed file"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn each_copy_has_its_own_rule_variables() {
    // Each time its score changes, a copy counts it in its own variable.
    let root = Uuid::from_u128(900);
    let count = "0a000000-0000-4000-8000-000000000001";
    let prefab = PrefabFile::from_json(&format!(
        r#"{{"schemaVersion": 2, "objects": [
        {{"id": "{root}", "name": "Crate", "components": {{
            "Transform": {{}}, "Score": {{}},
            "Logic": {{"schemaVersion": 1,
                "variables": [{{"id": "{count}", "name": "Count", "type": "int", "default": 0}}],
                "rules": [{{"id": "0b000000-0000-4000-8000-000000000001",
                    "when": {{"op": "component.event", "source": "self", "component": "Score", "event": "changed"}},
                    "do": [{{"op": "variable.add", "variable": "{count}", "value": {{"value": 1}}}}]}}]}}}}}}]}}"#
    ))
    .unwrap();
    let mut app = game(1.0);
    app.world_mut()
        .resource_mut::<PrefabCache>()
        .insert(PATH, prefab);
    ask(&mut app, SPAWNER, "Spawner", "spawn", Some(("count", 2.0)));
    run(&mut app, 0.1, 60.0);
    let copies: Vec<Entity> = {
        let world = app.world_mut();
        let mut query = world.query::<(Entity, &Name, &LogicSheet)>();
        query
            .iter(world)
            .filter(|(_, name, _)| name.as_str() == "Crate")
            .map(|(entity, _, _)| entity)
            .collect()
    };
    assert_eq!(copies.len(), 2);
    app.world_mut().write_message(ActionRequest {
        target: copies[0],
        component: "Score".into(),
        action: "add".into(),
        parameters: [("amount".to_owned(), 1.0)].into_iter().collect(),
    });
    run(&mut app, 0.1, 60.0);
    let counted = |entity: Entity| {
        app.world()
            .get::<LogicSheet>(entity)
            .unwrap()
            .value(Uuid::parse_str(count).unwrap())
            .cloned()
    };
    assert_eq!(counted(copies[0]), Some(serde_json::json!(1)));
    assert_eq!(
        counted(copies[1]),
        Some(serde_json::json!(0)),
        "the other copy shares nothing"
    );
}

#[test]
fn each_copy_runs_its_on_start_once() {
    let root = Uuid::from_u128(900);
    let count = "0a000000-0000-4000-8000-000000000001";
    let prefab = PrefabFile::from_json(&format!(
        r#"{{"schemaVersion": 2, "objects": [
        {{"id": "{root}", "name": "Crate", "components": {{
            "Transform": {{}},
            "Logic": {{"schemaVersion": 1,
                "variables": [{{"id": "{count}", "name": "Count", "type": "int", "default": 0}}],
                "rules": [{{"id": "0b000000-0000-4000-8000-000000000001",
                    "when": {{"op": "object.started"}},
                    "do": [{{"op": "variable.add", "variable": "{count}", "value": {{"value": 1}}}}]}}]}}}}}}]}}"#
    ))
    .unwrap();
    let mut app = game(1.0);
    app.world_mut()
        .resource_mut::<PrefabCache>()
        .insert(PATH, prefab);
    ask(&mut app, SPAWNER, "Spawner", "spawn", Some(("count", 2.0)));
    run(&mut app, 0.5, 60.0);
    let counts: Vec<_> = {
        let world = app.world_mut();
        let mut query = world.query::<&LogicSheet>();
        query
            .iter(world)
            .map(|sheet| sheet.value(Uuid::parse_str(count).unwrap()).cloned())
            .collect()
    };
    assert_eq!(
        counts,
        [Some(serde_json::json!(1)), Some(serde_json::json!(1))]
    );
}

#[test]
fn each_copy_has_its_own_once_rule() {
    // On Start sends Ping twice; the Ping rule runs once per copy.
    let root = Uuid::from_u128(900);
    let count = "0a000000-0000-4000-8000-000000000001";
    let ping = "0c000000-0000-4000-8000-000000000001";
    let prefab = PrefabFile::from_json(&format!(
        r#"{{"schemaVersion": 2, "objects": [
        {{"id": "{root}", "name": "Crate", "components": {{
            "Transform": {{}},
            "Logic": {{"schemaVersion": 1,
                "variables": [{{"id": "{count}", "name": "Count", "type": "int", "default": 0}}],
                "events": [{{"id": "{ping}", "name": "Ping"}}],
                "rules": [
                  {{"id": "0b000000-0000-4000-8000-000000000001",
                    "when": {{"op": "object.started"}},
                    "do": [{{"op": "event.send", "target": "self", "event": "{ping}"}},
                           {{"op": "event.send", "target": "self", "event": "{ping}"}}]}},
                  {{"id": "0b000000-0000-4000-8000-000000000002", "once": true,
                    "when": {{"op": "event.received", "event": "{ping}"}},
                    "do": [{{"op": "variable.add", "variable": "{count}", "value": {{"value": 1}}}}]}}]}}}}}}]}}"#
    ))
    .unwrap();
    let mut app = game(1.0);
    app.world_mut()
        .resource_mut::<PrefabCache>()
        .insert(PATH, prefab);
    ask(&mut app, SPAWNER, "Spawner", "spawn", Some(("count", 2.0)));
    run(&mut app, 0.5, 60.0);
    let counts: Vec<_> = {
        let world = app.world_mut();
        let mut query = world.query::<&LogicSheet>();
        query
            .iter(world)
            .map(|sheet| sheet.value(Uuid::parse_str(count).unwrap()).cloned())
            .collect()
    };
    assert_eq!(
        counts,
        [Some(serde_json::json!(1)), Some(serde_json::json!(1))]
    );
}

#[test]
fn a_copy_listens_to_its_own_trigger() {
    // A pad whose root counts what enters its child sensor.
    let (root, pad) = (Uuid::from_u128(900), Uuid::from_u128(901));
    let count = "0a000000-0000-4000-8000-000000000001";
    let prefab = PrefabFile::from_json(&format!(
        r#"{{"schemaVersion": 2, "objects": [
        {{"id": "{root}", "name": "Pad", "components": {{
            "Transform": {{}},
            "Logic": {{"schemaVersion": 1,
                "variables": [{{"id": "{count}", "name": "Count", "type": "int", "default": 0}}],
                "rules": [{{"id": "0b000000-0000-4000-8000-000000000001",
                    "when": {{"op": "trigger.entered", "source": "{pad}"}},
                    "do": [{{"op": "variable.add", "variable": "{count}", "value": {{"value": 1}}}}]}}]}}}}}},
        {{"id": "{pad}", "name": "Sensor", "parent": "{root}", "components": {{
            "Transform": {{}},
            "Collider": {{"shape": {{"box": {{"size": [2, 2, 2]}}}}, "sensor": true}}}}}}]}}"#
    ))
    .unwrap();
    let mut app = game(0.0);
    app.world_mut()
        .resource_mut::<PrefabCache>()
        .insert(PATH, prefab);
    ask(&mut app, SPAWNER, "Spawner", "spawn", Some(("count", 2.0)));
    run(&mut app, 0.2, 60.0);
    let pads: Vec<Entity> = {
        let world = app.world_mut();
        let mut query = world.query::<(Entity, &Name, &LogicSheet)>();
        query
            .iter(world)
            .filter(|(_, name, _)| name.as_str() == "Pad")
            .map(|(entity, _, _)| entity)
            .collect()
    };
    assert_eq!(pads.len(), 2);
    // Move the second copy far away, then walk the player through the first.
    app.world_mut()
        .get_mut::<Transform>(pads[1])
        .unwrap()
        .translation = Vec3::new(50.0, 0.95, 50.0);
    let first = app.world().get::<Transform>(pads[0]).unwrap().translation;
    let player = entity(&app, PLAYER);
    app.world_mut()
        .get_mut::<Transform>(player)
        .unwrap()
        .translation = Vec3::new(first.x, 0.95, first.z + 3.0);
    run(&mut app, 0.2, 60.0);
    super::tests::key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 1.5, 60.0);
    let counted = |entity: Entity| {
        app.world()
            .get::<LogicSheet>(entity)
            .unwrap()
            .value(Uuid::parse_str(count).unwrap())
            .cloned()
    };
    assert_eq!(counted(pads[0]), Some(serde_json::json!(1)));
    assert_eq!(counted(pads[1]), Some(serde_json::json!(0)));
}

#[test]
fn an_action_on_a_tag_reaches_the_copies_spawned_since() {
    let root = Uuid::from_u128(900);
    let prefab = PrefabFile::from_json(&format!(
        r#"{{"schemaVersion": 2, "objects": [
        {{"id": "{root}", "name": "Crate", "components": {{
            "Transform": {{}}, "Score": {{}}, "Tags": {{"names": ["crate"]}}}}}}]}}"#
    ))
    .unwrap();
    let clock = object(62, "Clock", [0.0, 5.0, 0.0], r#","Timer":{"duration":1}"#);
    let sheet = serde_json::json!({"schemaVersion": 1, "rules": [{
        "id": "0b000000-0000-4000-8000-000000000001",
        "when": {"op": "component.event", "source": id(62).to_string(), "component": "Timer", "event": "finished"},
        "do": [{"op": "component.action", "target": {"tag": "crate"}, "component": "Score",
                "action": "add", "parameters": {"amount": {"value": 1}}}],
    }]});
    let rules = object(
        63,
        "Rules",
        [0.0, 5.0, 0.0],
        &format!(r#","Logic":{sheet}"#),
    );
    let spawner = object(
        SPAWNER,
        "Spawner",
        [0.0, 0.95, -8.0],
        &format!(r#","Spawner":{{"prefab":"{PATH}","radius":1}}"#),
    );
    let mut app = world(60.0, "{}", &[spawner, clock, rules]);
    app.world_mut()
        .resource_mut::<PrefabCache>()
        .insert(PATH, prefab);
    ask(&mut app, SPAWNER, "Spawner", "spawn", Some(("count", 2.0)));
    run(&mut app, 1.0, 60.0);
    let scores: Vec<i64> = {
        let world = app.world_mut();
        let mut query = world.query::<(&Name, &Score)>();
        query
            .iter(world)
            .filter(|(name, _)| name.as_str() == "Crate")
            .map(|(_, score)| score.value())
            .collect()
    };
    assert_eq!(scores, [1, 1]);
}
