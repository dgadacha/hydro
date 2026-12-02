//! Weapon and Contact Damage in a real physics world, driven by key and
//! mouse messages like a game.

use bevy::prelude::*;

use super::health::DamageKind;
use super::input::{send_mouse_button, send_mouse_motion};
use super::tests::{CAMERA, PLAYER, id, key, object, player, run, world, zone};
use super::*;
use crate::scene::ObjectIndex;

const DUMMY: u128 = 40;

/// The player of the test world, with a weapon and whatever else is given.
fn armed(weapon: &str, more: &str) -> String {
    format!(r#"{{}},"Weapon":{weapon}{more}"#)
}

/// Something to shoot at: a 1 x 2 x 1 m box standing on the floor at `z`.
fn dummy(n: u128, z: f32, more: &str) -> String {
    object(
        n,
        "Dummy",
        [0.0, 1.0, z],
        &format!(
            r#","Collider":{{"shape":{{"box":{{"size":[1,2,1]}}}}{more}}},"Health":{{"max":1000,"initial":1000}}"#
        ),
    )
}

fn entity(app: &App, n: u128) -> Entity {
    app.world().resource::<ObjectIndex>().get(id(n)).unwrap()
}

fn health(app: &App, n: u128) -> f32 {
    app.world().get::<Health>(entity(app, n)).unwrap().current()
}

fn weapon(app: &App) -> Weapon {
    app.world().get::<Weapon>(player(app)).unwrap().clone()
}

fn mouse(app: &mut App, pressed: bool) {
    send_mouse_button(
        app.world_mut(),
        MouseButton::Left,
        pressed,
        Entity::PLACEHOLDER,
    );
}

fn click(app: &mut App) {
    mouse(app, true);
    app.update();
    app.update();
    mouse(app, false);
    run(app, 0.1, 60.0);
}

/// Every damage applied since the last call. Messages only last two
/// frames, so they are recorded as they come. The first call starts it.
#[derive(Resource, Default)]
struct Seen(Vec<DamageApplied>);

fn record(mut seen: ResMut<Seen>, mut applied: MessageReader<DamageApplied>) {
    seen.0.extend(applied.read().copied());
}

fn applied(app: &mut App) -> Vec<DamageApplied> {
    if !app.world().contains_resource::<Seen>() {
        app.init_resource::<Seen>().add_systems(Last, record);
        return Vec::new();
    }
    std::mem::take(&mut app.world_mut().resource_mut::<Seen>().0)
}

#[test]
fn holding_the_button_fires_at_the_rate_whatever_the_picture_rate() {
    for frame_hz in [30.0, 60.0, 120.0, 144.0] {
        // 4 shots a second, a magazine that never empties.
        let mut app = world(
            frame_hz,
            &armed(r#"{"magazine":0}"#, ""),
            &[dummy(DUMMY, -5.0, "")],
        );
        mouse(&mut app, true);
        run(&mut app, 1.0, frame_hz);
        mouse(&mut app, false);
        run(&mut app, 0.5, frame_hz);
        assert_eq!(weapon(&app).shots(), 4, "{frame_hz} Hz");
        assert_eq!(health(&app, DUMMY), 900.0, "{frame_hz} Hz");
        assert_eq!(weapon(&app).ammo(), None);
    }
}

#[test]
fn a_shot_hurts_with_its_kind_and_its_source() {
    let mut app = world(60.0, &armed("{}", ""), &[dummy(DUMMY, -5.0, "")]);
    applied(&mut app);
    click(&mut app);
    let hits = applied(&mut app);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].target, entity(&app, DUMMY));
    assert_eq!(hits[0].source, Some(player(&app)));
    assert_eq!((hits[0].amount, hits[0].kind), (25.0, DamageKind::Weapon));
    assert_eq!(weapon(&app).ammo(), Some(11));
}

