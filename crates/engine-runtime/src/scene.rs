//! Turns a scene file into ECS entities.
//!
//! Files hold UUIDs; entities only exist in memory. [`ObjectIndex`] maps one
//! to the other and forgets an object as soon as its entity is despawned.

use std::collections::HashMap;
use std::path::PathBuf;

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use engine_core::components::ComponentData as _;
use engine_core::components::{
    AimControllerData, AnimatorData, BindingsData, BodyKind, CameraData, CharacterMotorData,
    CheckpointData, ColliderData, ColliderShape, CrosshairData, DirectionalLightData,
    FirstPersonCameraData, FirstPersonControllerData, FollowTargetData, GameFlowData,
    InteractableData, KillZoneData, MeshRendererData, MeshSource, PlayerInputData, PrimitiveShape,
    RigidBodyData, ScoreData, SpawnerData, ThirdPersonCameraData, TimerData, TopDownCameraData,
    TransformData, UiTextData,
};
use engine_core::scene::describe;

use crate::behaviors::motor::{MotorSettings, controller_bundle};
use crate::behaviors::world::trigger_bundle;
use crate::behaviors::{
    AimController, Animator, Bindings, CharacterMotor, Checkpoint, Crosshair, FirstPersonCamera,
    FollowTarget, GameFlow, GameTimer, Interactable, KillZone, Layer, PlayerInput, RespawnPoint,
    Score, Spawner, ThirdPersonCamera, TopDownCamera, UiText,
};
use engine_core::assets::{AssetRef, AssetRegistry, Unresolved};
use engine_core::{ProjectFile, SceneFile, Uuid, io};

/// Stable id of a scene object, the same as in the scene file.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObjectId(pub Uuid);

/// UUID to entity lookup for the objects currently in the world.
#[derive(Resource, Debug, Default)]
pub struct ObjectIndex {
    by_id: HashMap<Uuid, Entity>,
}

impl ObjectIndex {
    pub fn get(&self, id: Uuid) -> Option<Entity> {
        self.by_id.get(&id).copied()
    }

    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }
}

/// Absolute path of the open project.
#[derive(Resource, Debug, Clone)]
pub struct ProjectRoot(pub PathBuf);

/// The identities of the project's assets (ADR 0007), read from their
/// sidecars when the scene plugin is built. The game only reads it.
#[derive(Resource, Debug, Clone, Default, Deref, DerefMut)]
pub struct ProjectAssets(pub AssetRegistry);

/// The path under `assets` an asset reference leads to. A plain path is
/// used as it is: loading reports a missing file. An identifier goes
/// through the project's assets.
pub fn asset_path(world: &World, reference: &AssetRef) -> Result<String, Unresolved> {
    match reference {
        AssetRef::Path(path) if !path.is_empty() => Ok(path.clone()),
        _ => match world.get_resource::<ProjectAssets>() {
            Some(assets) => assets.resolve(reference),
            None => Err(Unresolved::UnknownId {
                id: reference.id().unwrap_or_default(),
                shown: reference.shown_path().to_owned(),
            }),
        },
    }
}

/// Result of loading the main scene at startup.
#[derive(Resource, Debug, Clone, PartialEq)]
pub enum SceneState {
    Loaded { name: String, objects: usize },
    Failed(String),
}

/// The scene as it was loaded from disk, kept next to the entities made
/// from it. It holds what the ECS does not: unknown components, file order,
/// the scene id. The editor takes it over to edit and save the scene.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct SceneDocument {
    pub project: ProjectFile,
    pub scene: SceneFile,
}

/// Loads a scene at startup: the main scene of the project, read from disk,
/// or a scene given in memory.
pub struct ScenePlugin {
    pub project_root: PathBuf,
    /// A scene to use instead of the one on disk. The editor gives the scene
    /// being edited, saved or not, to the world it creates for Play.
    pub scene: Option<SceneDocument>,
}

impl ScenePlugin {
    /// Loads the main scene named by `project.json`.
    pub fn from_disk(project_root: PathBuf) -> Self {
        Self {
            project_root,
            scene: None,
        }
    }
}

