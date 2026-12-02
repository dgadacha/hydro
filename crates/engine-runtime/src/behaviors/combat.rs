//! Weapon and Contact Damage: what takes Health away.
//!
//! Both only ask: they send damage requests, and Health decides what
//! happens (invulnerability, death). They run after the physics step, so
//! a shot sees where things are now, and before Health, so the damage of
//! a step is applied in that same step.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use engine_core::components::{
    Affects, ComponentData as _, ContactDamageData, WeaponAim, WeaponData,
};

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
    /// Ammo outside the magazine; `None` for an endless supply.
    reserve: Option<u32>,
    max_reserve: u32,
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
            reserve: data
                .limited_reserve
                .then_some(data.reserve.min(data.max_reserve)),
            max_reserve: data.max_reserve,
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

    /// Ammo in the reserve; `None` for an endless supply.
    pub fn reserve(&self) -> Option<u32> {
        if self.magazine == 0 {
            None
        } else {
            self.reserve
        }
    }

    /// The magazine after a reload: what it lacks, taken from the reserve.
    fn finish_reload(&mut self) {
        match &mut self.reserve {
            None => self.ammo = self.magazine,
            Some(reserve) => {
                let taken = (self.magazine - self.ammo).min(*reserve);
                self.ammo += taken;
                *reserve -= taken;
            }
        }
    }

    /// The reserve full, up to its maximum.
    pub fn refill(&mut self) {
        if let Some(reserve) = &mut self.reserve {
            *reserve = self.max_reserve;
        }
    }

    /// `amount` more in the reserve, never above its maximum.
    pub fn add_ammo(&mut self, amount: f32) {
        if let Some(reserve) = &mut self.reserve
            && amount.is_finite()
            && amount > 0.0
        {
            let added = amount.round().min(u32::MAX as f32) as u32;
            *reserve = reserve.saturating_add(added).min(self.max_reserve);
        }
    }

    /// Starts a reload, unless there is nothing to reload, nothing to reload
    /// with, or one is going on.
    fn start_reload(&mut self) {
        let has_ammo = self.reserve.is_none_or(|reserve| reserve > 0);
        if self.magazine > 0 && self.ammo < self.magazine && has_ammo && self.reloading.is_none() {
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
    let mut ammo_asked = Vec::new();
    for request in requests.read() {
        if request.is("Weapon", "fire") {
            fire_asked.push(request.target);
        } else if request.is("Weapon", "reload") {
            reload_asked.push(request.target);
        } else if request.is("Weapon", "refill") || request.is("Weapon", "addAmmo") {
            ammo_asked.push(request.clone());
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
        for request in ammo_asked.iter().filter(|request| request.target == entity) {
            if request.action == "refill" {
                weapon.refill();
            } else {
                weapon.add_ammo(request.number("amount").unwrap_or(0.0));
            }
            // A weapon that ran dry reloads as soon as it has something.
            if weapon.ammo == 0 {
                weapon.start_reload();
            }
        }
        weapon.cooldown = (weapon.cooldown - delta).max(0.0);
        if let Some(left) = weapon.reloading {
            let left = left - delta;
            if left <= 1e-4 {
                weapon.reloading = None;
                weapon.finish_reload();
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
    lives: Query<&Health>,
    layers: Query<&Layer>,
    mut damage: MessageWriter<DamageRequest>,
    mut events: MessageWriter<BehaviorEvent>,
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
        // Carried by a character that died (a zombie's bite): it hurts no more.
        if health_owner(entity, &parents, &healths)
            .and_then(|owner| lives.get(owner).ok())
            .is_some_and(Health::is_dead)
        {
            continue;
        }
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
            events.write(BehaviorEvent {
                source: entity,
                component: ContactDamageData::NAME,
                event: "hit",
            });
        }
    }
}

#[cfg(test)]
mod reserve_tests {
    use super::*;

    fn pistol(limited: bool) -> Weapon {
        Weapon::new(&WeaponData {
            magazine: 12,
            limited_reserve: limited,
            reserve: 20,
            max_reserve: 30,
            ..WeaponData::default()
        })
    }

    #[test]
    fn a_reload_takes_only_what_the_magazine_lacks_from_the_reserve() {
        let mut weapon = pistol(true);
        assert_eq!((weapon.ammo(), weapon.reserve()), (Some(12), Some(20)));
        weapon.ammo = 4;
        weapon.finish_reload();
        assert_eq!((weapon.ammo(), weapon.reserve()), (Some(12), Some(12)));
        // Not enough left: what there is.
        weapon.ammo = 0;
        weapon.reserve = Some(5);
        weapon.finish_reload();
        assert_eq!((weapon.ammo(), weapon.reserve()), (Some(5), Some(0)));
    }

    #[test]
    fn an_empty_reserve_cannot_reload_and_an_empty_magazine_cannot_fire() {
        let mut weapon = pistol(true);
        weapon.ammo = 0;
        weapon.reserve = Some(0);
        weapon.start_reload();
        assert!(!weapon.is_reloading(), "nothing to reload with");
        assert!(!weapon.ready(), "no shot from an empty magazine");
    }

    #[test]
    fn refill_and_add_ammo_never_go_above_the_maximum() {
        let mut weapon = pistol(true);
        weapon.add_ammo(4.0);
        assert_eq!(weapon.reserve(), Some(24));
        weapon.add_ammo(100.0);
        assert_eq!(weapon.reserve(), Some(30));
        weapon.reserve = Some(0);
        weapon.refill();
        assert_eq!(weapon.reserve(), Some(30));
        weapon.add_ammo(-5.0);
        assert_eq!(
            weapon.reserve(),
            Some(30),
            "a negative amount takes nothing"
        );
    }

    #[test]
    fn without_a_limited_reserve_nothing_changes() {
        let mut weapon = pistol(false);
        assert_eq!(weapon.reserve(), None);
        weapon.ammo = 0;
        weapon.start_reload();
        assert!(weapon.is_reloading());
        weapon.finish_reload();
        assert_eq!(weapon.ammo(), Some(12));
        weapon.refill();
        assert_eq!(weapon.reserve(), None);
    }
}
