//! Native behaviors: gameplay components run by generic systems.
//!
//! A behavior is described in the catalog of `engine-core` (identifier,
//! properties, events, actions) and lives here as plain ECS data. Nothing
//! in this module knows a game or a template.

pub mod activation;
pub mod aim;
pub mod animator;
pub mod bindings;
pub mod cameras;
pub mod combat;
pub mod death;
pub mod first_person;
pub mod flow;
pub mod follow;
pub mod gameplay;
pub mod health;
pub mod input;
pub mod interface;
pub mod motor;
pub mod mover;
pub mod nav;
pub mod spawner;
pub mod waves;
pub mod world;

#[cfg(test)]
mod activation_tests;
#[cfg(test)]
mod bindings_tests;
#[cfg(test)]
mod camera_tests;
#[cfg(test)]
mod combat_tests;
#[cfg(test)]
mod console_tests;
#[cfg(test)]
mod controller_tests;
#[cfg(test)]
mod flow_tests;
#[cfg(test)]
mod follow_tests;
#[cfg(test)]
mod interface_tests;
#[cfg(test)]
mod mover_tests;
#[cfg(test)]
mod purchase_tests;
#[cfg(test)]
mod spawner_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod waves_tests;
#[cfg(test)]
mod world_tests;

use bevy::prelude::*;
use serde_json::{Map, Value, json};

use crate::scene::ObjectId;
pub use aim::{AimController, PointerPosition};
pub use animator::Animator;
pub use bindings::{ActionRequest, BehaviorEvent, BindingStats, Bindings};
pub use cameras::{ThirdPersonCamera, TopDownCamera};
pub use combat::{ContactDamage, Weapon};
pub use death::DeathAction;
pub use first_person::FirstPersonCamera;
pub use flow::{GameFlow, GameFlowState};
pub use follow::FollowTarget;
pub use gameplay::{Collectible, GameTimer, Interactable, Purchasable, Score};
pub use health::{DamageApplied, DamageRequest, Died, HealRequest, Healed, Health, ReviveRequest};
pub use input::{ActionMap, LookInput, MoveIntent, PlayerInput, PointerCapture};
pub use interface::{Crosshair, InterfaceDrawingPlugin, InterfacePreview, UiText};
pub use motor::{CharacterMotor, MotorSettings, PhysicsPose};
pub use mover::Mover;
pub use spawner::{PrefabCache, Spawned, Spawner};
pub use waves::WaveDirector;
pub use world::{
    Checkpoint, EnteredKillZone, KillZone, Layer, ReachedCheckpoint, RespawnPoint, Respawned,
};

/// Adds the systems of every native behavior. The editing world does not
/// have it: behaviors only run while the game runs.
pub struct BehaviorsPlugin;

impl Plugin for BehaviorsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            health::HealthPlugin,
            input::InputPlugin,
            motor::MotorPlugin,
            first_person::FirstPersonPlugin,
            cameras::CamerasPlugin,
            aim::AimPlugin,
            bindings::BindingsPlugin,
            gameplay::GameplayPlugin,
            death::DeathPlugin,
            combat::CombatPlugin,
            follow::FollowPlugin,
            world::WorldPlugin,
            interface::InterfacePlugin,
            flow::GameFlowPlugin,
        ))
        // Bevy takes at most 15 plugins in one call.
        .add_plugins((
            activation::ActivationPlugin,
            mover::MoverPlugin,
            spawner::SpawnerPlugin,
            waves::WavesPlugin,
            animator::AnimatorPlugin,
            nav::NavPlugin,
        ))
        .add_systems(Update, cameras::want_pointer);
    }
}

/// Values that only exist while the game runs, by object id then by
/// component name:
/// `{"<uuid>": {"Transform": {"position": [0, 1, 0]}, "Health": {"current": 80.0, "dead": false}}}`.
/// Every object has its current position; behaviors add their own state.
/// For the inspector during Play.
pub fn live_values(world: &mut World) -> Value {
    let mut query = world.query_filtered::<(Entity, &ObjectId), With<Transform>>();
    let ids: Vec<_> = query
        .iter(world)
        .map(|(entity, id)| (entity, id.0))
        .collect();
    let mut objects = Map::new();
    for (entity, id) in ids {
        objects.insert(id.to_string(), Value::Object(object_live(world, entity)));
    }
    Value::Object(objects)
}