/// The scene handed to [`ScenePlugin`], taken by the loading system.
#[derive(Resource)]
struct PendingScene(Option<SceneDocument>);

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        let assets = AssetRegistry::scan(&self.project_root);
        for problem in assets.problems() {
            warn!("assets: {problem}");
        }
        app.insert_resource(ProjectRoot(self.project_root.clone()))
            .insert_resource(ProjectAssets(assets))
            .insert_resource(PendingScene(self.scene.clone()))
            .init_resource::<ObjectIndex>()
            .add_observer(forget_removed_object)
            .add_systems(Startup, load_main_scene);
    }
}

fn forget_removed_object(
    removed: On<Remove<ObjectId>>,
    ids: Query<&ObjectId>,
    mut index: ResMut<ObjectIndex>,
) {
    if let Ok(id) = ids.get(removed.entity)
        && index.by_id.get(&id.0) == Some(&removed.entity)
    {
        index.by_id.remove(&id.0);
    }
}

fn load_main_scene(world: &mut World) {
    let root = world.resource::<ProjectRoot>().0.clone();
    let given = world
        .remove_resource::<PendingScene>()
        .and_then(|pending| pending.0);
    let loaded = match given {
        // Validated again: a scene must never reach the world unchecked.
        Some(document) => document
            .scene
            .validate()
            .map(|()| (document.project, document.scene))
            .map_err(|errors| describe(&errors)),
        None => ProjectFile::load(&root).and_then(|project| {
            io::load_scene(&project.main_scene_path(&root))
                .map(|scene| (project, scene))
                .map_err(|errors| describe(&errors))
        }),
    };
    let state = match loaded {
        Ok((project, scene)) => {
            let entities = spawn_scene(world, &scene);
            info!("scene {} loaded: {} objects", scene.name, entities.len());
            let state = SceneState::Loaded {
                name: scene.name.clone(),
                objects: entities.len(),
            };
            world.insert_resource(SceneDocument { project, scene });
            state
        }
        Err(message) => {
            error!("cannot load the main scene:\n{message}");
            SceneState::Failed(message)
        }
    };
    world.insert_resource(state);
}

/// Mesh and material handles shared by the objects of one spawn call.
#[derive(Default)]
struct RenderCache {
    meshes: HashMap<PrimitiveShape, Handle<Mesh>>,
    materials: HashMap<[u32; 4], Handle<StandardMaterial>>,
}

