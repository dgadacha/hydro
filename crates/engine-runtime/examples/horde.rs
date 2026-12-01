//! Measures the cost of a horde: N characters with a Follow Target walking
//! to the player, on a wide floor, with physics and every behavior, without
//! drawing. Each picture runs one 60 Hz physics step.
//!
//!     cargo run --release -p engine-runtime --example horde -- 100 500 1000
//!
//! With `--idle`, the same characters stand still, without a Follow Target:
//! what the character controller costs by itself.

use std::time::{Duration, Instant};

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use engine_core::SceneFile;
use engine_runtime::{BehaviorsPlugin, ObjectIndex, SimulationPlugin, spawn_scene};

fn object(n: usize, name: &str, at: [f32; 3], components: &str) -> String {
    format!(
        r#"{{"id":"00000000-0000-4000-8000-{n:012}","name":"{name}","parent":null,"active":true,"components":{{"Transform":{{"position":[{},{},{}]}}{components}}}}}"#,
        at[0], at[1], at[2]
    )
}

fn scene(count: usize, idle: bool) -> SceneFile {
    let capsule = r#""Collider":{"shape":{"capsule":{"radius":0.35,"height":1.8}}}"#;
    let mut objects = vec![
        object(
            1,
            "Floor",
            [0.0, -0.5, 0.0],
            r#","Collider":{"shape":{"box":{"size":[400,1,400]}}}"#,
        ),
        object(
            2,
            "Player",
            [0.0, 0.95, 0.0],
            &format!(r#",{capsule},"CharacterMotor":{{}},"PlayerInput":{{}}"#),
        ),
    ];
    // Rings around the player, from 15 m out, 1.2 m apart.
    let mut placed = 0;
    let mut ring = 0;
    while placed < count {
        let radius = 15.0 + ring as f32 * 1.5;
        let around = ((std::f32::consts::TAU * radius / 1.2) as usize).max(1);
        for k in 0..around.min(count - placed) {
            let angle = k as f32 / around as f32 * std::f32::consts::TAU;
            objects.push(object(
                100 + placed,
                "Zombie",
                [radius * angle.cos(), 0.95, radius * angle.sin()],
                &if idle {
                    format!(r#",{capsule},"CharacterMotor":{{}}"#)
                } else {
                    format!(
                        r#",{capsule},"CharacterMotor":{{}},"FollowTarget":{{"detectionRadius":500}}"#
                    )
                },
            ));
            placed += 1;
        }
        ring += 1;
    }
    SceneFile::from_json(&format!(
        r#"{{"schemaVersion":1,"id":"scene-horde","name":"Horde","objects":[{}]}}"#,
        objects.join(",")
    ))
    .expect("valid scene")
}

fn main() {
    let idle = std::env::args().any(|a| a == "--idle");
    let counts: Vec<usize> = std::env::args()
        .skip(1)
        .filter_map(|a| a.parse().ok())
        .collect();
    let counts = if counts.is_empty() {
        vec![100, 500, 1000]
    } else {
        counts
    };
    let what = if idle { "standing" } else { "followers" };
    println!("{what:>9}  mean ms  p95 ms  max ms  (one 60 Hz physics step per picture, 10 s)");
    for count in counts {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            TransformPlugin,
            bevy::input::InputPlugin,
            SimulationPlugin,
            BehaviorsPlugin,
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / 60.0,
        )))
        .init_resource::<ObjectIndex>();
        spawn_scene(app.world_mut(), &scene(count, idle));
        for _ in 0..60 {
            app.update();
        }
        // 10 s: the horde walks in, then crowds around the player.
        let mut times: Vec<f64> = (0..600)
            .map(|_| {
                let start = Instant::now();
                app.update();
                start.elapsed().as_secs_f64() * 1000.0
            })
            .collect();
        if std::env::args().any(|a| a == "--seconds") {
            let per_second: Vec<String> = times
                .chunks(60)
                .map(|second| format!("{:.1}", second.iter().sum::<f64>() / second.len() as f64))
                .collect();
            println!("  mean ms, second by second: {}", per_second.join(" "));
        }
        let mean = times.iter().sum::<f64>() / times.len() as f64;
        times.sort_by(f64::total_cmp);
        let p95 = times[times.len() * 95 / 100];
        let max = times[times.len() - 1];
        println!("{count:>9}  {mean:>7.2}  {p95:>6.2}  {max:>6.2}");
    }
}