/// The live values of one object, by component name. Empty for an entity
/// that is not a scene object.
pub fn object_live(world: &World, entity: Entity) -> Map<String, Value> {
    let mut components = Map::new();
    let Ok(object) = world.get_entity(entity) else {
        return components;
    };
    let Some(transform) = object.get::<Transform>() else {
        return components;
    };
    components.insert(
        "Transform".into(),
        json!({"position": transform.translation.to_array()}),
    );
    if let Some(health) = object.get::<Health>() {
        components.insert(
            "Health".into(),
            json!({"current": health.current(), "dead": health.is_dead()}),
        );
    }
    if let Some(motor) = object.get::<CharacterMotor>() {
        // Under the name of the component the motor comes from.
        components.insert(
            motor.source.into(),
            json!({
                "grounded": motor.is_grounded(),
                "speed": (motor.ground_speed() * 100.0).round() / 100.0,
                "crouched": motor.is_crouched(),
            }),
        );
    }
    if let Some(score) = object.get::<Score>() {
        components.insert("Score".into(), json!({"value": score.value()}));
    }
    if let Some(timer) = object.get::<GameTimer>() {
        components.insert(
            "Timer".into(),
            json!({
                "time": (timer.time() * 10.0).round() / 10.0,
                "running": timer.is_running(),
            }),
        );
    }
    if let Some(follow) = object.get::<FollowTarget>() {
        components.insert(
            "FollowTarget".into(),
            json!({"chasing": follow.is_chasing()}),
        );
    }
    if let Some(weapon) = object.get::<Weapon>() {
        // A weapon that never reloads has no ammo to show.
        let mut values = Map::new();
        if let Some(ammo) = weapon.ammo() {
            values.insert("ammo".into(), json!(ammo));
        }
        if let Some(reserve) = weapon.reserve() {
            values.insert("reserve".into(), json!(reserve));
        }
        values.insert("reloading".into(), json!(weapon.is_reloading()));
        components.insert("Weapon".into(), Value::Object(values));
    }
    if let Some(aim) = world_aim(object.get::<AimController>()) {
        components.insert("AimController".into(), aim);
    }
    if let Some(mover) = object.get::<Mover>() {
        components.insert(
            "Mover".into(),
            json!({"open": mover.is_open(), "moving": mover.is_moving()}),
        );
    }
    if let Some(animator) = object.get::<Animator>() {
        components.insert(
            "Animator".into(),
            json!({"playing": animator.playing().map_or("-", |clip| clip.label())}),
        );
    }
    if let Some(director) = object.get::<WaveDirector>() {
        let mut values = Map::new();
        values.insert("wave".into(), json!(director.wave()));
        values.insert("alive".into(), json!(director.alive()));
        values.insert("remaining".into(), json!(director.remaining()));
        if let Some(left) = director.next_wave_in() {
            values.insert("breakIn".into(), json!((left * 10.0).ceil() / 10.0));
        }
        components.insert("WaveDirector".into(), Value::Object(values));
    }
    if let Some(item) = object.get::<Purchasable>() {
        components.insert("Purchasable".into(), json!({"bought": item.is_bought()}));
    }
    if let Some(spawner) = object.get::<Spawner>() {
        components.insert("Spawner".into(), json!({"spawned": spawner.spawned()}));
    }
    if object.contains::<GameFlow>() {
        let state = world
            .get_resource::<GameFlowState>()
            .copied()
            .unwrap_or_default();
        let mut values = Map::new();
        values.insert("ended".into(), json!(state.is_ended()));
        if let Some(left) = state.restart_in() {
            values.insert("restartIn".into(), json!((left * 10.0).ceil() / 10.0));
        }
        components.insert("GameFlow".into(), Value::Object(values));
    }
    if let Some(text) = object.get::<UiText>() {
        components.insert(
            "UIText".into(),
            json!({"text": text.shown(), "visible": text.is_visible()}),
        );
    }
    components
}

/// Where an Aim Controller faces, in degrees around the vertical: 0 faces
/// -Z, 90 faces -X, -90 faces +X.
fn world_aim(aim: Option<&AimController>) -> Option<Value> {
    aim.map(|aim| json!({"facing": (aim.yaw().to_degrees() * 10.0).round() / 10.0}))
}