/// Spawns every object of a validated scene and returns the entities in file order.
///
/// Render components are skipped when the world has no mesh or material
/// storage (headless tests); physics components are always added.
pub fn spawn_scene(world: &mut World, scene: &SceneFile) -> Vec<Entity> {
    world.init_resource::<ObjectIndex>();
    let mut cache = RenderCache::default();
    let mut entities = Vec::with_capacity(scene.objects.len());

    for object in &scene.objects {
        let transform = object.component::<TransformData>().unwrap_or_default();
        let visibility = if object.active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let entity = world
            .spawn((
                ObjectId(object.id),
                Name::new(object.name.clone()),
                to_transform(&transform),
                visibility,
            ))
            .id();
        world
            .resource_mut::<ObjectIndex>()
            .by_id
            .insert(object.id, entity);
        entities.push(entity);
    }

    let logic_problems = engine_core::logic::problems(scene);

    // Parents are linked in file order so that siblings keep a stable order.
    for (object, &entity) in scene.objects.iter().zip(&entities) {
        if let Some(parent) = object.parent
            && let Some(parent) = world.resource::<ObjectIndex>().get(parent)
        {
            world.entity_mut(entity).insert(ChildOf(parent));
        }
    }

    for (object, &entity) in scene.objects.iter().zip(&entities) {
        let active = scene.is_active_in_hierarchy(object.id);

        if let Some(renderer) = object.component::<MeshRendererData>() {
            add_mesh_renderer(world, &mut cache, entity, &renderer);
        }
        if let Some(camera) = object.component::<CameraData>() {
            let mut entity = world.entity_mut(entity);
            entity.insert((
                Camera3d::default(),
                Projection::Perspective(PerspectiveProjection {
                    fov: camera.fov_y,
                    near: camera.near,
                    far: camera.far,
                    ..default()
                }),
            ));
            // `Camera3d` brings its own `Camera`. Change it in place: replacing the
            // component drops what other plugins attached to this camera.
            if !active && let Some(mut camera) = entity.get_mut::<Camera>() {
                camera.is_active = false;
            }
        }
        if let Some(light) = object.component::<DirectionalLightData>() {
            let [r, g, b] = light.color;
            world.entity_mut(entity).insert(DirectionalLight {
                color: Color::srgb(r, g, b),
                illuminance: light.illuminance,
                shadow_maps_enabled: light.shadows,
                ..default()
            });
        }
        if let Some(collider) = object.component::<ColliderData>() {
            let mut entity = world.entity_mut(entity);
            entity.insert((to_collider(collider.shape), Layer(collider.layer)));
            if collider.sensor {
                entity.insert(Sensor);
            }
            if !active {
                entity.insert(ColliderDisabled);
            }
        }
        // Behaviors: switched off, they are simply not there while the game runs.
        // The motor owns the body of its object: a Rigid Body next to it is ignored.
        let controller = object.enabled_component::<FirstPersonControllerData>();
        let motor = object
            .enabled_component::<CharacterMotorData>()
            .filter(|_| controller.is_none());
        let start = to_transform(&transform_of(object));
        if let Some(controller) = &controller {
            // One component for the whole character: its capsule, its motor,
            // the player's keys and the camera it is given.
            let shape = ColliderShape::Capsule {
                radius: controller.collision.radius,
                height: controller.collision.height,
            };
            let mut player = world.entity_mut(entity);
            player.insert((
                to_collider(shape),
                // The player's own character.
                Layer(engine_core::components::CollisionLayer::Player),
                CharacterMotor::new(
                    MotorSettings::from(controller),
                    FirstPersonControllerData::NAME,
                ),
                controller_bundle(
                    controller.collision.step_height,
                    controller.collision.slope_limit,
                ),
                RespawnPoint {
                    position: start.translation,
                    rotation: start.rotation,
                },
                PlayerInput,
            ));
            if !active {
                player.insert((RigidBodyDisabled, ColliderDisabled));
            }
            let camera = controller
                .camera
                .and_then(|id| world.resource::<ObjectIndex>().get(id));
            if let Some(camera) = camera {
                let yaw = start.rotation.to_euler(EulerRot::YXZ).0;
                world
                    .entity_mut(camera)
                    .insert(FirstPersonCamera::of_controller(controller, entity, yaw));
            }
        }
        if let Some(motor) = &motor {
            // Followed objects are found before the object is borrowed.
            let follow = object.enabled_component::<FollowTargetData>().map(|data| {
                let target = data
                    .target
                    .and_then(|id| world.resource::<ObjectIndex>().get(id));
                FollowTarget::new(&data, target)
            });
            let mut entity = world.entity_mut(entity);
            entity.insert((
                CharacterMotor::new(MotorSettings::from(motor), CharacterMotorData::NAME),
                controller_bundle(motor.step_height, motor.slope_limit),
                // Until a checkpoint is reached, it comes back where the scene puts it.
                RespawnPoint {
                    position: start.translation,
                    rotation: start.rotation,
                },
            ));
            if object.enabled_component::<PlayerInputData>().is_some() {
                entity.insert(PlayerInput);
            } else if let Some(follow) = follow {
                entity.insert(follow);
            }
            if !active {
                entity.insert(RigidBodyDisabled);
            }
        }
        // Zones and checkpoints are triggers, whatever their collider says.
        if object.has::<ColliderData>() {
            if let Some(zone) = object.enabled_component::<KillZoneData>() {
                world
                    .entity_mut(entity)
                    .insert((KillZone::new(&zone), trigger_bundle()));
            } else if let Some(checkpoint) = object.enabled_component::<CheckpointData>() {
                world.entity_mut(entity).insert((
                    Checkpoint {
                        affects: checkpoint.affects,
                    },
                    trigger_bundle(),
                ));
            }
        }
        if let Some(item) = object.enabled_component::<InteractableData>() {
            let mut entity = world.entity_mut(entity);
            entity.insert(Interactable::new(&item));
            // Walked into: its collider is a trigger, like a zone.
            if item.mode == engine_core::components::InteractMode::Trigger
                && object.has::<ColliderData>()
            {
                entity.insert(trigger_bundle());
            }
        }
        if let Some(view) = object.enabled_component::<FirstPersonCameraData>() {
            // The eye height is measured from the feet of the target: half
            // the height of its collider under its origin.
            let target = view.target.and_then(|id| scene.object(id));
            let feet = target
                .and_then(|target| target.component::<ColliderData>())
                .map_or(0.0, |collider| half_height(collider.shape));
            let yaw = target
                .and_then(|target| target.component::<TransformData>())
                .map_or(0.0, |transform| {
                    Quat::from_array(transform.rotation)
                        .normalize()
                        .to_euler(EulerRot::YXZ)
                        .0
                });
            let target = view
                .target
                .and_then(|id| world.resource::<ObjectIndex>().get(id));
            world
                .entity_mut(entity)
                .insert(FirstPersonCamera::new(&view, target, feet, yaw));
        }
        // The way an object faces at the start, as a turn around Y.
        let yaw_of = |id: Option<engine_core::Uuid>| {
            id.and_then(|id| scene.object(id))
                .and_then(|target| target.component::<TransformData>())
                .map_or(0.0, |transform| {
                    Quat::from_array(transform.rotation)
                        .normalize()
                        .to_euler(EulerRot::YXZ)
                        .0
                })
        };
        if let Some(view) = object.enabled_component::<ThirdPersonCameraData>() {
            // The height is measured from the feet of the target: half the
            // height of its collider under its origin.
            let feet = view
                .target
                .and_then(|id| scene.object(id))
                .and_then(|target| target.component::<ColliderData>())
                .map_or(0.0, |collider| half_height(collider.shape));
            let target = view
                .target
                .and_then(|id| world.resource::<ObjectIndex>().get(id));
            world.entity_mut(entity).insert(ThirdPersonCamera::new(
                &view,
                target,
                feet,
                yaw_of(view.target),
            ));
        }
        if let Some(view) = object.enabled_component::<TopDownCameraData>() {
            let target = view
                .target
                .and_then(|id| world.resource::<ObjectIndex>().get(id));
            let mut camera = world.entity_mut(entity);
            camera.insert(TopDownCamera::new(&view, target));
            if view.orthographic {
                // The view shows `height` meters from top to bottom.
                camera.insert(Projection::Orthographic(OrthographicProjection {
                    scaling_mode: bevy::camera::ScalingMode::FixedVertical {
                        viewport_height: view.height,
                    },
                    ..OrthographicProjection::default_3d()
                }));
            }
        }
        if let Some(score) = object.enabled_component::<ScoreData>() {
            world.entity_mut(entity).insert(Score::new(&score));
        }
        if let Some(timer) = object.enabled_component::<TimerData>() {
            world.entity_mut(entity).insert(GameTimer::new(&timer));
        }
        if let Some(spawner) = object.enabled_component::<SpawnerData>() {
            // Seeded by the object: the same scene places copies the same way.
            let seed = object.id.as_u64_pair().0 ^ object.id.as_u64_pair().1;
            world
                .entity_mut(entity)
                .insert(Spawner::new(&spawner, seed));
        }
        if let Some(animator) = object.enabled_component::<AnimatorData>() {
            let model = object
                .component::<MeshRendererData>()
                .and_then(|renderer| match renderer.mesh {
                    MeshSource::Model(reference) => asset_path(world, &reference).ok(),
                    MeshSource::Primitive(_) => None,
                });
            world
                .entity_mut(entity)
                .insert(Animator::new(&animator, model));
        }
        if object.enabled_component::<GameFlowData>().is_some() {
            world.entity_mut(entity).insert(GameFlow);
        }
        // The interface draws outside the object's hierarchy: an inactive
        // object must not get one at all.
        if active && let Some(text) = object.enabled_component::<UiTextData>() {
            world.entity_mut(entity).insert(UiText::new(&text));
        }
        if active && let Some(crosshair) = object.enabled_component::<CrosshairData>() {
            world.entity_mut(entity).insert(Crosshair::new(&crosshair));
        }
        // Switched off, tags are not there while the game runs.
        if let Some(tags) = object
            .components
            .get(engine_core::tags::TAGS_COMPONENT)
            .filter(|tags| engine_core::components::is_enabled(tags))
        {
            crate::behaviors::tags::insert_tags(world, entity, tags);
        }
        if let Some(sheet) = object.components.get(engine_core::logic::LOGIC_COMPONENT) {
            let index = world.resource::<ObjectIndex>().by_id.clone();
            crate::behaviors::logic::insert_sheet(
                world,
                entity,
                object,
                sheet,
                &logic_problems,
                |id| index.get(&id).copied(),
            );
        }
        if let Some(links) = object.component::<BindingsData>() {
            let index = world.resource::<ObjectIndex>();
            let links = Bindings::new(&links, |id| index.get(id));
            world.entity_mut(entity).insert(links);
        }
        if let Some(aim) = object.enabled_component::<AimControllerData>() {
            world
                .entity_mut(entity)
                .insert(AimController::new(&aim, yaw_of(Some(object.id))));
        }
        if motor.is_none()
            && controller.is_none()
            && let Some(body) = object.component::<RigidBodyData>()
        {
            let mut entity = world.entity_mut(entity);
            entity.insert((
                match body.kind {
                    BodyKind::Static => RigidBody::Fixed,
                    BodyKind::Dynamic => RigidBody::Dynamic,
                    BodyKind::Kinematic => RigidBody::KinematicPositionBased,
                },
                Velocity::zero(),
            ));
            if !active {
                entity.insert(RigidBodyDisabled);
            }
        }
    }

    entities
}

