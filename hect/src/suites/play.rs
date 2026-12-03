//! Input, camera, gameplay, character and navigation, in the fixture worlds.

use bevy::prelude::*;
use engine_runtime::behaviors::{
    CharacterMotor, FirstPersonCamera, GameTimer, PointerCapture, Score,
};

use crate::harness::Lab;
use crate::model::{Ctx, Stop, TestDef};

const PLAYER: u128 = 1;
const CAMERA: u128 = 2;
const GATE_COUNT: u128 = 30;
const CLOCK: u128 = 31;
const CLOCK_COUNT: u128 = 32;
const FOLLOWER: u128 = 50;

pub fn tests() -> Vec<TestDef> {
    let test = |id, suite, title, run| TestDef {
        id,
        suite,
        title,
        timeout_s: 120,
        control: false,
        run,
    };
    vec![
        test(
            "HECT-INP-001",
            "input",
            "Held keys move the player; opposite keys cancel; arrows act like letters",
            keys_move_the_player,
        ),
        test(
            "HECT-INP-002",
            "input",
            "Losing the keyboard releases every held key",
            focus_loss_releases_keys,
        ),
        test(
            "HECT-CAM-001",
            "camera",
            "A first person camera sits at eye height, ignores the mouse until the pointer is captured, then turns the view and the walk",
            first_person_camera,
        ),
        test(
            "HECT-LOG-020",
            "gameplay",
            "A trigger crossed three times sends its event three times",
            trigger_counts_crossings,
        ),
        test(
            "HECT-LOG-011",
            "gameplay",
            "A 1 s timer finishes once, on time, at 30, 60 and 144 frames per second",
            timer_on_time,
        ),
        test(
            "HECT-CHR-001",
            "character",
            "A Character Motor with its default settings walks at 5 m/s and sprints at 8 m/s at 30, 60 and 144 frames per second",
            walk_and_sprint_speeds,
        ),
        test(
            "HECT-CHR-002",
            "character",
            "A jump reaches v²/2g and lasts 2v/g, and the character lands",
            jump_height_and_time,
        ),
        test(
            "HECT-PHY-060",
            "physics",
            "A wall stops a walking character, which keeps pushing at no speed",
            wall_stops_the_character,
        ),
        test(
            "HECT-PHY-070",
            "physics",
            "A dynamic body falls under gravity and comes to rest on the floor",
            body_falls_and_rests,
        ),
        test(
            "HECT-AI-010",
            "navigation",
            "A follower walks round a wall to reach the player",
            follower_goes_round_a_wall,
        ),
    ]
}

fn motor(lab: &Lab) -> Result<CharacterMotor, Stop> {
    lab.get::<CharacterMotor>(PLAYER).cloned()
}

fn keys_move_the_player(ctx: &mut Ctx) -> Result<(), Stop> {
    let mut lab = Lab::open(ctx, "character-room", 60.0)?;
    lab.run(0.5);
    let start = lab.position(PLAYER)?;
    lab.hold(&[KeyCode::KeyW], 1.0);
    lab.run(0.5);
    let after_w = lab.position(PLAYER)?;
    let w = start.z - after_w.z;
    ctx.check(
        "W moves the player forward (-Z)",
        w > 3.5,
        "more than 3.5 m",
        w,
    );

    lab.hold(&[KeyCode::KeyW, KeyCode::KeyS], 1.0);
    lab.run(0.5);
    let after_both = lab.position(PLAYER)?;
    let moved = after_both.distance(after_w);
    ctx.check(
        "W and S together cancel",
        moved < 0.05,
        "under 0.05 m",
        moved,
    );

    lab.hold(&[KeyCode::ArrowUp], 1.0);
    lab.run(0.5);
    let arrow = after_both.z - lab.position(PLAYER)?.z;
    ctx.near(
        "Up arrow moves as far as W",
        f64::from(arrow),
        f64::from(w),
        0.05,
    );
    Ok(())
}

fn focus_loss_releases_keys(ctx: &mut Ctx) -> Result<(), Stop> {
    let mut lab = Lab::open(ctx, "character-room", 60.0)?;
    lab.run(0.5);
    lab.key(KeyCode::KeyW, true);
    lab.run(0.5);
    let walking = motor(&lab)?.ground_speed();
    ctx.check(
        "walking while W is held",
        walking > 4.0,
        "over 4 m/s",
        walking,
    );
    lab.lose_focus();
    lab.run(1.0);
    let after = motor(&lab)?.ground_speed();
    ctx.check(
        "speed 1 s after the keyboard is lost",
        after < 0.01,
        "under 0.01 m/s",
        after,
    );
    Ok(())
}