#[test]
fn the_magazine_empties_reloads_by_itself_and_r_reloads_early() {
    // 10 shots a second, 3 in the magazine, half a second to reload: in one
    // second, 3 shots, the reload, then 3 more.
    let fast = r#"{"fireRate":10,"magazine":3,"reloadTime":0.5}"#;
    let mut app = world(60.0, &armed(fast, ""), &[dummy(DUMMY, -5.0, "")]);
    mouse(&mut app, true);
    run(&mut app, 0.3, 60.0);
    assert_eq!(weapon(&app).shots(), 3);
    assert!(weapon(&app).is_reloading() && weapon(&app).ammo() == Some(0));
    run(&mut app, 0.7, 60.0);
    mouse(&mut app, false);
    assert_eq!(weapon(&app).shots(), 6);
    run(&mut app, 1.0, 60.0);
    assert_eq!(
        weapon(&app).ammo(),
        Some(3),
        "reloaded again after the last shot"
    );
    assert_eq!(health(&app, DUMMY), 1000.0 - 6.0 * 25.0);

    // One shot, then R: a reload before the magazine is empty.
    click(&mut app);
    assert_eq!(weapon(&app).ammo(), Some(2));
    key(&mut app, KeyCode::KeyR, true);
    app.update();
    key(&mut app, KeyCode::KeyR, false);
    run(&mut app, 0.1, 60.0);
    assert!(weapon(&app).is_reloading());
    // No shot while reloading.
    click(&mut app);
    assert_eq!(weapon(&app).shots(), 7);
    run(&mut app, 0.5, 60.0);
    assert!(!weapon(&app).is_reloading() && weapon(&app).ammo() == Some(3));
    // R with a full magazine does nothing.
    key(&mut app, KeyCode::KeyR, true);
    app.update();
    key(&mut app, KeyCode::KeyR, false);
    app.update();
    assert!(!weapon(&app).is_reloading());
}