/// Replaces every scene object of the world by the objects of `scene`.
/// Used by the editor after a change of the document.
pub fn respawn_scene(world: &mut World, scene: &SceneFile) -> Vec<Entity> {
    let existing: Vec<Entity> = world
        .query_filtered::<Entity, With<ObjectId>>()
        .iter(world)
        .collect();
    for entity in existing {
        // A parent takes its children with it: some are already gone.
        if let Ok(entity) = world.get_entity_mut(entity) {
            entity.despawn();
        }
    }
    spawn_scene(world, scene)
}

/// Local transform of an object as Bevy sees it.
pub fn to_transform(data: &TransformData) -> Transform {
    Transform {
        translation: Vec3::from_array(data.position),
        rotation: Quat::from_array(data.rotation).normalize(),
        scale: Vec3::from_array(data.scale),
    }
}

fn transform_of(object: &engine_core::SceneObject) -> TransformData {
    object.component::<TransformData>().unwrap_or_default()
}

/// Half the height of a collider shape along Y.
fn half_height(shape: ColliderShape) -> f32 {
    match shape {
        ColliderShape::Box { size } => size[1] / 2.0,
        ColliderShape::Sphere { radius } => radius,
        ColliderShape::Capsule { height, .. } => height / 2.0,
    }
}