fn first_person_camera(ctx: &mut Ctx) -> Result<(), Stop> {
    let mut lab = Lab::open(ctx, "character-room", 60.0)?;
    lab.run(0.5);
    let wanted = lab.app.world().resource::<PointerCapture>().wanted;
    ctx.check("the camera asks for the pointer", wanted, true, wanted);

    let eyes = lab.position(CAMERA)?;
    let feet = lab.position(PLAYER)?.y - 0.9;
    ctx.near(
        "eyes above the feet (m)",
        f64::from(eyes.y - feet),
        1.65,
        0.01,
    );

    lab.mouse_motion(Vec2::new(400.0, 0.0));
    lab.app.update();
    let yaw = lab.get::<FirstPersonCamera>(CAMERA)?.yaw();
    ctx.check(
        "no turn before the pointer is captured",
        yaw == 0.0,
        0.0,
        yaw,
    );

    lab.app.world_mut().resource_mut::<PointerCapture>().granted = true;
    // A quarter turn to the right at the default sensitivity (0.0025 rad per point).
    lab.mouse_motion(Vec2::new(std::f32::consts::FRAC_PI_2 / 0.0025, 0.0));
    lab.app.update();
    let forward = lab.get::<Transform>(CAMERA)?.forward();
    ctx.check(
        "the view looks along +X after a quarter turn right",
        forward.x > 0.99,
        "forward.x over 0.99",
        format!("{forward:?}"),
    );
    let before = lab.position(PLAYER)?;
    lab.hold(&[KeyCode::KeyW], 1.0);
    let walked = lab.position(PLAYER)? - before;
    ctx.check(
        "W now walks along +X",
        walked.x > 3.5 && walked.z.abs() < 0.1,
        "x over 3.5 m, z within 0.1 m",
        format!("{walked:?}"),
    );
    Ok(())
}

fn trigger_counts_crossings(ctx: &mut Ctx) -> Result<(), Stop> {
    let mut lab = Lab::open(ctx, "character-room", 60.0)?;
    lab.run(0.5);
    for code in [KeyCode::KeyW, KeyCode::KeyS, KeyCode::KeyW] {
        lab.hold(&[code], 2.0);
        lab.run(0.2);
    }
    let count = lab.get::<Score>(GATE_COUNT)?.value();
    ctx.check("events sent by the gate", count == 3, 3, count);
    let z = lab.position(PLAYER)?.z;
    ctx.check(
        "the player went through the gate",
        z < -6.0,
        "z below -6",
        z,
    );
    Ok(())
}

fn timer_on_time(ctx: &mut Ctx) -> Result<(), Stop> {
    for frame_hz in [30.0, 60.0, 144.0] {
        let mut lab = Lab::open(ctx, "character-room", frame_hz)?;
        lab.run(0.85);
        let early = lab.get::<Score>(CLOCK_COUNT)?.value();
        ctx.check(
            &format!("{frame_hz} fps: nothing at 0.85 s"),
            early == 0,
            0,
            early,
        );
        lab.run(0.25);
        let done = lab.get::<Score>(CLOCK_COUNT)?.value();
        ctx.check(
            &format!("{frame_hz} fps: finished at 1.1 s"),
            done == 10,
            10,
            done,
        );
        lab.run(2.0);
        let once = lab.get::<Score>(CLOCK_COUNT)?.value();
        ctx.check(&format!("{frame_hz} fps: only once"), once == 10, 10, once);
        let timer = lab.get::<GameTimer>(CLOCK)?;
        let stopped = timer.is_finished() && !timer.is_running();
        ctx.check(
            &format!("{frame_hz} fps: the timer is finished and stopped"),
            stopped,
            true,
            stopped,
        );
    }
    Ok(())
}

fn walk_and_sprint_speeds(ctx: &mut Ctx) -> Result<(), Stop> {
    for frame_hz in [30.0, 60.0, 144.0] {
        for (keys, label, expected) in [
            (&[KeyCode::KeyW][..], "walk", 5.0),
            (&[KeyCode::KeyW, KeyCode::ShiftLeft][..], "sprint", 8.0),
        ] {
            let mut lab = Lab::open(ctx, "character-room", frame_hz)?;
            lab.run(0.5);
            for &code in keys {
                lab.key(code, true);
            }
            lab.run(1.5);
            let speed = motor(&lab)?.ground_speed();
            ctx.near(
                &format!("{frame_hz} fps: {label} speed (m/s)"),
                f64::from(speed),
                expected,
                0.05,
            );
        }
    }
    Ok(())
}

