//! The standalone player: a project runs without the editor and draws a picture.
//!
//! This proves that the runtime binary runs a project from its folder. It does
//! not prove that an exported application bundle works: that needs an export
//! entry point outside Studio (HECT-BLD-002).

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, Image, ImageSampler, ImageType};

use crate::model::{Ctx, Stop, TestDef};

pub fn tests() -> Vec<TestDef> {
    vec![
        TestDef {
            id: "HECT-BLD-001",
            suite: "build",
            title: "The standalone player runs a project folder, passes its smoke checks and exits cleanly",
            timeout_s: 180,
            control: false,
            run: player_runs_the_project,
        },
        TestDef {
            id: "HECT-REN-001",
            suite: "rendering",
            title: "The standalone player draws a lit scene: the picture is neither empty nor one color",
            timeout_s: 180,
            control: false,
            run: player_draws_a_lit_scene,
        },
    ]
}

/// The `player` binary built next to this one.
fn player_binary() -> Result<PathBuf, Stop> {
    let me = std::env::current_exe()
        .map_err(|error| Stop::Error(format!("cannot find the hect binary: {error}")))?;
    let dir = me
        .parent()
        .ok_or_else(|| Stop::Error("the hect binary has no folder".into()))?;
    let player = dir.join(if cfg!(windows) {
        "player.exe"
    } else {
        "player"
    });
    if player.is_file() {
        Ok(player)
    } else {
        Err(Stop::Blocked(format!(
            "no player binary at {}; build it with the same profile: cargo build -p player",
            player.display()
        )))
    }
}

struct SmokeRun {
    succeeded: bool,
    stdout: String,
}

fn run_player(project: &Path, screenshot: &Path) -> Result<SmokeRun, Stop> {
    let player = player_binary()?;
    let _ = std::fs::remove_file(screenshot);
    let mut child = Command::new(&player)
        .arg("--project")
        .arg(project)
        .args(["--smoke-frames", "150", "--screenshot"])
        .arg(screenshot)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|error| Stop::Error(format!("cannot start {}: {error}", player.display())))?;
    // Read while it runs, so that a full pipe never blocks the player.
    let reader = child.stdout.take().map(|mut pipe| {
        std::thread::spawn(move || {
            use std::io::Read;
            let mut text = String::new();
            let _ = pipe.read_to_string(&mut text);
            text
        })
    });
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() > Duration::from_secs(120) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Stop::Error("the player did not exit within 120 s".into()));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(error) => return Err(Stop::Error(format!("waiting for the player: {error}"))),
        }
    };
    let stdout = reader
        .and_then(|thread| thread.join().ok())
        .unwrap_or_default();
    print!("{stdout}");
    Ok(SmokeRun {
        succeeded: status.success(),
        stdout,
    })
}

fn player_runs_the_project(ctx: &mut Ctx) -> Result<(), Stop> {
    ctx.needs_window()?;
    let project = ctx.fixture("scene-basics")?;
    let expected = engine_core::io::load_scene(&project.join("scenes/Main.scene.json"))
        .map_err(|errors| Stop::Error(format!("{errors:?}")))?
        .objects
        .len();
    let screenshot = ctx.evidence_dir.join("HECT-BLD-001.png");
    let run = run_player(&project, &screenshot)?;
    ctx.check(
        "the player exits with success",
        run.succeeded,
        true,
        run.succeeded,
    );
    let loaded = format!("SMOKE scene=Main objects={expected}");
    let has_loaded = run.stdout.lines().any(|line| line == loaded);
    ctx.check("the main scene is loaded", has_loaded, &loaded, has_loaded);
    for check in [
        "main scene loaded",
        "every object of the file is in the world",
        "all transforms are finite",
        "fixed simulation ran",
    ] {
        let line = format!("SMOKE PASS {check}");
        let passed = run.stdout.lines().any(|l| l == line);
        ctx.check(&format!("smoke check: {check}"), passed, "PASS", passed);
    }
    let failures = run
        .stdout
        .lines()
        .filter(|l| l.starts_with("SMOKE FAIL"))
        .count();
    ctx.check("no failed smoke check", failures == 0, 0, failures);
    Ok(())
}

fn player_draws_a_lit_scene(ctx: &mut Ctx) -> Result<(), Stop> {
    ctx.needs_window()?;
    let project = ctx.fixture("scene-basics")?;
    let screenshot = ctx.evidence_dir.join("HECT-REN-001.png");
    let run = run_player(&project, &screenshot)?;
    ctx.check(
        "the player exits with success",
        run.succeeded,
        true,
        run.succeeded,
    );
    if run
        .stdout
        .lines()
        .any(|l| l == "SMOKE window occluded=true")
    {
        return Err(Stop::Blocked(
            "macOS hid the player window while it drew: the picture cannot be judged".into(),
        ));
    }
    let occlusion_known = run
        .stdout
        .lines()
        .any(|l| l.starts_with("SMOKE window occluded="));
    ctx.check(
        "the player says whether its window was visible",
        occlusion_known,
        true,
        occlusion_known,
    );
    let bytes = std::fs::read(&screenshot).ok();
    ctx.check(
        "a picture is saved",
        bytes.is_some(),
        screenshot.display(),
        bytes.as_ref().map_or(0, Vec::len),
    );
    let Some(bytes) = bytes else {
        return Ok(());
    };
    ctx.evidence.push(screenshot.display().to_string());
    let image = Image::from_buffer(
        &bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Default,
        RenderAssetUsages::default(),
    )
    .map_err(|error| Stop::Error(format!("cannot read {}: {error}", screenshot.display())))?;
    let (width, height) = (image.width(), image.height());
    let mut colors = std::collections::HashSet::new();
    let mut light = 0.0_f64;
    let mut samples = 0.0_f64;
    for row in 0..32 {
        for column in 0..32 {
            let x = (column * 2 + 1) * width / 64;
            let y = (row * 2 + 1) * height / 64;
            let Ok(color) = image.get_color_at(x, y) else {
                continue;
            };
            let srgba = color.to_srgba();
            colors.insert([
                (srgba.red * 255.0) as u8,
                (srgba.green * 255.0) as u8,
                (srgba.blue * 255.0) as u8,
            ]);
            light += f64::from(srgba.red + srgba.green + srgba.blue) / 3.0;
            samples += 1.0;
        }
    }
    ctx.check(
        "pixels sampled on a 32×32 grid",
        samples >= 1000.0,
        "at least 1000",
        samples,
    );
    ctx.check(
        "distinct colors on the grid",
        colors.len() >= 16,
        "16 or more",
        colors.len(),
    );
    let mean = if samples > 0.0 { light / samples } else { 0.0 };
    ctx.check(
        "mean brightness (0 black, 1 white)",
        (0.05..=0.95).contains(&mean),
        "between 0.05 and 0.95",
        format!("{mean:.3}"),
    );
    Ok(())
}
