//! Follow Target in a real physics world: characters walking toward
//! another, through their motors.

use bevy::prelude::*;

use super::health::{DamageKind, DamageRequest, ReviveRequest};
use super::tests::{id, key, motor, object, player, position, run, solid, world};
use super::*;
use crate::scene::ObjectIndex;

const ZOMBIE: u128 = 50;

/// A character that follows: capsule, motor, Follow Target.
fn zombie(n: u128, at: [f32; 3], motor: &str, follow: &str) -> String {
    object(
        n,
        "Zombie",
        at,
        &format!(
            r#","Collider":{{"shape":{{"capsule":{{"radius":0.35,"height":1.8}}}}}},"CharacterMotor":{motor},"FollowTarget":{follow}"#
        ),
    )
}

fn entity(app: &App, n: u128) -> Entity {
    app.world().resource::<ObjectIndex>().get(id(n)).unwrap()
}

fn place(app: &App, n: u128) -> Vec3 {
    app.world()
        .get::<Transform>(entity(app, n))
        .unwrap()
        .translation
}

fn follower(app: &App, n: u128) -> (FollowTarget, f32) {
    let e = entity(app, n);
    let world = app.world();
    (
        world.get::<FollowTarget>(e).unwrap().clone(),
        world.get::<CharacterMotor>(e).unwrap().ground_speed(),
    )
}

fn flat_distance(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(a.x - b.x, a.z - b.z).length()
}

#[test]
fn it_walks_to_the_player_at_its_speed_and_stops_at_its_distance() {
    let mut app = world(
        60.0,
        "{}",
        &[zombie(ZOMBIE, [0.0, 0.95, -10.0], "{}", "{}")],
    );
    run(&mut app, 1.5, 60.0);
    let (chase, speed) = follower(&app, ZOMBIE);
    assert!(chase.is_chasing());
    assert!(
        (speed - 3.0).abs() < 0.05,
        "3 m/s, not the 5 of the motor: {speed}"
    );
    run(&mut app, 4.0, 60.0);
    let (chase, speed) = follower(&app, ZOMBIE);
    let gap = flat_distance(place(&app, ZOMBIE), position(&mut app));
    assert!(!chase.is_chasing() && speed < 0.01, "stopped: {speed} m/s");
    assert!((0.6..=1.0).contains(&gap), "next to the player: {gap} m");
    // The player steps back: it follows again.
    key(&mut app, KeyCode::KeyS, true);
    run(&mut app, 0.5, 60.0);
    assert!(follower(&app, ZOMBIE).0.is_chasing());
}

#[test]
fn it_only_notices_a_target_within_its_radius() {
    let mut app = world(
        60.0,
        "{}",
        &[zombie(
            ZOMBIE,
            [0.0, 0.95, -10.0],
            "{}",
            r#"{"detectionRadius":5}"#,
        )],
    );
    let start = place(&app, ZOMBIE);
    run(&mut app, 1.0, 60.0);
    assert!(!follower(&app, ZOMBIE).0.is_chasing());
    assert!(
        place(&app, ZOMBIE).distance(start) < 0.01,
        "10 m away, it stays"
    );
    // The player walks toward it (forward is -Z): within 5 m, it comes.
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 1.4, 60.0);
    key(&mut app, KeyCode::KeyW, false);
    run(&mut app, 0.3, 60.0);
    assert!(follower(&app, ZOMBIE).0.is_chasing());
    assert!(
        place(&app, ZOMBIE).z > start.z + 0.3,
        "{}",
        place(&app, ZOMBIE).z
    );
}