fn jump_height_and_time(ctx: &mut Ctx) -> Result<(), Stop> {
    let (v, g) = (5.0_f64, 9.81_f64);
    let mut lab = Lab::open(ctx, "character-room", 60.0)?;
    lab.run(0.5);
    let start = lab.position(PLAYER)?.y;
    lab.key(KeyCode::Space, true);
    lab.app.update();
    lab.key(KeyCode::Space, false);
    for _ in 0..4 {
        if !motor(&lab)?.is_grounded() {
            break;
        }
        lab.app.update();
    }
    let mut highest = lab.position(PLAYER)?.y;
    let mut airborne = 0.0;
    for _ in 0..180 {
        if motor(&lab)?.is_grounded() {
            break;
        }
        airborne += 1.0 / 60.0;
        lab.app.update();
        highest = highest.max(lab.position(PLAYER)?.y);
    }
    ctx.near(
        "jump height (m)",
        f64::from(highest - start),
        v * v / (2.0 * g),
        0.01,
    );
    // The ground is seen one step after it is touched.
    ctx.near(
        "time in the air (s)",
        airborne,
        2.0 * v / g,
        2.0 / 60.0 + 1e-4,
    );
    let grounded = motor(&lab)?.is_grounded();
    ctx.check("landed", grounded, true, grounded);
    Ok(())
}

fn wall_stops_the_character(ctx: &mut Ctx) -> Result<(), Stop> {
    // The wall's face is at x = 5.75; the capsule's radius is 0.35.
    let mut lab = Lab::open(ctx, "character-room", 60.0)?;
    lab.run(0.5);
    lab.key(KeyCode::KeyD, true);
    lab.run(3.0);
    let x = lab.position(PLAYER)?.x;
    ctx.check(
        "stopped against the wall",
        (5.2..=5.45).contains(&x),
        "x between 5.2 and 5.45",
        x,
    );
    let speed = motor(&lab)?.ground_speed();
    ctx.check(
        "speed while pushing the wall",
        speed < 0.1,
        "under 0.1 m/s",
        speed,
    );
    Ok(())
}

fn body_falls_and_rests(ctx: &mut Ctx) -> Result<(), Stop> {
    const CRATE: u128 = 4;
    let mut lab = Lab::open(ctx, "scene-basics", 60.0)?;
    let ticks_before = lab
        .app
        .world()
        .resource::<engine_runtime::SimulationStats>()
        .fixed_ticks;
    lab.run(0.5);
    let ticks = (lab
        .app
        .world()
        .resource::<engine_runtime::SimulationStats>()
        .fixed_ticks
        - ticks_before) as f64;
    // Semi-implicit Euler: after n steps of dt, the fall is g·dt²·n(n+1)/2.
    let dt = 1.0 / engine_runtime::FIXED_HZ;
    let expected = 0.5 * 9.81 * dt * dt * ticks * (ticks + 1.0);
    let fallen = 4.0 - f64::from(lab.position(CRATE)?.y);
    ctx.near("fall after 0.5 s (m)", fallen, expected, 0.15 * expected);
    lab.run(3.0);
    let resting = lab.position(CRATE)?.y;
    ctx.near(
        "rests on the floor (center height, m)",
        f64::from(resting),
        0.5,
        0.02,
    );
    lab.run(1.0);
    let drift = (lab.position(CRATE)?.y - resting).abs();
    ctx.check("still 1 s later", drift < 0.005, "under 5 mm", drift);
    Ok(())
}

fn follower_goes_round_a_wall(ctx: &mut Ctx) -> Result<(), Stop> {
    let mut lab = Lab::open(ctx, "chase-wall", 60.0)?;
    lab.run(12.0);
    let (a, b) = (lab.position(FOLLOWER)?, lab.position(PLAYER)?);
    let distance = Vec2::new(a.x - b.x, a.z - b.z).length();
    ctx.check(
        "distance to the player after 12 s",
        distance < 1.5,
        "under 1.5 m",
        distance,
    );
    Ok(())
}