/// Rapier takes half extents; scene files store full sizes.
fn to_collider(shape: ColliderShape) -> Collider {
    match shape {
        ColliderShape::Box { size: [x, y, z] } => Collider::cuboid(x / 2.0, y / 2.0, z / 2.0),
        ColliderShape::Sphere { radius } => Collider::ball(radius),
        ColliderShape::Capsule { radius, height } => {
            // `capsule_y` takes half the distance between the two cap centers.
            Collider::capsule_y((height / 2.0 - radius).max(0.0), radius)
        }
    }
}

fn add_mesh_renderer(
    world: &mut World,
    cache: &mut RenderCache,
    entity: Entity,
    renderer: &MeshRendererData,
) {
    match &renderer.mesh {
        MeshSource::Model(reference) => {
            let path = match asset_path(world, reference) {
                Ok(path) => path,
                Err(why) => {
                    error!("model {reference}: {why}");
                    return;
                }
            };
            let Some(asset_server) = world.get_resource::<AssetServer>() else {
                return;
            };
            let handle = asset_server.load(GltfAssetLabel::Scene(0).from_asset(path));
            world.entity_mut(entity).insert(WorldAssetRoot(handle));
        }
        MeshSource::Primitive(shape) => {
            let mesh = match cache.meshes.get(shape) {
                Some(handle) => handle.clone(),
                None => {
                    let Some(mut meshes) = world.get_resource_mut::<Assets<Mesh>>() else {
                        return;
                    };
                    let handle = meshes.add(primitive_mesh(*shape));
                    cache.meshes.insert(*shape, handle.clone());
                    handle
                }
            };
            let key = renderer.color.map(f32::to_bits);
            let material = match cache.materials.get(&key) {
                Some(handle) => handle.clone(),
                None => {
                    let Some(mut materials) = world.get_resource_mut::<Assets<StandardMaterial>>()
                    else {
                        return;
                    };
                    let [r, g, b, a] = renderer.color;
                    let handle = materials.add(StandardMaterial {
                        base_color: Color::srgba(r, g, b, a),
                        alpha_mode: if a < 1.0 {
                            AlphaMode::Blend
                        } else {
                            AlphaMode::Opaque
                        },
                        ..default()
                    });
                    cache.materials.insert(key, handle.clone());
                    handle
                }
            };
            world
                .entity_mut(entity)
                .insert((Mesh3d(mesh), MeshMaterial3d(material)));
        }
    }
}

