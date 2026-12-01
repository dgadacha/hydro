//! Weapon and Contact Damage: what takes Health away.
//!
//! Both only ask: they send damage requests, and Health decides what
//! happens (invulnerability, death). They run after the physics step, so
//! a shot sees where things are now, and before Health, so the damage of
//! a step is applied in that same step.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use engine_core::components::{Affects, ContactDamageData, WeaponAim, WeaponData};

use super::bindings::{ActionRequest, BehaviorEvent};
use super::health::{DamageKind, DamageRequest, Health};
use super::input::MoveIntent;
use super::world::{Layer, concerns};

/// Runtime state of the `Weapon` component.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct Weapon {
    pub aim: WeaponAim,
    pub damage: f32,
    pub fire_rate: f32,
    pub range: f32,
    /// 0: never reloads.
    pub magazine: u32,
    pub reload_time: f32,
    pub affects: Affects,
    ammo: u32,
    /// Seconds before the next shot is possible.
    cooldown: f32,
    /// Seconds left in the reload in progress.
    reloading: Option<f32>,
    shots: u64,
}

impl Weapon {
    pub fn new(data: &WeaponData) -> Self {
        Self {
            aim: data.aim,
            damage: data.damage,
            fire_rate: data.fire_rate,
            range: data.range,
            magazine: data.magazine,
            reload_time: data.reload_time,
            affects: data.affects,
            ammo: data.magazine,
            cooldown: 0.0,
            reloading: None,
            shots: 0,
        }
    }

    /// Shots left in the magazine; `None` for a weapon that never reloads.
    pub fn ammo(&self) -> Option<u32> {
        (self.magazine > 0).then_some(self.ammo)
    }

    pub fn is_reloading(&self) -> bool {
        self.reloading.is_some()
    }

    /// Shots fired since the game started.
    pub fn shots(&self) -> u64 {
        self.shots
    }

    fn ready(&self) -> bool {
        self.reloading.is_none() && self.cooldown <= 1e-4 && (self.magazine == 0 || self.ammo > 0)
    }

    /// Starts a reload, unless there is nothing to reload or one is going on.
    fn start_reload(&mut self) {
        if self.magazine > 0 && self.ammo < self.magazine && self.reloading.is_none() {
            self.reloading = Some(self.reload_time);
        }
    }
}

/// Runtime state of the `ContactDamage` component.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct ContactDamage {
    pub damage: f32,
    pub interval: f32,
    pub affects: Affects,
    /// What is in the volume now.
    inside: Vec<Entity>,
    /// When each target was last hit, on the clock of this volume.
    last_hit: HashMap<Entity, f32>,
    clock: f32,
}

impl ContactDamage {
    pub fn new(data: &ContactDamageData) -> Self {
        Self {
            damage: data.damage,
            interval: data.interval,
            affects: data.affects,
            inside: Vec::new(),
            last_hit: HashMap::new(),
            clock: 0.0,
        }
    }
}

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (run_weapons, run_contact_damage)
                .after(PhysicsSet::Writeback)
                .before(super::health::apply_health_requests),
        );
    }
}

