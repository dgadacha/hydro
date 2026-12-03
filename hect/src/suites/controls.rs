//! Runner self-checks. Each one breaks on purpose in one way; the runner's
//! own tests (`hect/tests/runner.rs`) check the status and exit code it gives.
//! They are never part of a profile and run only when asked by ID.

use crate::model::{Ctx, Stop, TestDef};

pub fn tests() -> Vec<TestDef> {
    let control = |id, title, timeout_s, run| TestDef {
        id,
        suite: "runner",
        title,
        timeout_s,
        control: true,
        run,
    };
    vec![
        control("HECT-CTL-001", "Passes: one true assertion", 30, passes),
        control("HECT-CTL-002", "A wrong assertion", 30, wrong_assertion),
        control("HECT-CTL-003", "Panics", 30, panics),
        control("HECT-CTL-004", "Aborts the process", 30, aborts),
        control("HECT-CTL-005", "Never ends", 2, hangs),
        control(
            "HECT-CTL-006",
            "Needs a fixture that is missing",
            30,
            missing_fixture,
        ),
        control("HECT-CTL-007", "Records no assertion", 30, no_assertion),
        control("HECT-CTL-008", "Is blocked", 30, blocked),
        control(
            "HECT-CTL-009",
            "One true assertion after a failed one",
            30,
            fail_then_pass,
        ),
    ]
}

fn passes(ctx: &mut Ctx) -> Result<(), Stop> {
    ctx.check("a true assertion", true, true, true);
    Ok(())
}

fn wrong_assertion(ctx: &mut Ctx) -> Result<(), Stop> {
    let observed = 1;
    ctx.check("one equals two", observed == 2, 2, observed);
    Ok(())
}

fn panics(ctx: &mut Ctx) -> Result<(), Stop> {
    ctx.check("reached before the panic", true, true, true);
    panic!("HECT control: deliberate panic");
}

fn aborts(ctx: &mut Ctx) -> Result<(), Stop> {
    ctx.check("reached before the abort", true, true, true);
    std::process::abort();
}

fn hangs(ctx: &mut Ctx) -> Result<(), Stop> {
    ctx.check("reached before the hang", true, true, true);
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

fn missing_fixture(ctx: &mut Ctx) -> Result<(), Stop> {
    ctx.fixture("no-such-fixture")?;
    ctx.check("unreachable", true, true, true);
    Ok(())
}

fn no_assertion(_ctx: &mut Ctx) -> Result<(), Stop> {
    Ok(())
}

fn blocked(_ctx: &mut Ctx) -> Result<(), Stop> {
    Err(Stop::Blocked("HECT control: deliberately blocked".into()))
}

fn fail_then_pass(ctx: &mut Ctx) -> Result<(), Stop> {
    ctx.check("first", false, true, false);
    ctx.check("second", true, true, true);
    Ok(())
}
