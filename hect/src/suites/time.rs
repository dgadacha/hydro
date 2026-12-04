//! Game time asked by the game itself (ADR 0012): Pause Game, Resume Game,
//! real-time timers and the time scale.

use bevy::prelude::*;
use engine_runtime::SimulationStats;
use engine_runtime::behaviors::{ActionRequest, GameFlowState, GameTimer, Score};

use crate::harness::Lab;
use crate::model::{Ctx, Stop, TestDef};

pub fn tests() -> Vec<TestDef> {
    vec![
        TestDef {
            id: "HECT-TIM-003",
            suite: "core",
            title: "A paused game stops game timers and Waits and keeps real-time ones, at 30, 60 and 144 frames per second",
            timeout_s: 60,
            control: false,
            run: a_paused_game_keeps_real_time,
        },
        TestDef {
            id: "HECT-TIM-004",
            suite: "core",
            title: "The time scale slows game time and never runs more than 4 fixed steps a frame",
            timeout_s: 60,
            control: false,
            run: the_time_scale_slows_game_time,
        },
        TestDef {
            id: "HECT-TIM-005",
            suite: "core",
            title: "A real-time Wait resumes a paused game while a game-time Wait holds, at 30, 60 and 144 frames per second",
            timeout_s: 60,
            control: false,
            run: a_real_time_wait_resumes_the_game,
        },
    ]
}

const TOTAL: u128 = 30;
const FLOW: u128 = 50;
const GAME_CLOCK: u128 = 53;
const REAL_CLOCK: u128 = 54;

fn timer(lab: &Lab, n: u128) -> Result<GameTimer, Stop> {
    Ok(*lab.get::<GameTimer>(n)?)
}

fn paused(lab: &Lab) -> bool {
    lab.app.world().resource::<GameFlowState>().is_paused()
}

/// On Start pauses the game and starts a Wait of 0.5 s that adds 10. Both
/// timers last 1 s and start with the game; the real-time one resumes it.
fn a_paused_game_keeps_real_time(ctx: &mut Ctx) -> Result<(), Stop> {
    for frame_hz in [30.0, 60.0, 144.0] {
        let mut lab = Lab::open(ctx, "time-pause", frame_hz)?;
        lab.run(0.8);
        let game = timer(&lab, GAME_CLOCK)?;
        let total = lab.get::<Score>(TOTAL)?.value();
        ctx.check(
            &format!("{frame_hz} Hz: paused, the game timer and the Wait hold"),
            paused(&lab) && game.time() > 0.9 && total == 0,
            "paused, more than 0.9 s left, score 0",
            format!(
                "paused {}, {:.3} s left, score {total}",
                paused(&lab),
                game.time()
            ),
        );
        let real = timer(&lab, REAL_CLOCK)?;
        ctx.check(
            &format!("{frame_hz} Hz: the real-time timer counts"),
            !real.is_finished() && real.time() < 0.3,
            "less than 0.3 s left",
            format!("{:.3} s left", real.time()),
        );
        lab.run(0.4);
        ctx.check(
            &format!("{frame_hz} Hz: the real-time timer finished and its rule resumed the game"),
            timer(&lab, REAL_CLOCK)?.is_finished() && !paused(&lab),
            "finished, running",
            format!("paused {}", paused(&lab)),
        );
        lab.run(0.6);
        let total = lab.get::<Score>(TOTAL)?.value();
        ctx.check(
            &format!("{frame_hz} Hz: the Wait ended after the pause"),
            total == 10,
            10,
            total,
        );
        lab.run(0.5);
        ctx.check(
            &format!("{frame_hz} Hz: the game timer finished about 1 s after Resume"),
            timer(&lab, GAME_CLOCK)?.is_finished(),
            "finished",
            format!("{:.3} s left", timer(&lab, GAME_CLOCK)?.time()),
        );
    }
    Ok(())
}

/// On Start sets the time scale to 0.5: the game timer of 1 s takes 2 s,
/// the real-time one 1 s. Then a scale of 4 and slow frames: never more
/// than 4 steps in one.
fn the_time_scale_slows_game_time(ctx: &mut Ctx) -> Result<(), Stop> {
    for frame_hz in [30.0, 60.0, 144.0] {
        let mut lab = Lab::open(ctx, "time-scale", frame_hz)?;
        lab.run(1.2);
        let (game, real) = (timer(&lab, GAME_CLOCK)?, timer(&lab, REAL_CLOCK)?);
        ctx.check(
            &format!(
                "{frame_hz} Hz: after 1.2 s, the real-time timer is done, the game one half way"
            ),
            real.is_finished() && !game.is_finished() && (0.3..0.5).contains(&game.time()),
            "real done, game 0.3 to 0.5 s left",
            format!(
                "real done {}, game {:.3} s left",
                real.is_finished(),
                game.time()
            ),
        );
        lab.run(0.9);
        ctx.check(
            &format!("{frame_hz} Hz: the game timer finished after 2 s"),
            timer(&lab, GAME_CLOCK)?.is_finished(),
            "finished",
            format!("{:.3} s left", timer(&lab, GAME_CLOCK)?.time()),
        );
    }
    let mut lab = Lab::open(ctx, "time-scale", 1.0)?;
    let target = lab.entity(FLOW)?;
    lab.app.world_mut().write_message(ActionRequest {
        target,
        component: "GameFlow".into(),
        action: "setTimeScale".into(),
        parameters: [("scale".to_owned(), 4.0)].into_iter().collect(),
    });
    let mut most = 0;
    for _ in 0..5 {
        let before = lab.app.world().resource::<SimulationStats>().fixed_ticks;
        lab.app.update();
        most = most.max(lab.app.world().resource::<SimulationStats>().fixed_ticks - before);
    }
    let scale = lab.app.world().resource::<GameFlowState>().time_scale();
    ctx.check(
        "scale 4 and one frame a second: at most 4 steps a frame",
        scale == 4.0 && most <= u64::from(engine_runtime::MAX_CATCH_UP_TICKS),
        "scale 4, 4 steps or fewer",
        format!("scale {scale}, {most} steps"),
    );
    Ok(())
}

/// On Start pauses the game, waits 0.5 s of real time and resumes it; a
/// second rule waits 0.3 s of game time, then adds 10.
fn a_real_time_wait_resumes_the_game(ctx: &mut Ctx) -> Result<(), Stop> {
    for frame_hz in [30.0, 60.0, 144.0] {
        let mut lab = Lab::open(ctx, "time-wait", frame_hz)?;
        lab.run(0.3);
        let total = lab.get::<Score>(TOTAL)?.value();
        ctx.check(
            &format!("{frame_hz} Hz: after 0.3 s, paused and nothing added"),
            paused(&lab) && total == 0,
            "paused, score 0",
            format!("paused {}, score {total}", paused(&lab)),
        );
        lab.run(0.4);
        let total = lab.get::<Score>(TOTAL)?.value();
        ctx.check(
            &format!("{frame_hz} Hz: after 0.7 s, the real-time Wait resumed the game; the game-time Wait held"),
            !paused(&lab) && total == 0,
            "running, score 0",
            format!("paused {}, score {total}", paused(&lab)),
        );
        lab.run(0.5);
        let total = lab.get::<Score>(TOTAL)?.value();
        ctx.check(
            &format!("{frame_hz} Hz: the game-time Wait ended after the pause"),
            total == 10,
            10,
            total,
        );
    }
    Ok(())
}