#[test]
fn range_walls_and_layers_decide_what_is_hit() {
    // Too far.
    let mut app = world(
        60.0,
        &armed(r#"{"range":4}"#, ""),
        &[dummy(DUMMY, -5.0, "")],
    );
    click(&mut app);
    assert_eq!(weapon(&app).shots(), 1, "it fired");
    assert_eq!(health(&app, DUMMY), 1000.0, "but nothing was in range");

    // A wall in the way: no Health, the shot stops there.
    let wall = super::tests::solid(20, "Wall", [0.0, 1.0, -3.0], [4.0, 2.0, 0.2]);
    let mut app = world(60.0, &armed("{}", ""), &[dummy(DUMMY, -5.0, ""), wall]);
    click(&mut app);
    assert_eq!(health(&app, DUMMY), 1000.0);

    // A friend in front of an enemy: a weapon that hurts enemies hurts
    // neither, the friend stops the shot. One that hurts anything hurts the friend.
    let friend = dummy(DUMMY, -3.0, r#","layer":"player""#);
    let enemy = dummy(DUMMY + 1, -6.0, r#","layer":"enemy""#);
    let mut app = world(
        60.0,
        &armed(r#"{"affects":"enemy"}"#, ""),
        &[friend.clone(), enemy.clone()],
    );
    click(&mut app);
    assert_eq!(
        (health(&app, DUMMY), health(&app, DUMMY + 1)),
        (1000.0, 1000.0)
    );
    let mut app = world(60.0, &armed("{}", ""), &[friend, enemy]);
    click(&mut app);
    assert_eq!(
        (health(&app, DUMMY), health(&app, DUMMY + 1)),
        (975.0, 1000.0)
    );
}

#[test]
fn a_hit_on_a_part_takes_the_health_of_the_whole() {
    // The Health is on the body, the collider on a child of it.
    let body = object(DUMMY, "Body", [0.0, 1.0, -5.0], r#","Health":{}"#);
    let hitbox = format!(
        r#"{{"id":"{}","name":"Hitbox","parent":"{}","active":true,"components":{{"Transform":{{"position":[0,0,0]}},"Collider":{{"shape":{{"box":{{"size":[1,2,1]}}}}}}}}}}"#,
        id(DUMMY + 1),
        id(DUMMY)
    );
    let mut app = world(60.0, &armed("{}", ""), &[body, hitbox]);
    click(&mut app);
    assert_eq!(health(&app, DUMMY), 75.0);
}

#[test]
fn a_link_fires_a_weapon_that_nobody_holds() {
    // A turret 10 m ahead of the player, turned to face it, fired by its
    // timer after half a second.
    let turret = object(
        DUMMY,
        "Turret",
        [0.0, 1.0, -10.0],
        &format!(
            r#","Weapon":{{}},"Timer":{{"duration":0.5}},"Bindings":{{"links":[{{"component":"Timer","event":"finished","target":"{}","targetComponent":"Weapon","action":"fire"}}]}}"#,
            id(DUMMY)
        ),
    )
    .replace(r#""position":[0,1,-10]}"#, r#""position":[0,1,-10],"rotation":[0,1,0,0]}"#);
    let mut app = world(60.0, r#"{},"Health":{}"#, &[turret]);
    let me = player(&app);
    assert_eq!(app.world().get::<Health>(me).unwrap().current(), 100.0);
    run(&mut app, 0.3, 60.0);
    let health = app.world().get::<Health>(me).unwrap().current();
    assert_eq!(health, 75.0, "one shot when the timer finished");
    // The player's mouse does not fire the turret.
    click(&mut app);
    let turret = entity(&app, DUMMY);
    assert_eq!(app.world().get::<Weapon>(turret).unwrap().shots(), 1);
}

/// A first person camera on the player: the game wants the pointer.
fn first_person() -> String {
    object(
        CAMERA,
        "Camera",
        [0.0, 5.0, 5.0],
        &format!(
            r#","Camera":{{}},"FirstPersonCamera":{{"target":"{}"}}"#,
            id(PLAYER)
        ),
    )
}

#[test]
fn a_click_that_takes_the_pointer_does_not_fire() {
    let mut app = world(
        60.0,
        &armed(r#"{"aim":"camera"}"#, ""),
        &[dummy(DUMMY, -5.0, ""), first_person()],
    );
    assert!(app.world().resource::<PointerCapture>().wanted);
    // Not captured: the click is for taking the pointer.
    click(&mut app);
    assert_eq!(weapon(&app).shots(), 0);
    // Pressed before the pointer was taken, still held after: not a shot either.
    mouse(&mut app, true);
    app.update();
    app.world_mut().resource_mut::<PointerCapture>().granted = true;
    run(&mut app, 0.5, 60.0);
    mouse(&mut app, false);
    run(&mut app, 0.1, 60.0);
    assert_eq!(weapon(&app).shots(), 0);
    // A new press, pointer taken: it fires.
    click(&mut app);
    assert_eq!(weapon(&app).shots(), 1);
    assert_eq!(health(&app, DUMMY), 975.0);
}

#[test]
fn aiming_with_the_camera_follows_where_the_view_looks() {
    let mut app = world(
        60.0,
        &armed(r#"{"aim":"camera"}"#, ""),
        &[dummy(DUMMY, -5.0, ""), first_person()],
    );
    app.world_mut().resource_mut::<PointerCapture>().granted = true;
    click(&mut app);
    assert_eq!(health(&app, DUMMY), 975.0, "straight ahead: hit");
    // Looking up 45 degrees: over the 2 m dummy.
    send_mouse_motion(
        app.world_mut(),
        Vec2::new(0.0, -(45.0_f32.to_radians() / 0.0025)),
    );
    // A click before the next shot is ready is not a shot: wait for it.
    run(&mut app, 0.3, 60.0);
    click(&mut app);
    assert_eq!(weapon(&app).shots(), 2);
    assert_eq!(health(&app, DUMMY), 975.0, "looking up: missed");
}

/// A 20 x 2 x 4 m volume across the way, from z = -2 to z = -6.
fn lava(affects: &str) -> String {
    zone(
        11,
        "Lava",
        [0.0, 1.0, -4.0],
        [20.0, 2.0, 4.0],
        &format!(r#""ContactDamage":{{"affects":"{affects}"}}"#),
    )
}

#[test]
fn contact_damage_hurts_on_entry_then_once_per_interval_whatever_the_picture_rate() {
    for frame_hz in [30.0, 60.0, 120.0, 144.0] {
        let mut app = world(frame_hz, r#"{},"Health":{}"#, &[lava("anything")]);
        applied(&mut app);
        // In, and stop there: about 2.5 s inside, so hits at 0, 1 and 2 s.
        key(&mut app, KeyCode::KeyW, true);
        run(&mut app, 1.0, frame_hz);
        key(&mut app, KeyCode::KeyW, false);
        run(&mut app, 2.0, frame_hz);
        let hits = applied(&mut app);
        assert_eq!(hits.len(), 3, "{frame_hz} Hz");
        assert!(
            hits.iter()
                .all(|hit| hit.kind == DamageKind::Contact && hit.amount == 10.0)
        );
        assert_eq!(hits[0].source, Some(entity(&app, 11)));
        // Out: no more.
        key(&mut app, KeyCode::KeyS, true);
        run(&mut app, 1.5, frame_hz);
        key(&mut app, KeyCode::KeyS, false);
        let left = applied(&mut app).len();
        run(&mut app, 3.0, frame_hz);
        assert!(
            applied(&mut app).is_empty(),
            "{frame_hz} Hz: out of the volume"
        );
        let health = app.world().get::<Health>(player(&app)).unwrap().current();
        assert_eq!(health, 100.0 - 10.0 * (3 + left) as f32, "{frame_hz} Hz");
    }
}

#[test]
fn contact_damage_spares_the_layers_it_does_not_affect() {
    let mut app = world(60.0, r#"{},"Health":{}"#, &[lava("enemy")]);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 1.0, 60.0);
    key(&mut app, KeyCode::KeyW, false);
    run(&mut app, 2.0, 60.0);
    assert_eq!(
        app.world().get::<Health>(player(&app)).unwrap().current(),
        100.0
    );
}

#[test]
fn a_weapon_shows_its_ammo_and_reload_while_the_game_runs() {
    let mut app = world(60.0, &armed(r#"{"magazine":2}"#, ""), &[]);
    click(&mut app);
    let values = live_values(app.world_mut());
    let shown = &values[id(PLAYER).to_string()]["Weapon"];
    assert_eq!(shown["ammo"], 1);
    assert_eq!(shown["reloading"], false);
    let mut endless = world(60.0, &armed(r#"{"magazine":0}"#, ""), &[]);
    let values = live_values(endless.world_mut());
    assert!(
        values[id(PLAYER).to_string()]["Weapon"]
            .get("ammo")
            .is_none()
    );
}

#[test]
fn a_click_pressed_and_released_within_one_picture_still_fires_once() {
    for frame_hz in [30.0, 60.0, 120.0, 144.0] {
        let mut app = world(frame_hz, &armed("{}", ""), &[dummy(DUMMY, -5.0, "")]);
        mouse(&mut app, true);
        mouse(&mut app, false);
        app.update();
        run(&mut app, 0.5, frame_hz);
        assert_eq!(weapon(&app).shots(), 1, "{frame_hz} Hz");
        assert_eq!(health(&app, DUMMY), 975.0, "{frame_hz} Hz");
    }
}

#[derive(Resource, Default)]
struct Hits(usize);

fn count_hits(mut events: MessageReader<BehaviorEvent>, mut hits: ResMut<Hits>) {
    hits.0 += events
        .read()
        .filter(|event| event.component == "ContactDamage" && event.event == "hit")
        .count();
}

#[test]
fn contact_damage_says_each_hit() {
    let mut app = world(60.0, r#"{},"Health":{}"#, &[lava("anything")]);
    app.init_resource::<Hits>()
        .add_systems(PostUpdate, count_hits);
    key(&mut app, KeyCode::KeyW, true);
    run(&mut app, 1.0, 60.0);
    key(&mut app, KeyCode::KeyW, false);
    run(&mut app, 2.0, 60.0);
    let damage = 100.0 - app.world().get::<Health>(player(&app)).unwrap().current();
    assert_eq!(
        app.world().resource::<Hits>().0,
        (damage / 10.0).round() as usize
    );
    assert!(app.world().resource::<Hits>().0 >= 2);
}
