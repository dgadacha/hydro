//! Health: hit points, damage, healing, and a death announced once per life.
//!
//! Nothing changes health directly. Other behaviors send a request; this
//! system applies the requests in order, at the fixed rate, and says what
//! really happened. A weapon never needs to know what it is shooting at.

use bevy::prelude::*;
use engine_core::components::HealthData;

/// Runtime state of the `Health` component of an object.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct Health {
    max: f32,
    initial: f32,
    current: f32,
    invulnerability: f32,
    /// Seconds left without damage.
    shield: f32,
    dead: bool,
}

impl Health {
    pub fn new(data: &HealthData) -> Self {
        let max = data.max.max(f32::MIN_POSITIVE);
        let initial = data.initial.clamp(f32::MIN_POSITIVE, max);
        Self {
            max,
            initial,
            current: initial,
            invulnerability: data.invulnerability.max(0.0),
            shield: 0.0,
            dead: false,
        }
    }

    pub fn current(&self) -> f32 {
        self.current
    }

    pub fn max(&self) -> f32 {
        self.max
    }

    pub fn is_dead(&self) -> bool {
        self.dead
    }

    pub fn is_invulnerable(&self) -> bool {
        self.shield > 0.0
    }
}

/// What caused some damage, for whatever wants to react to some kinds only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DamageKind {
    /// A link, or anything that does not say.
    #[default]
    Generic,
    /// A shot of a Weapon.
    Weapon,
    /// A Contact Damage volume.
    Contact,
    /// A Kill Zone in Kill mode.
    Zone,
}

/// Asks to remove health from an entity. Ignored if it has no enabled
/// `Health`, is dead, or is invulnerable.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct DamageRequest {
    pub target: Entity,
    /// Who caused it, when known.
    pub source: Option<Entity>,
    pub amount: f32,
    pub kind: DamageKind,
}

/// Asks to give health back, up to the maximum. Ignored on a dead entity.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct HealRequest {
    pub target: Entity,
    pub amount: f32,
}

/// Asks to start a new life with the initial health.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct ReviveRequest {
    pub target: Entity,
}

/// Health went down. `amount` is what was really removed.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct DamageApplied {
    pub target: Entity,
    pub source: Option<Entity>,
    pub amount: f32,
    pub kind: DamageKind,
}

/// Health went up. `amount` is what was really added.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Healed {
    pub target: Entity,
    pub amount: f32,
}

/// Health reached zero. Sent once per life.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Died {
    pub entity: Entity,
    pub source: Option<Entity>,
}

pub struct HealthPlugin;

impl Plugin for HealthPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<DamageRequest>()
            .add_message::<HealRequest>()
            .add_message::<ReviveRequest>()
            .add_message::<DamageApplied>()
            .add_message::<Healed>()
            .add_message::<Died>()
            .add_systems(FixedUpdate, apply_health_requests);
    }
}

