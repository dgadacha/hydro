//! Level and gameplay behaviors that already exist: use, checkpoints, steps,
//! slopes, following, doors, the HUD and the Modern controller preset.

use bevy::prelude::*;
use engine_runtime::behaviors::{
    ActionRequest, CharacterMotor, FollowTarget, ReachedCheckpoint, Respawned, Score,
};

use crate::harness::Lab;
use crate::model::{Ctx, Stop, TestDef};

const PLAYER: u128 = 1;
const USE_COUNT: u128 = 30;
const FOLLOWER: u128 = 50;
const DOOR: u128 = 62;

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
            "HECT-LOG-030",
            "gameplay",
            "The player uses what is within range, once per press, at 30, 60 and 144 frames per second",
            use_within_range,
        ),
        test(
            "HECT-LOG-040",
            "gameplay",
            "A checkpoint crossed becomes the place the player comes back to",
            checkpoint_respawn,
        ),
        test(
            "HECT-UI-001",
            "ui",
            "A HUD text shows a live value of the game and follows its changes",
            hud_text_follows,
        ),
        test(
            "HECT-UI-003",
            "ui",
            "A crosshair draws its four bars",
            crosshair_bars,
        ),
        test(
            "HECT-CHR-003",
            "character",
            "A 0.2 m step is climbed; a 0.45 m step stops the character",
            steps,
        ),
        test(
            "HECT-CHR-004",
            "character",
            "A 15° slope is climbed on the ground; a 60° slope, above the 45° limit, stops the character",
            slopes,
        ),
        test(
            "HECT-CHR-006",
            "character",
            "The Modern preset walks at 5 m/s, sprints at 7.5 m/s and crouches at 2 m/s, at 30, 60 and 144 frames per second",
            modern_preset_speeds,
        ),
        test(
            "HECT-AI-005",
            "navigation",
            "A follower walks to the player at its own speed, stops at its distance and follows again when the player leaves",
            follow_speed_and_distance,
        ),
        test(
            "HECT-AI-011",
            "navigation",
            "A follower waits behind a closed door and comes through once it opens",
            door_opens_the_way,
        ),
    ]
}

fn motor(lab: &Lab) -> Result<CharacterMotor, Stop> {
    lab.get::<CharacterMotor>(PLAYER).cloned()
}

fn drain<M: Message>(lab: &mut Lab) -> usize {
    lab.app
        .world_mut()
        .resource_mut::<Messages<M>>()
        .drain()
        .count()
}

fn flat_distance(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(a.x - b.x, a.z - b.z).length()
}

fn press(lab: &mut Lab, code: KeyCode) {
    lab.key(code, true);
    lab.app.update();
    lab.key(code, false);
}

fn use_within_range(ctx: &mut Ctx) -> Result<(), Stop> {
    for frame_hz in [30.0, 60.0, 144.0] {
        // The button is 5 m ahead and used from 2 m at most.
        let mut lab = Lab::open(ctx, "interact-room", frame_hz)?;
        lab.run(0.5);
        press(&mut lab, KeyCode::KeyE);
        lab.run(0.2);
        let far = lab.get::<Score>(USE_COUNT)?.value();
        ctx.check(
            &format!("{frame_hz} fps: nothing from 5 m"),
            far == 0,
            0,
            far,
        );
        lab.hold(&[KeyCode::KeyW], 0.8);
        lab.run(0.3);
        let z = lab.position(PLAYER)?.z;
        ctx.check(
            &format!("{frame_hz} fps: walked within range"),
            (-4.6..=-3.1).contains(&z),
            "z between -4.6 and -3.1",
            z,
        );
        press(&mut lab, KeyCode::KeyE);
        lab.run(0.2);
        let one = lab.get::<Score>(USE_COUNT)?.value();
        ctx.check(
            &format!("{frame_hz} fps: one press, one use"),
            one == 1,
            1,
            one,
        );
        // Holding the key is one press, not one per frame.
        lab.hold(&[KeyCode::KeyE], 0.5);
        lab.run(0.2);
        let two = lab.get::<Score>(USE_COUNT)?.value();
        ctx.check(
            &format!("{frame_hz} fps: a held key is one use"),
            two == 2,
            2,
            two,
        );
    }
    Ok(())
}

