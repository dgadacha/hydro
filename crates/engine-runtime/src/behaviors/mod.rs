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
pub mod first_person;
pub mod flow;
pub mod follow;
pub mod gameplay;
pub mod input;
pub mod interface;
pub mod logic;
pub mod motor;
pub mod nav;
pub mod spawner;
pub mod tags;
pub mod world;

#[cfg(test)]
mod activation_tests;
#[cfg(test)]
mod bindings_tests;
#[cfg(test)]
mod camera_tests;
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
mod key_event_tests;
#[cfg(test)]
mod logic_adapter_tests;
#[cfg(test)]
mod logic_tests;
#[cfg(test)]
mod spawner_tests;
#[cfg(test)]
mod tags_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod time_tests;
#[cfg(test)]
mod world_tests;

use bevy::prelude::*;
use serde_json::{Map, Value, json};

use crate::scene::ObjectId;
pub use aim::{AimController, PointerPosition};
pub use animator::Animator;
pub use bindings::{ActionRequest, BehaviorEvent, BindingStats, Bindings};
pub use cameras::{ThirdPersonCamera, TopDownCamera};
pub use first_person::FirstPersonCamera;
pub use flow::{GameFlow, GameFlowState};
pub use follow::FollowTarget;
pub use gameplay::{GameTimer, Interactable, Score};
pub use input::{ActionEdges, ActionMap, LookInput, MoveIntent, PlayerInput, PointerCapture};
pub use interface::{Crosshair, InterfaceDrawingPlugin, InterfacePreview, UiText};
pub use logic::{LogicReport, LogicSheet, LogicStats};
pub use motor::{CharacterMotor, MotorSettings, PhysicsPose};
pub use spawner::{PrefabCache, Spawned, Spawner};
pub use tags::Tagged;
pub use world::{
    Checkpoint, EnteredKillZone, KillZone, Layer, ReachedCheckpoint, RespawnPoint, Respawned,
};

/// Adds the systems of every native behavior. The editing world does not
/// have it: behaviors only run while the game runs.
pub struct BehaviorsPlugin;

impl Plugin for BehaviorsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            input::InputPlugin,
            motor::MotorPlugin,
            first_person::FirstPersonPlugin,
            cameras::CamerasPlugin,
            aim::AimPlugin,
            bindings::BindingsPlugin,
            gameplay::GameplayPlugin,
            follow::FollowPlugin,
            world::WorldPlugin,
            interface::InterfacePlugin,
            flow::GameFlowPlugin,
        ))
        // Bevy takes at most 15 plugins in one call.
        .add_plugins((
            activation::ActivationPlugin,
            spawner::SpawnerPlugin,
            animator::AnimatorPlugin,
            nav::NavPlugin,
            logic::LogicPlugin,
        ))
        .add_systems(Update, cameras::want_pointer);
    }
}

/// Values that only exist while the game runs, by object id then by
/// component name:
/// `{"<uuid>": {"Transform": {"position": [0, 1, 0]}, "Score": {"value": 3}}}`.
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
    if let Some(aim) = world_aim(object.get::<AimController>()) {
        components.insert("AimController".into(), aim);
    }
    if let Some(animator) = object.get::<Animator>() {
        components.insert(
            "Animator".into(),
            json!({"playing": animator.playing().map_or("-", |clip| clip.label())}),
        );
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