/// Applies the requests of this tick: revives, then heals, then damage, each
/// in the order they were sent. A request for an entity that is gone, or
/// that has no `Health`, is dropped.
#[allow(clippy::too_many_arguments)]
pub(super) fn apply_health_requests(
    time: Res<Time>,
    mut healths: Query<&mut Health>,
    mut revives: MessageReader<ReviveRequest>,
    mut heals: MessageReader<HealRequest>,
    mut damages: MessageReader<DamageRequest>,
    mut applied: MessageWriter<DamageApplied>,
    mut healed: MessageWriter<Healed>,
    mut died: MessageWriter<Died>,
) {
    let delta = time.delta_secs();
    for mut health in &mut healths {
        if health.shield > 0.0 {
            health.shield = (health.shield - delta).max(0.0);
        }
    }

    for request in revives.read() {
        if let Ok(mut health) = healths.get_mut(request.target) {
            health.current = health.initial;
            health.shield = 0.0;
            health.dead = false;
        }
    }

    for request in heals.read() {
        let Ok(mut health) = healths.get_mut(request.target) else {
            continue;
        };
        if health.dead || !(request.amount.is_finite() && request.amount > 0.0) {
            continue;
        }
        let before = health.current;
        health.current = (before + request.amount).min(health.max);
        if health.current > before {
            healed.write(Healed {
                target: request.target,
                amount: health.current - before,
            });
        }
    }

    for request in damages.read() {
        let Ok(mut health) = healths.get_mut(request.target) else {
            continue;
        };
        if health.dead
            || health.shield > 0.0
            || !(request.amount.is_finite() && request.amount > 0.0)
        {
            continue;
        }
        let removed = request.amount.min(health.current);
        health.current -= removed;
        health.shield = health.invulnerability;
        applied.write(DamageApplied {
            target: request.target,
            source: request.source,
            amount: removed,
            kind: request.kind,
        });
        if health.current <= 0.0 {
            health.current = 0.0;
            health.dead = true;
            died.write(Died {
                entity: request.target,
                source: request.source,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    /// An app that runs exactly one fixed tick of 1/60 s per update.
    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
                1.0 / 60.0,
            )))
            .add_plugins(HealthPlugin);
        app.update(); // the first update has no elapsed time
        app
    }

    fn spawn(app: &mut App, data: HealthData) -> Entity {
        app.world_mut().spawn(Health::new(&data)).id()
    }

    fn damage(app: &mut App, target: Entity, amount: f32) {
        app.world_mut().write_message(DamageRequest {
            target,
            source: None,
            amount,
            kind: DamageKind::Generic,
        });
    }

    fn count<M: Message>(app: &mut App) -> usize {
        app.world_mut()
            .resource_mut::<Messages<M>>()
            .drain()
            .count()
    }

    fn current(app: &App, entity: Entity) -> f32 {
        app.world().get::<Health>(entity).unwrap().current()
    }

    #[test]
    fn starts_at_initial_clamped_to_max() {
        let health = Health::new(&HealthData {
            max: 50.0,
            initial: 80.0,
            invulnerability: 0.0,
        });
        assert_eq!((health.current(), health.max()), (50.0, 50.0));
        assert!(!health.is_dead());
    }

    #[test]
    fn damage_is_clamped_and_death_is_announced_once() {
        let mut app = app();
        let entity = spawn(&mut app, HealthData::default());
        damage(&mut app, entity, 30.0);
        app.update();
        assert_eq!(current(&app, entity), 70.0);
        assert_eq!(count::<DamageApplied>(&mut app), 1);
        assert_eq!(count::<Died>(&mut app), 0);

        // Three hits in one tick: the second kills, the third is ignored.
        damage(&mut app, entity, 30.0);
        damage(&mut app, entity, 500.0);
        damage(&mut app, entity, 10.0);
        app.update();
        assert_eq!(current(&app, entity), 0.0);
        let applied: Vec<f32> = app
            .world_mut()
            .resource_mut::<Messages<DamageApplied>>()
            .drain()
            .map(|message| message.amount)
            .collect();
        assert_eq!(
            applied,
            [30.0, 40.0],
            "the lethal hit only removes what was left"
        );
        assert_eq!(count::<Died>(&mut app), 1);

        damage(&mut app, entity, 10.0);
        app.update();
        assert_eq!(
            count::<Died>(&mut app),
            0,
            "a dead object does not die again"
        );
        assert_eq!(count::<DamageApplied>(&mut app), 0);
    }

    #[test]
    fn healing_stops_at_max_and_does_not_raise_the_dead() {
        let mut app = app();
        let entity = spawn(
            &mut app,
            HealthData {
                max: 100.0,
                initial: 60.0,
                invulnerability: 0.0,
            },
        );
        app.world_mut().write_message(HealRequest {
            target: entity,
            amount: 500.0,
        });
        app.update();
        assert_eq!(current(&app, entity), 100.0);
        let healed: Vec<f32> = app
            .world_mut()
            .resource_mut::<Messages<Healed>>()
            .drain()
            .map(|m| m.amount)
            .collect();
        assert_eq!(healed, [40.0]);

        damage(&mut app, entity, 100.0);
        app.update();
        app.world_mut().write_message(HealRequest {
            target: entity,
            amount: 10.0,
        });
        app.update();
        assert_eq!(current(&app, entity), 0.0);
        assert!(app.world().get::<Health>(entity).unwrap().is_dead());
    }

    #[test]
    fn revive_starts_a_new_life_that_can_end_again() {
        let mut app = app();
        let entity = spawn(
            &mut app,
            HealthData {
                max: 100.0,
                initial: 40.0,
                invulnerability: 0.0,
            },
        );
        damage(&mut app, entity, 40.0);
        app.update();
        assert_eq!(count::<Died>(&mut app), 1);
        app.world_mut()
            .write_message(ReviveRequest { target: entity });
        app.update();
        assert_eq!(current(&app, entity), 40.0);
        damage(&mut app, entity, 40.0);
        app.update();
        assert_eq!(count::<Died>(&mut app), 1, "one death per life");
    }

    #[test]
    fn invulnerability_blocks_damage_for_its_duration() {
        let mut app = app();
        let entity = spawn(
            &mut app,
            HealthData {
                max: 100.0,
                initial: 100.0,
                invulnerability: 0.5,
            },
        );
        damage(&mut app, entity, 10.0);
        app.update();
        // Every tick for 0.4 s: nothing passes.
        for _ in 0..24 {
            damage(&mut app, entity, 10.0);
            app.update();
        }
        assert_eq!(current(&app, entity), 90.0);
        for _ in 0..10 {
            app.update();
        }
        damage(&mut app, entity, 10.0);
        app.update();
        assert_eq!(current(&app, entity), 80.0);
    }

    #[test]
    fn bad_amounts_and_missing_targets_are_ignored() {
        let mut app = app();
        let entity = spawn(&mut app, HealthData::default());
        let gone = app.world_mut().spawn_empty().id();
        app.world_mut().despawn(gone);
        for amount in [0.0, -5.0, f32::NAN, f32::INFINITY] {
            damage(&mut app, entity, amount);
        }
        damage(&mut app, gone, 10.0);
        app.world_mut().write_message(HealRequest {
            target: gone,
            amount: 1.0,
        });
        app.world_mut()
            .write_message(ReviveRequest { target: gone });
        app.update();
        assert_eq!(current(&app, entity), 100.0);
        assert_eq!(count::<DamageApplied>(&mut app), 0);
    }
}
