//! Automated run: play some frames, save a picture, check the scene, exit.

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::WindowOccluded;
use bevy_rapier3d::prelude::RigidBody;

use crate::behaviors::Score;
use crate::launch::SmokeOptions;
use crate::scene::{ObjectId, ObjectIndex, SceneState};
use crate::simulation::SimulationStats;

/// Adds the smoke run. The process exits with a failing code if a check fails.
pub struct SmokePlugin {
    pub options: SmokeOptions,
}

impl Plugin for SmokePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(self.options.clone())
            .add_systems(Last, run_smoke);
    }
}

#[allow(clippy::too_many_arguments)]
fn run_smoke(
    mut commands: Commands,
    smoke: Res<SmokeOptions>,
    state: Option<Res<SceneState>>,
    index: Res<ObjectIndex>,
    stats: Res<SimulationStats>,
    objects: Query<(&Name, &Transform, Has<RigidBody>), With<ObjectId>>,
    scores: Query<(&Name, &Score), With<ObjectId>>,
    mut occlusions: MessageReader<WindowOccluded>,
    mut occluded: Local<(bool, bool)>,
    mut frame: Local<u32>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    // (hidden now, hidden at some point before the picture was taken)
    for message in occlusions.read() {
        occluded.0 = message.occluded;
    }
    if *frame <= smoke.frames - 20 {
        occluded.1 |= occluded.0;
    }
    if *frame == smoke.frames - 20
        && let Some(path) = &smoke.screenshot
    {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path.clone()));
    }
    if *frame < smoke.frames {
        return;
    }

    let (loaded, expected) = match state.as_deref() {
        Some(SceneState::Loaded { name, objects }) => {
            println!("SMOKE scene={name} objects={objects}");
            (true, *objects)
        }
        Some(SceneState::Failed(message)) => {
            println!("SMOKE scene failed: {message}");
            (false, 0)
        }
        None => (false, 0),
    };
    let mut finite = true;
    for (name, transform, has_body) in &objects {
        finite &= transform.is_finite();
        if has_body {
            let p = transform.translation;
            println!(
                "SMOKE body {name} position=({:.3}, {:.3}, {:.3})",
                p.x, p.y, p.z
            );
        }
    }
    // The behaviors run with the settings saved in the scene.
    for (name, score) in &scores {
        println!("SMOKE score {name} value={}", score.value());
    }
    // Not a check: a hidden window says nothing about the engine, but its
    // picture is black and must not be judged.
    println!("SMOKE window occluded={}", occluded.1);
    println!(
        "SMOKE frames={} fixed_ticks={} overruns={}",
        *frame, stats.fixed_ticks, stats.overruns
    );

    let checks = [
        ("main scene loaded", loaded),
        (
            "every object of the file is in the world",
            loaded && expected > 0 && index.len() == expected && objects.iter().len() == expected,
        ),
        ("all transforms are finite", finite),
        ("fixed simulation ran", stats.fixed_ticks > 0),
    ];
    let mut failed = false;
    for (name, passed) in checks {
        println!("SMOKE {} {name}", if passed { "PASS" } else { "FAIL" });
        failed |= !passed;
    }
    exit.write(if failed {
        AppExit::error()
    } else {
        AppExit::Success
    });
}