#[test]
fn a_named_target_is_followed_instead_of_the_player() {
    // A post 8 m to the east; the player is 6 m to the north.
    let post = solid(60, "Post", [8.0, 1.0, -10.0], [0.5, 2.0, 0.5]);
    let follow = format!(r#"{{"target":"{}","stopDistance":1.5}}"#, id(60));
    let mut app = world(
        60.0,
        "{}",
        &[post, zombie(ZOMBIE, [0.0, 0.95, -10.0], "{}", &follow)],
    );
    run(&mut app, 5.0, 60.0);
    let at = place(&app, ZOMBIE);
    assert!(at.x > 5.5 && (at.z + 10.0).abs() < 0.2, "at the post: {at}");
    assert!(!follower(&app, ZOMBIE).0.is_chasing());
}

#[test]
fn without_a_target_it_follows_the_nearest_player() {
    // A second player 4 m east of the zombie, the first 10 m south.
    let other = object(
        61,
        "Second Player",
        [4.0, 0.95, -10.0],
        r#","Collider":{"shape":{"capsule":{"radius":0.35,"height":1.8}}},"CharacterMotor":{},"PlayerInput":{}"#,
    );
    let mut app = world(
        60.0,
        "{}",
        &[other, zombie(ZOMBIE, [0.0, 0.95, -10.0], "{}", "{}")],
    );
    run(&mut app, 0.5, 60.0);
    let at = place(&app, ZOMBIE);
    assert!(
        at.x > 0.5 && (at.z + 10.0).abs() < 0.1,
        "toward the second player: {at}"
    );
}

#[test]
fn a_dead_target_is_not_followed_and_a_new_life_is() {
    let mut app = world(
        60.0,
        r#"{},"Health":{}"#,
        &[zombie(ZOMBIE, [0.0, 0.95, -10.0], "{}", "{}")],
    );
    run(&mut app, 0.5, 60.0);
    assert!(follower(&app, ZOMBIE).0.is_chasing());
    let me = player(&app);
    app.world_mut().write_message(DamageRequest {
        target: me,
        source: None,
        amount: 1000.0,
        kind: DamageKind::Generic,
    });
    run(&mut app, 0.5, 60.0);
    let (chase, speed) = follower(&app, ZOMBIE);
    assert!(!chase.is_chasing() && speed < 0.01, "the player is dead");
    app.world_mut().write_message(ReviveRequest { target: me });
    run(&mut app, 0.5, 60.0);
    assert!(follower(&app, ZOMBIE).0.is_chasing(), "alive again");
}

#[test]
fn a_named_target_that_is_gone_stops_it_without_falling_back_on_the_player() {
    let post = solid(60, "Post", [8.0, 1.0, -10.0], [0.5, 2.0, 0.5]);
    let follow = format!(r#"{{"target":"{}"}}"#, id(60));
    let mut app = world(
        60.0,
        "{}",
        &[post, zombie(ZOMBIE, [0.0, 0.95, -10.0], "{}", &follow)],
    );
    run(&mut app, 0.5, 60.0);
    assert!(follower(&app, ZOMBIE).0.is_chasing());
    let gone = entity(&app, 60);
    app.world_mut().entity_mut(gone).despawn();
    run(&mut app, 0.5, 60.0);
    let (chase, speed) = follower(&app, ZOMBIE);
    assert!(!chase.is_chasing() && speed < 0.01);
}

#[test]
fn it_is_never_faster_than_its_motor() {
    let mut app = world(
        60.0,
        "{}",
        &[zombie(
            ZOMBIE,
            [0.0, 0.95, -20.0],
            r#"{"speed":4}"#,
            r#"{"speed":10}"#,
        )],
    );
    run(&mut app, 1.5, 60.0);
    let speed = follower(&app, ZOMBIE).1;
    assert!((speed - 4.0).abs() < 0.05, "{speed}");
}

#[test]
fn the_picture_rate_changes_nothing() {
    let mut ends = Vec::new();
    for frame_hz in [30.0, 60.0, 144.0] {
        let mut app = world(
            frame_hz,
            "{}",
            &[zombie(ZOMBIE, [0.0, 0.95, -10.0], "{}", "{}")],
        );
        run(&mut app, 1.0, frame_hz);
        ends.push(place(&app, ZOMBIE).z);
    }
    for z in &ends {
        // Drawn between two steps: within one step of movement.
        assert!((z - ends[1]).abs() < 3.0 / 60.0 + 0.01, "{ends:?}");
    }
}

#[test]
fn the_inspector_shows_whether_it_chases() {
    let mut app = world(
        60.0,
        "{}",
        &[zombie(ZOMBIE, [0.0, 0.95, -10.0], "{}", "{}")],
    );
    run(&mut app, 0.2, 60.0);
    let values = live_values(app.world_mut());
    assert_eq!(
        values[id(ZOMBIE).to_string()]["FollowTarget"]["chasing"],
        true
    );
    let _ = motor(&app);
}

/// A zombie bites through a child volume that moves with it: the player
/// it reaches loses health once per interval. Both characters are
/// kinematic bodies, a pair the physics engine leaves out by default.
#[test]
fn a_bite_carried_by_a_walking_zombie_hurts_the_player_it_reaches() {
    const BITE: u128 = 51;
    // The player of these tests is not on the Player layer: Anything.
    let bite = object(
        BITE,
        "Bite",
        [0.0, 0.0, 0.0],
        r#","Collider":{"shape":{"box":{"size":[1.2,1.8,1.2]}}},"ContactDamage":{"damage":20}"#,
    )
    .replace(r#""parent":null"#, &format!(r#""parent":"{}""#, id(ZOMBIE)));
    let mut app = world(
        60.0,
        r#"{},"Health":{}"#,
        &[zombie(ZOMBIE, [0.0, 0.95, -6.0], "{}", "{}"), bite],
    );
    // About 2 s to walk the 5 m, then bites at once and every second.
    run(&mut app, 4.0, 60.0);
    let health = app.world().get::<Health>(player(&app)).unwrap().current();
    assert!(
        (40.0..=80.0).contains(&health),
        "the bite never reached the player, or too often: {health}"
    );
}

/// A zombie that dies stops where it is and its bite stops hurting, even
/// while its Death Action waits before taking it away.
#[test]
fn a_dead_zombie_stops_walking_and_biting() {
    const BITE: u128 = 51;
    let bite = object(
        BITE,
        "Bite",
        [0.0, 0.0, 0.0],
        r#","Collider":{"shape":{"box":{"size":[1.2,1.8,1.2]}}},"ContactDamage":{"damage":20}"#,
    )
    .replace(r#""parent":null"#, &format!(r#""parent":"{}""#, id(ZOMBIE)));
    let zombie = zombie(ZOMBIE, [0.0, 0.95, -4.0], "{}", "{}").replace(
        r#""FollowTarget":{}"#,
        r#""FollowTarget":{},"Health":{},"DeathAction":{"mode":"destroy","delay":5}"#,
    );
    let mut app = world(60.0, r#"{},"Health":{}"#, &[zombie, bite]);
    // It reaches the player and bites.
    run(&mut app, 2.0, 60.0);
    let bitten = app.world().get::<Health>(player(&app)).unwrap().current();
    assert!(bitten < 100.0, "the zombie should have bitten first");
    let target = entity(&app, ZOMBIE);
    app.world_mut().write_message(DamageRequest {
        target,
        amount: 500.0,
        source: None,
        kind: DamageKind::Weapon,
    });
    run(&mut app, 0.1, 60.0);
    let fallen = place(&app, ZOMBIE);
    // The player walks away and back: a dead zombie neither follows nor bites.
    run(&mut app, 3.0, 60.0);
    let now = place(&app, ZOMBIE);
    assert!(
        flat_distance(fallen, now) < 0.05,
        "a dead zombie walked {} m",
        flat_distance(fallen, now)
    );
    assert!(!follower(&app, ZOMBIE).0.is_chasing());
    assert_eq!(
        app.world().get::<Health>(player(&app)).unwrap().current(),
        bitten,
        "a dead zombie bit"
    );
}

/// Killed on its way, a zombie does not slide on toward the player.
#[test]
fn a_zombie_killed_while_walking_stops_there() {
    let zombie = zombie(ZOMBIE, [0.0, 0.95, -10.0], "{}", "{}").replace(
        r#""FollowTarget":{}"#,
        r#""FollowTarget":{},"Health":{},"DeathAction":{"mode":"destroy","delay":5}"#,
    );
    let mut app = world(60.0, "{}", &[zombie]);
    run(&mut app, 0.5, 60.0);
    let target = entity(&app, ZOMBIE);
    app.world_mut().write_message(DamageRequest {
        target,
        amount: 500.0,
        source: None,
        kind: DamageKind::Weapon,
    });
    // The motor slows down over a few steps, then nothing more.
    run(&mut app, 0.5, 60.0);
    let stopped = place(&app, ZOMBIE);
    run(&mut app, 2.0, 60.0);
    let slid = flat_distance(stopped, place(&app, ZOMBIE));
    assert!(slid < 0.02, "a dead zombie slid {slid} m");
}

/// A wall across the way, from x = -10 to x = 4 at z = -4: the zombie
/// behind it must go round its end to reach the player at the origin.
fn wall() -> String {
    solid(60, "Wall", [-3.0, 1.5, -4.0], [14.0, 3.0, 0.5])
}

#[test]
fn a_zombie_goes_round_a_wall_to_reach_the_player() {
    let mut app = world(
        60.0,
        "{}",
        &[wall(), zombie(ZOMBIE, [0.0, 0.95, -10.0], "{}", "{}")],
    );
    run(&mut app, 12.0, 60.0);
    let player = position(&mut app);
    let distance = flat_distance(place(&app, ZOMBIE), player);
    assert!(
        distance < 1.5,
        "the zombie stayed {distance} m away, behind the wall"
    );

    // Straight toward the player, it stays stuck against the wall.
    let mut app = world(
        60.0,
        "{}",
        &[
            wall(),
            zombie(ZOMBIE, [0.0, 0.95, -10.0], "{}", r#"{"navigate":false}"#),
        ],
    );
    run(&mut app, 12.0, 60.0);
    assert!(
        place(&app, ZOMBIE).z < -4.0,
        "without navigation it cannot pass"
    );
}

#[test]
fn a_zombie_waits_behind_a_closed_door_and_comes_through_once_it_opens() {
    // A wall from one edge of the floor to the other, with a door at
    // x = 4..6 that slides up when asked.
    let left = solid(60, "Left", [-48.0, 1.5, -4.0], [104.0, 3.0, 0.5]);
    let right = solid(61, "Right", [53.0, 1.5, -4.0], [94.0, 3.0, 0.5]);
    let door = solid(62, "Door", [5.0, 1.5, -4.0], [2.0, 3.0, 0.5]).replace(
        r#""Collider":"#,
        r#""Mover":{"offset":[0,4,0],"duration":0.5},"Collider":"#,
    );
    let mut app = world(
        60.0,
        "{}",
        &[
            left,
            right,
            door,
            zombie(ZOMBIE, [0.0, 0.95, -10.0], "{}", "{}"),
        ],
    );
    run(&mut app, 6.0, 60.0);
    assert!(place(&app, ZOMBIE).z < -4.0, "closed: no way through");

    let target = entity(&app, 62);
    app.world_mut().write_message(ActionRequest {
        target,
        component: "Mover".into(),
        action: "open".into(),
        parameters: Default::default(),
    });
    run(&mut app, 12.0, 60.0);
    let player = position(&mut app);
    let distance = flat_distance(place(&app, ZOMBIE), player);
    assert!(
        distance < 1.5,
        "the door is open, yet the zombie is {distance} m away"
    );
}
