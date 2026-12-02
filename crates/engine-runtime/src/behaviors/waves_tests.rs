//! Wave Director in a running world: waves that grow, enemies that die,
//! breaks, victory, and the spawners it may use.

use bevy::prelude::*;
use engine_core::{PrefabFile, Uuid};

use super::health::DamageRequest;
use super::tests::{id, object, run, world};
use super::*;
use crate::scene::ObjectIndex;

const DIRECTOR: u128 = 70;
const SPAWN_A: u128 = 71;
const SPAWN_B: u128 = 72;
const PATH: &str = "prefabs/Dummy.prefab.json";

/// What the director announced, in order.
#[derive(Resource, Default)]
struct Heard(Vec<&'static str>);

fn listen(mut events: MessageReader<BehaviorEvent>, mut heard: ResMut<Heard>) {
    for event in events.read() {
        if event.component == "WaveDirector" {
            heard.0.push(event.event);
        }
    }
}

/// `world` runs the game half a second before the prefab is given: a
/// Start Delay of at least 1 s leaves the first wave after that.
fn game(director: &str, spawner_b_active: bool) -> App {
    let spawner = |n: u128, x: f32| {
        object(
            n,
            "Spawn",
            [x, 1.0, -10.0],
            &format!(r#","Spawner":{{"prefab":"{PATH}","radius":0}}"#),
        )
    };
    let mut b = spawner(SPAWN_B, 5.0);
    if !spawner_b_active {
        b = b.replace(r#""active":true"#, r#""active":false"#);
    }
    let objects = [
        object(
            DIRECTOR,
            "Game",
            [0.0, 0.0, 0.0],
            &format!(r#","WaveDirector":{director}"#),
        ),
        spawner(SPAWN_A, -5.0),
        b,
    ];
    let mut app = world(60.0, "{}", &objects);
    let root = Uuid::from_u128(990);
    let dummy = PrefabFile::from_json(&format!(
        r#"{{"schemaVersion": 1, "objects": [{{"id": "{root}", "name": "Dummy",
            "components": {{"Transform": {{}}, "Health": {{"max": 10}}}}}}]}}"#
    ))
    .unwrap();
    app.world_mut()
        .resource_mut::<PrefabCache>()
        .insert(PATH, dummy);
    app.init_resource::<Heard>().add_systems(PostUpdate, listen);
    app
}

fn entity(app: &App, n: u128) -> Entity {
    app.world().resource::<ObjectIndex>().get(id(n)).unwrap()
}

/// The dummies in the game.
fn dummies(app: &mut App) -> Vec<Entity> {
    let world = app.world_mut();
    let mut query = world.query::<(Entity, &Name, &Health)>();
    query
        .iter(world)
        .filter(|(_, name, health)| name.as_str() == "Dummy" && !health.is_dead())
        .map(|(entity, _, _)| entity)
        .collect()
}

fn kill_all(app: &mut App) -> usize {
    let found = dummies(app);
    for &target in &found {
        app.world_mut().write_message(DamageRequest {
            target,
            amount: 100.0,
            source: None,
            kind: Default::default(),
        });
    }
    found.len()
}

fn director(app: &App) -> WaveDirector {
    app.world()
        .get::<WaveDirector>(entity(app, DIRECTOR))
        .unwrap()
        .clone()
}

fn heard(app: &App, event: &str) -> usize {
    app.world()
        .resource::<Heard>()
        .0
        .iter()
        .filter(|e| **e == event)
        .count()
}

#[test]
fn three_growing_waves_then_the_victory() {
    let mut app = game(
        r#"{"waves":3,"firstWave":2,"perWave":1,"maxAlive":20,"spawnInterval":0.2,"breakTime":1,"startDelay":1}"#,
        true,
    );
    assert_eq!(director(&app).wave(), 0, "not before Start Delay");
    let mut killed = 0;
    for (wave, size) in [(1, 2), (2, 3), (3, 4)] {
        // Start delay or break, then the enemies one per interval.
        run(&mut app, 1.0 + 0.2 * size as f64 + 0.2, 60.0);
        assert_eq!(director(&app).wave(), wave);
        assert_eq!(dummies(&mut app).len(), size, "wave {wave}");
        assert_eq!(director(&app).remaining(), size as u32);
        killed += kill_all(&mut app);
        run(&mut app, 0.1, 60.0);
        assert_eq!(heard(&app, "waveCleared"), wave as usize);
    }
    assert_eq!(killed, 9);
    assert_eq!(heard(&app, "waveStarted"), 3);
    assert_eq!(heard(&app, "enemyKilled"), 9);
    assert_eq!(heard(&app, "victory"), 1);
    assert!(director(&app).is_won());
    // Nothing after the victory.
    run(&mut app, 3.0, 60.0);
    assert!(dummies(&mut app).is_empty());
    assert_eq!(heard(&app, "waveStarted"), 3);
}

#[test]
fn never_more_alive_than_allowed_and_the_spawners_take_turns() {
    let mut app = game(
        r#"{"waves":1,"firstWave":6,"maxAlive":2,"spawnInterval":0.1,"startDelay":1}"#,
        true,
    );
    run(&mut app, 1.5, 60.0);
    assert_eq!(dummies(&mut app).len(), 2, "held at Max Alive");
    assert_eq!(director(&app).remaining(), 6);
    let a = app
        .world()
        .get::<Spawner>(entity(&app, SPAWN_A))
        .unwrap()
        .spawned();
    let b = app
        .world()
        .get::<Spawner>(entity(&app, SPAWN_B))
        .unwrap()
        .spawned();
    assert_eq!((a, b), (1, 1), "one each");
    kill_all(&mut app);
    run(&mut app, 0.5, 60.0);
    assert_eq!(dummies(&mut app).len(), 2, "the next ones come as they die");
    assert_eq!(director(&app).remaining(), 4);
}

#[test]
fn an_inactive_spawner_is_left_out() {
    let mut app = game(
        r#"{"waves":1,"firstWave":4,"spawnInterval":0.1,"startDelay":1}"#,
        false,
    );
    run(&mut app, 1.5, 60.0);
    let b = entity(&app, SPAWN_B);
    assert_eq!(app.world().get::<Spawner>(b).unwrap().spawned(), 0);
    assert_eq!(dummies(&mut app).len(), 4, "all from the active one");
}

#[test]
fn without_auto_start_it_waits_for_start_and_ignores_other_copies() {
    let mut app = game(
        r#"{"waves":1,"firstWave":1,"startDelay":0,"autoStart":false}"#,
        true,
    );
    // A copy asked by a link is not part of a wave.
    let spawner = entity(&app, SPAWN_A);
    app.world_mut().write_message(ActionRequest {
        target: spawner,
        component: "Spawner".into(),
        action: "spawn".into(),
        parameters: Default::default(),
    });
    run(&mut app, 1.0, 60.0);
    assert_eq!(director(&app).wave(), 0, "waits for Start");
    assert_eq!(dummies(&mut app).len(), 1);
    let target = entity(&app, DIRECTOR);
    app.world_mut().write_message(ActionRequest {
        target,
        component: "WaveDirector".into(),
        action: "start".into(),
        parameters: Default::default(),
    });
    run(&mut app, 0.5, 60.0);
    assert_eq!(director(&app).wave(), 1);
    assert_eq!(dummies(&mut app).len(), 2);
    assert_eq!(director(&app).remaining(), 1, "only its own enemy counts");
}
