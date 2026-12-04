//! Fixed 60 Hz simulation with Rapier stepped once per fixed tick.

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::Real;
use bevy_rapier3d::prelude::*;

/// Simulation rate in ticks per second.
pub const FIXED_HZ: f64 = 60.0;
/// A slow frame runs at most this many fixed ticks; the rest of the time is dropped.
pub const MAX_CATCH_UP_TICKS: u32 = 4;

/// Counters exposed to diagnostics.
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct SimulationStats {
    /// Fixed ticks run since startup.
    pub fixed_ticks: u64,
    /// Frames whose real duration went past the catch-up limit.
    pub overruns: u64,
}

/// Configures the fixed loop and adds Rapier to `FixedUpdate`.
///
/// Rapier is added exactly once, here. Do not add `RapierPhysicsPlugin` elsewhere.
pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(FIXED_HZ))
            .insert_resource(TimestepMode::Fixed {
                dt: (1.0 / FIXED_HZ) as f32,
                substeps: 1,
            })
            .init_resource::<SimulationStats>()
            .add_plugins(RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule())
            .add_systems(Startup, limit_catch_up)
            .add_systems(First, count_overruns.after(bevy::time::TimeSystems))
            .add_systems(FixedFirst, count_fixed_ticks);
    }
}

/// The longest frame whose game time is kept whole.
pub(crate) fn max_frame_delta() -> Duration {
    Duration::from_secs_f64(f64::from(MAX_CATCH_UP_TICKS) / FIXED_HZ)
}

fn limit_catch_up(mut time: ResMut<Time<Virtual>>) {
    time.set_max_delta(max_frame_delta());
}

fn count_fixed_ticks(mut stats: ResMut<SimulationStats>) {
    stats.fixed_ticks += 1;
}

fn count_overruns(
    real: Res<Time<Real>>,
    mut stats: ResMut<SimulationStats>,
    mut last_warning: Local<Option<Duration>>,
) {
    if real.delta() <= max_frame_delta() {
        return;
    }
    stats.overruns += 1;
    // One log line per second at most, so a long stall does not flood the console.
    let now = real.elapsed();
    if last_warning.is_none_or(|previous| now - previous >= Duration::from_secs(1)) {
        *last_warning = Some(now);
        warn!(
            "frame took {:.1} ms, simulation time dropped beyond {MAX_CATCH_UP_TICKS} ticks ({} overruns)",
            real.delta_secs_f64() * 1000.0,
            stats.overruns
        );
    }
}

#[cfg(test)]
mod tests {
    use bevy::time::TimeUpdateStrategy;

    use super::*;

    fn headless_app(frame: Duration) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(frame));
        app
    }

    #[test]
    fn dynamic_body_falls_and_rests_on_the_ground() {
        let mut app = headless_app(Duration::from_secs_f64(1.0 / FIXED_HZ));
        app.world_mut().spawn((
            Transform::from_xyz(0.0, -0.1, 0.0),
            Collider::cuboid(10.0, 0.1, 10.0),
        ));
        let body = app
            .world_mut()
            .spawn((
                Transform::from_xyz(0.0, 4.0, 0.0),
                RigidBody::Dynamic,
                Collider::cuboid(0.5, 0.5, 0.5),
            ))
            .id();

        // Free fall over the ticks actually run. Stepping the physics twice per
        // tick would double the elapsed time and roughly quadruple the distance.
        for _ in 0..30 {
            app.update();
        }
        let ticks = app.world().resource::<SimulationStats>().fixed_ticks as f32;
        let dt = (1.0 / FIXED_HZ) as f32;
        let expected = 0.5 * 9.81 * dt * dt * ticks * (ticks + 1.0);
        let fallen = 4.0 - app.world().get::<Transform>(body).unwrap().translation.y;
        assert!(
            (fallen - expected).abs() < 0.15 * expected,
            "after {ticks} ticks the body fell {fallen} m, expected about {expected} m"
        );

        for _ in 0..270 {
            app.update();
        }
        let resting = app.world().get::<Transform>(body).unwrap().translation.y;
        assert!(
            (resting - 0.5).abs() < 0.05,
            "body should rest on the ground at y = 0.5, got {resting}"
        );
    }

    #[test]
    fn one_fixed_tick_per_60_hz_frame() {
        let mut app = headless_app(Duration::from_secs_f64(1.0 / FIXED_HZ));
        for _ in 0..121 {
            app.update();
        }
        let ticks = app.world().resource::<SimulationStats>().fixed_ticks;
        assert!((119..=121).contains(&ticks), "ticks = {ticks}");
    }

    #[test]
    fn slow_frames_run_at_most_four_ticks() {
        let mut app = headless_app(Duration::from_secs(1));
        app.update(); // first frame has no delta
        let mut previous = app.world().resource::<SimulationStats>().fixed_ticks;
        for _ in 0..5 {
            app.update();
            let now = app.world().resource::<SimulationStats>().fixed_ticks;
            let ran = now - previous;
            assert!(
                (3..=u64::from(MAX_CATCH_UP_TICKS)).contains(&ran),
                "a 1 s frame ran {ran} ticks"
            );
            previous = now;
        }
        assert!(app.world().resource::<SimulationStats>().overruns >= 5);
    }
}