fn checkpoint_respawn(ctx: &mut Ctx) -> Result<(), Stop> {
    // A flag 3 m ahead, a pit 8 m ahead: walking on, the player falls in the
    // pit and comes back at the flag, not at the start.
    let mut lab = Lab::open(ctx, "checkpoint-run", 60.0)?;
    lab.run(0.5);
    drain::<ReachedCheckpoint>(&mut lab);
    drain::<Respawned>(&mut lab);
    lab.key(KeyCode::KeyW, true);
    let (mut reached, mut respawned) = (0, 0);
    for _ in 0..(5.0 * 60.0) as u32 {
        lab.app.update();
        reached += drain::<ReachedCheckpoint>(&mut lab);
        respawned += drain::<Respawned>(&mut lab);
        if respawned > 0 {
            break;
        }
    }
    ctx.check(
        "the pit sends the player back",
        respawned == 1,
        1,
        respawned,
    );
    ctx.check("the checkpoint is taken once", reached == 1, 1, reached);
    let place = lab.position(PLAYER)?;
    let off = place.distance(Vec3::new(0.0, 0.95, -3.0));
    ctx.check(
        "back at the checkpoint, not at the start",
        off < 0.05,
        "within 0.05 m of (0, 0.95, -3)",
        format!("{place:?}"),
    );
    Ok(())
}

/// The texts drawn by the "Use Display" UI Text (they start with "USES").
/// The use prompt that appears near the button is another text.
fn hud_texts(lab: &mut Lab) -> Vec<String> {
    let world = lab.app.world_mut();
    let mut texts = world.query::<&Text>();
    texts
        .iter(world)
        .map(|text| text.0.clone())
        .filter(|text| text.starts_with("USES"))
        .collect()
}

fn hud_text_follows(ctx: &mut Ctx) -> Result<(), Stop> {
    let mut lab = Lab::open(ctx, "interact-room", 60.0)?;
    lab.run(0.2);
    let before = hud_texts(&mut lab);
    ctx.check(
        "the text shows the count",
        before == ["USES 0"],
        "[\"USES 0\"]",
        format!("{before:?}"),
    );
    lab.hold(&[KeyCode::KeyW], 0.8);
    lab.run(0.3);
    press(&mut lab, KeyCode::KeyE);
    lab.run(0.2);
    let after = hud_texts(&mut lab);
    ctx.check(
        "the text follows the count after a use",
        after == ["USES 1"],
        "[\"USES 1\"]",
        format!("{after:?}"),
    );
    Ok(())
}

fn crosshair_bars(ctx: &mut Ctx) -> Result<(), Stop> {
    let mut lab = Lab::open(ctx, "crosshair-only", 60.0)?;
    lab.run(0.2);
    let world = lab.app.world_mut();
    let mut bars = world.query_filtered::<(), (With<Node>, With<BackgroundColor>, With<ChildOf>)>();
    let count = bars.iter(world).count();
    ctx.check("bars drawn", count == 4, 4, count);
    Ok(())
}

fn steps(ctx: &mut Ctx) -> Result<(), Stop> {
    for (fixture, height, climbs) in [("step-low", 0.2_f32, true), ("step-high", 0.45, false)] {
        let mut lab = Lab::open(ctx, fixture, 60.0)?;
        lab.run(0.5);
        lab.key(KeyCode::KeyW, true);
        lab.run(1.5);
        let place = lab.position(PLAYER)?;
        if climbs {
            ctx.check(
                &format!("{height} m step: climbed"),
                place.z < -3.0 && (place.y - (0.92 + height)).abs() < 0.05,
                format!("z below -3, y {:.2} ± 0.05", 0.92 + height),
                format!("{place:?}"),
            );
        } else {
            ctx.check(
                &format!("{height} m step: stopped at its foot"),
                place.z > -2.1 && place.y < 1.0,
                "z above -2.1, y below 1",
                format!("{place:?}"),
            );
        }
    }
    Ok(())
}