/// The object whose Health a hit on `entity` takes: the object itself, or
/// the nearest of its parents that has Health.
fn health_owner(
    mut entity: Entity,
    parents: &Query<&ChildOf>,
    healths: &Query<(), With<Health>>,
) -> Option<Entity> {
    for _ in 0..64 {
        if healths.contains(entity) {
            return Some(entity);
        }
        entity = parents.get(entity).ok()?.parent();
    }
    None
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn run_weapons(
    time: Res<Time>,
    physics: ReadRapierContext,
    mut requests: MessageReader<ActionRequest>,
    mut weapons: Query<(
        Entity,
        &mut Weapon,
        &GlobalTransform,
        Option<&mut MoveIntent>,
    )>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    parents: Query<&ChildOf>,
    healths: Query<(), With<Health>>,
    layers: Query<&Layer>,
    mut damage: MessageWriter<DamageRequest>,
    mut events: MessageWriter<BehaviorEvent>,
) {
    let delta = time.delta_secs();
    let mut fire_asked = Vec::new();
    let mut reload_asked = Vec::new();
    for request in requests.read() {
        if request.is("Weapon", "fire") {
            fire_asked.push(request.target);
        } else if request.is("Weapon", "reload") {
            reload_asked.push(request.target);
        }
    }
    let view = cameras
        .iter()
        .find(|(camera, _)| camera.is_active)
        .map(|(_, place)| (place.translation(), place.forward().as_vec3()));
    let context = physics.single().ok();
    let mut say = |source, event| {
        events.write(BehaviorEvent {
            source,
            component: "Weapon",
            event,
        });
    };

    for (entity, mut weapon, place, intent) in &mut weapons {
        let weapon = &mut *weapon;
        weapon.cooldown = (weapon.cooldown - delta).max(0.0);
        if let Some(left) = weapon.reloading {
            let left = left - delta;
            if left <= 1e-4 {
                weapon.reloading = None;
                weapon.ammo = weapon.magazine;
                say(entity, "reloaded");
            } else {
                weapon.reloading = Some(left);
            }
        }

        // A press is used by the first step that sees it, ready or not: a
        // click during the cooldown is not kept for later.
        let (held, reload_key) = match intent {
            Some(mut intent) => {
                // Taken first, every step: `||` would skip it while held.
                let pressed = std::mem::take(&mut intent.fire_pressed);
                (
                    pressed || intent.fire_held,
                    std::mem::take(&mut intent.reload_pressed),
                )
            }
            None => (false, false),
        };
        if reload_key || reload_asked.contains(&entity) {
            weapon.start_reload();
        }
        let wants = held || fire_asked.contains(&entity);
        if !(wants && weapon.ready()) {
            continue;
        }

        // One shot: the first solid thing on the line, the shooter left out.
        let (origin, direction) = match (weapon.aim, view) {
            (WeaponAim::Camera, Some(view)) => view,
            _ => (place.translation(), place.forward().as_vec3()),
        };
        weapon.cooldown += 1.0 / weapon.fire_rate;
        weapon.shots += 1;
        if weapon.magazine > 0 {
            weapon.ammo -= 1;
            if weapon.ammo == 0 {
                weapon.start_reload();
            }
        }
        say(entity, "fired");
        let filter = QueryFilter::new()
            .exclude_sensors()
            .exclude_collider(entity)
            .exclude_rigid_body(entity);
        let hit = context
            .as_ref()
            .and_then(|context| context.cast_ray(origin, direction, weapon.range, true, filter));
        let Some((struck, _)) = hit else {
            continue;
        };
        let Some(target) = health_owner(struck, &parents, &healths) else {
            continue;
        };
        if target == entity || !concerns(weapon.affects, layers.get(struck).ok()) {
            continue;
        }
        damage.write(DamageRequest {
            target,
            source: Some(entity),
            amount: weapon.damage,
            kind: DamageKind::Weapon,
        });
        say(entity, "hit");
    }
}

#[allow(clippy::too_many_arguments)]
fn run_contact_damage(
    time: Res<Time>,
    mut collisions: MessageReader<CollisionEvent>,
    mut zones: Query<(Entity, &mut ContactDamage)>,
    exists: Query<()>,
    parents: Query<&ChildOf>,
    healths: Query<(), With<Health>>,
    layers: Query<&Layer>,
    mut damage: MessageWriter<DamageRequest>,
) {
    for event in collisions.read() {
        let (a, b, started) = match *event {
            CollisionEvent::Started(a, b, _) => (a, b, true),
            CollisionEvent::Stopped(a, b, _) => (a, b, false),
        };
        for (zone, other) in [(a, b), (b, a)] {
            let Ok((_, mut zone)) = zones.get_mut(zone) else {
                continue;
            };
            let known = zone.inside.contains(&other);
            if started && !known {
                zone.inside.push(other);
            } else if !started {
                zone.inside.retain(|inside| *inside != other);
            }
        }
    }

    let delta = time.delta_secs();
    for (entity, mut zone) in &mut zones {
        let zone = &mut *zone;
        zone.clock += delta;
        // What left the game left the volume too.
        zone.inside.retain(|inside| exists.contains(*inside));
        let mut hit_now = Vec::new();
        for &other in &zone.inside {
            let Some(target) = health_owner(other, &parents, &healths) else {
                continue;
            };
            if target == entity
                || hit_now.contains(&target)
                || !concerns(zone.affects, layers.get(other).ok())
            {
                continue;
            }
            let due = zone
                .last_hit
                .get(&target)
                .is_none_or(|last| zone.clock - last >= zone.interval - 1e-4);
            if due {
                hit_now.push(target);
            }
        }
        for target in hit_now {
            zone.last_hit.insert(target, zone.clock);
            damage.write(DamageRequest {
                target,
                source: Some(entity),
                amount: zone.damage,
                kind: DamageKind::Contact,
            });
        }
    }
}