fn primitive_mesh(shape: PrimitiveShape) -> Mesh {
    match shape {
        PrimitiveShape::Cube => Cuboid::new(1.0, 1.0, 1.0).into(),
        PrimitiveShape::Sphere => Sphere::new(0.5).into(),
        PrimitiveShape::Plane => Plane3d::default().mesh().size(1.0, 1.0).into(),
        PrimitiveShape::Capsule => Capsule3d::new(0.25, 0.5).into(),
        PrimitiveShape::Cylinder => Cylinder::new(0.5, 1.0).into(),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;
    use crate::simulation::{FIXED_HZ, SimulationPlugin};

    const SCENE: &str = r#"{
      "schemaVersion": 1, "id": "scene-test", "name": "Test",
      "objects": [
        {"id": "00000000-0000-4000-8000-000000000001", "name": "Ground", "parent": null, "active": true,
         "components": {
           "Transform": {"position": [0, -0.1, 0], "scale": [20, 0.2, 20]},
           "Collider": {"shape": {"box": {"size": [1, 1, 1]}}}
         }},
        {"id": "00000000-0000-4000-8000-000000000002", "name": "Cube", "parent": null, "active": true,
         "components": {
           "Transform": {"position": [0, 4, 0]},
           "Collider": {"shape": {"box": {"size": [1, 1, 1]}}},
           "RigidBody": {"type": "dynamic"}
         }},
        {"id": "00000000-0000-4000-8000-000000000003", "name": "Folder", "parent": null, "active": false,
         "components": {"Transform": {"position": [5, 0, 0]}}},
        {"id": "00000000-0000-4000-8000-000000000004", "name": "Frozen",
         "parent": "00000000-0000-4000-8000-000000000003", "active": true,
         "components": {
           "Transform": {"position": [0, 3, 0]},
           "Collider": {"shape": {"sphere": {"radius": 0.5}}},
           "RigidBody": {"type": "dynamic"},
           "FutureThing": {"anything": true}
         }}
      ]
    }"#;

    fn id(last: u128) -> Uuid {
        Uuid::from_u128(0x00000000_0000_4000_8000_000000000000 + last)
    }

    fn app_with_scene() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
                1.0 / FIXED_HZ,
            )))
            .init_resource::<ObjectIndex>()
            .add_observer(forget_removed_object);
        let scene = SceneFile::from_json(SCENE).expect("valid scene");
        spawn_scene(app.world_mut(), &scene);
        app
    }

    #[test]
    fn a_scene_with_rules_opens_in_a_world_without_the_game() {
        // The editor's world has no behaviors: a sheet must not need them.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin))
            .init_resource::<ObjectIndex>();
        let scene = SceneFile::from_json(
            r#"{"schemaVersion": 2, "id": "scene-rules", "name": "Rules", "objects": [
                {"id": "00000000-0000-4000-8000-000000000001", "name": "Door", "parent": null, "active": true,
                 "components": {"Transform": {}, "Tags": {"names": ["door"]},
                                "Logic": {"schemaVersion": 1, "rules": []}}}]}"#,
        )
        .unwrap();
        let entities = spawn_scene(app.world_mut(), &scene);
        app.update();
        assert!(
            app.world()
                .get::<crate::behaviors::LogicSheet>(entities[0])
                .is_some()
        );
        assert!(
            app.world()
                .get::<crate::behaviors::Tagged>(entities[0])
                .is_some_and(|tags| tags.has("door"))
        );
    }

    #[test]
    fn spawns_objects_with_ids_names_and_hierarchy() {
        let app = app_with_scene();
        let world = app.world();
        let index = world.resource::<ObjectIndex>();
        assert_eq!(index.len(), 4);

        let folder = index.get(id(3)).unwrap();
        let frozen = index.get(id(4)).unwrap();
        assert_eq!(world.get::<Name>(frozen).unwrap().as_str(), "Frozen");
        assert_eq!(world.get::<ChildOf>(frozen).unwrap().0, folder);
        assert_eq!(world.get::<ObjectId>(frozen).unwrap().0, id(4));
        assert_eq!(
            world
                .get::<Transform>(index.get(id(1)).unwrap())
                .unwrap()
                .scale,
            Vec3::new(20.0, 0.2, 20.0)
        );
    }

    #[test]
    fn index_forgets_despawned_objects() {
        let mut app = app_with_scene();
        let cube = app.world().resource::<ObjectIndex>().get(id(2)).unwrap();
        app.world_mut().despawn(cube);
        let index = app.world().resource::<ObjectIndex>();
        assert_eq!(index.get(id(2)), None);
        assert_eq!(index.len(), 3);
    }

    #[test]
    fn scene_physics_runs_and_inactive_branches_do_not_simulate() {
        let mut app = app_with_scene();
        for _ in 0..300 {
            app.update();
        }
        let world = app.world();
        let index = world.resource::<ObjectIndex>();

        // The ground collider is a 1 m box scaled to 20 x 0.2 x 20 m by its transform.
        let cube = world.get::<Transform>(index.get(id(2)).unwrap()).unwrap();
        assert!(
            (cube.translation.y - 0.5).abs() < 0.05,
            "cube should rest on the scaled ground, y = {}",
            cube.translation.y
        );

        // Active itself, but its parent is not: it must stay where the file put it.
        let frozen_entity = index.get(id(4)).unwrap();
        let frozen = world.get::<Transform>(frozen_entity).unwrap();
        assert_eq!(frozen.translation, Vec3::new(0.0, 3.0, 0.0));
        assert!(world.get::<RigidBodyDisabled>(frozen_entity).is_some());
        assert!(world.get::<ColliderDisabled>(frozen_entity).is_some());
    }

    #[test]
    fn respawn_replaces_the_objects_without_leaving_any_behind() {
        let mut app = app_with_scene();
        app.update();
        let count = |world: &mut World| world.query::<&ObjectId>().iter(world).count();
        let before = count(app.world_mut());

        let mut scene = SceneFile::from_json(SCENE).unwrap();
        scene.objects.retain(|object| object.id != id(2));
        for _ in 0..20 {
            respawn_scene(app.world_mut(), &scene);
        }
        assert_eq!(count(app.world_mut()), before - 1);
        let index = app.world().resource::<ObjectIndex>();
        assert_eq!(index.len(), before - 1);
        assert_eq!(index.get(id(2)), None);
        let ground = index.get(id(1)).unwrap();
        assert!(
            app.world().get::<ObjectId>(ground).is_some(),
            "the index points at live entities"
        );
    }
}