fn slopes(ctx: &mut Ctx) -> Result<(), Stop> {
    let mut lab = Lab::open(ctx, "slope-gentle", 60.0)?;
    lab.run(0.5);
    lab.key(KeyCode::KeyW, true);
    lab.run(2.0);
    let up = lab.position(PLAYER)?;
    ctx.check(
        "15°: climbed",
        up.z < -7.0 && up.y > 2.2,
        "z below -7, y above 2.2",
        format!("{up:?}"),
    );
    let grounded = motor(&lab)?.is_grounded();
    ctx.check(
        "15°: on the ground while climbing",
        grounded,
        true,
        grounded,
    );

    let mut lab = Lab::open(ctx, "slope-steep", 60.0)?;
    lab.run(0.5);
    lab.key(KeyCode::KeyW, true);
    lab.run(2.0);
    let held = lab.position(PLAYER)?;
    ctx.check(
        "60°: held at the foot",
        held.y < 1.4 && held.z > -3.2,
        "y below 1.4, z above -3.2",
        format!("{held:?}"),
    );
    Ok(())
}

fn modern_preset_speeds(ctx: &mut Ctx) -> Result<(), Stop> {
    for frame_hz in [30.0, 60.0, 144.0] {
        for (keys, label, expected) in [
            (&[KeyCode::KeyW][..], "walk", 5.0),
            (&[KeyCode::KeyW, KeyCode::ShiftLeft][..], "sprint", 7.5),
            (&[KeyCode::KeyW, KeyCode::KeyC][..], "crouch", 2.0),
        ] {
            let mut lab = Lab::open(ctx, "modern-player", frame_hz)?;
            lab.run(0.5);
            for &code in keys {
                lab.key(code, true);
            }
            lab.run(2.0);
            let speed = motor(&lab)?.ground_speed();
            ctx.near(
                &format!("{frame_hz} fps: {label} speed (m/s)"),
                f64::from(speed),
                expected,
                0.05,
            );
            if label == "crouch" {
                let crouched = motor(&lab)?.is_crouched();
                ctx.check(
                    &format!("{frame_hz} fps: crouched"),
                    crouched,
                    true,
                    crouched,
                );
            }
        }
    }
    Ok(())
}

fn follow_speed_and_distance(ctx: &mut Ctx) -> Result<(), Stop> {
    let mut lab = Lab::open(ctx, "follow-open", 60.0)?;
    lab.run(1.5);
    let chasing = lab.get::<FollowTarget>(FOLLOWER)?.is_chasing();
    ctx.check("chasing the player", chasing, true, chasing);
    let speed = lab.get::<CharacterMotor>(FOLLOWER)?.ground_speed();
    // Follow Target's own speed (3 m/s), not the motor's (5 m/s).
    ctx.near("follow speed (m/s)", f64::from(speed), 3.0, 0.05);
    lab.run(4.0);
    let stopped = !lab.get::<FollowTarget>(FOLLOWER)?.is_chasing()
        && lab.get::<CharacterMotor>(FOLLOWER)?.ground_speed() < 0.01;
    ctx.check("stopped next to the player", stopped, true, stopped);
    let gap = flat_distance(lab.position(FOLLOWER)?, lab.position(PLAYER)?);
    ctx.check(
        "distance kept",
        (0.6..=1.0).contains(&gap),
        "0.6 to 1.0 m",
        gap,
    );
    lab.key(KeyCode::KeyS, true);
    lab.run(0.5);
    let again = lab.get::<FollowTarget>(FOLLOWER)?.is_chasing();
    ctx.check(
        "follows again when the player steps back",
        again,
        true,
        again,
    );
    Ok(())
}

fn door_opens_the_way(ctx: &mut Ctx) -> Result<(), Stop> {
    // A wall across the floor; the door at x = 4..6 is the only way.
    let mut lab = Lab::open(ctx, "door-wall", 60.0)?;
    lab.run(6.0);
    let behind = lab.position(FOLLOWER)?.z;
    ctx.check(
        "closed door: still behind the wall",
        behind < -4.0,
        "z below -4",
        behind,
    );
    let door = lab.entity(DOOR)?;
    // What a link "Transform › deactivate" sends.
    lab.app.world_mut().write_message(ActionRequest {
        target: door,
        component: "Transform".into(),
        action: "deactivate".into(),
        parameters: Default::default(),
    });
    lab.run(12.0);
    let distance = flat_distance(lab.position(FOLLOWER)?, lab.position(PLAYER)?);
    ctx.check(
        "open door: reaches the player",
        distance < 1.5,
        "under 1.5 m",
        distance,
    );
    Ok(())
}
