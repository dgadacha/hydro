//! Activate and Deactivate: what any object can be asked through a link,
//! on its Transform.
//!
//! A deactivated object is what an object inactive in the scene is when the
//! game starts: hidden, and its colliders and bodies, and those of
//! everything under it, switched off. It stays in the world, so that links
//! and references still find it. Its behaviors are not stopped.

use bevy::prelude::*;
use bevy_rapier3d::prelude::{ColliderDisabled, RigidBodyDisabled};
use engine_core::components::{ComponentData as _, TransformData};

use super::bindings::ActionRequest;
use crate::scene::{ObjectId, SceneDocument};

pub struct ActivationPlugin;

impl Plugin for ActivationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, run_activation_requests);
    }
}

fn run_activation_requests(
    mut requests: MessageReader<ActionRequest>,
    children: Query<&Children>,
    ids: Query<&ObjectId>,
    document: Option<Res<SceneDocument>>,
    mut commands: Commands,
) {
    for request in requests.read() {
        if request.component != TransformData::NAME {
            continue;
        }
        let active = match request.action.as_str() {
            "activate" => true,
            "deactivate" => false,
            _ => continue,
        };
        set_active(
            request.target,
            active,
            &children,
            &ids,
            document.as_deref(),
            &mut commands,
        );
    }
}

/// Shows or hides `root`, and switches the colliders and bodies of its
/// subtree on or off. Activating leaves alone what the scene itself made
/// inactive under it.
fn set_active(
    root: Entity,
    active: bool,
    children: &Query<&Children>,
    ids: &Query<&ObjectId>,
    document: Option<&SceneDocument>,
    commands: &mut Commands,
) {
    let Ok(mut entity) = commands.get_entity(root) else {
        return;
    };
    entity.insert(if active {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    let mut stack = vec![root];
    while let Some(entity) = stack.pop() {
        if active && entity != root && inactive_in_scene(entity, ids, document) {
            // Stays as the scene made it, with everything under it.
            continue;
        }
        if let Ok(mut commands) = commands.get_entity(entity) {
            if active {
                commands.remove::<(ColliderDisabled, RigidBodyDisabled)>();
            } else {
                commands.insert((ColliderDisabled, RigidBodyDisabled));
            }
        }
        if let Ok(list) = children.get(entity) {
            stack.extend(list.iter());
        }
    }
}

fn inactive_in_scene(
    entity: Entity,
    ids: &Query<&ObjectId>,
    document: Option<&SceneDocument>,
) -> bool {
    let (Ok(id), Some(document)) = (ids.get(entity), document) else {
        return false;
    };
    document
        .scene
        .object(id.0)
        .is_some_and(|object| !object.active)
}
