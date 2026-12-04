//! Spawner: creates copies of a prefab around its object when asked, by a
//! link (Spawn).
//!
//! A copy goes through the same path as the objects of the scene, so it
//! gets every behavior its prefab has. Its objects belong to the game like
//! any other: Restart takes them away with the rest.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::prelude::*;
use engine_core::components::{ComponentData as _, SpawnerData};
use engine_core::{PrefabFile, SceneFile};

use super::bindings::{ActionRequest, BehaviorEvent};
use crate::scene::{ProjectRoot, asset_path, spawn_scene};
use engine_core::assets::AssetRef;

/// Runtime state of the `Spawner` component.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct Spawner {
    prefab: AssetRef,
    radius: f32,
    /// Copies created since the game started.
    spawned: u32,
    /// Copies asked for and not created yet.
    pending: u32,
    /// State of the small random generator that places the copies: the same
    /// game gives the same places.
    seed: u64,
}

impl Spawner {
    pub fn new(data: &SpawnerData, seed: u64) -> Self {
        Self {
            prefab: data.prefab.clone(),
            radius: data.radius.max(0.0),
            spawned: 0,
            pending: 0,
            seed: seed | 1,
        }
    }

    /// A prefab is chosen.
    pub fn has_prefab(&self) -> bool {
        !self.prefab.is_empty()
    }

    /// Copies created since the game started.
    pub fn spawned(&self) -> u32 {
        self.spawned
    }

    /// Asks for `count` more copies, created at the next fixed step.
    pub fn request(&mut self, count: u32) {
        self.pending = self.pending.saturating_add(count);
    }

    /// A number from 0 to 1 (xorshift).
    fn next_unit(&mut self) -> f32 {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.seed = x;
        (x >> 40) as f32 / (1u64 << 24) as f32
    }

    /// A point of the disc of radius `radius`, evenly spread.
    fn offset(&mut self) -> Vec3 {
        let angle = self.next_unit() * std::f32::consts::TAU;
        let distance = self.radius * self.next_unit().sqrt();
        Vec3::new(angle.cos() * distance, 0.0, angle.sin() * distance)
    }
}

/// A copy just created by a spawner: the root of its objects.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spawned {
    pub spawner: Entity,
    pub root: Entity,
}

/// Prefabs read from the project, by path under `assets`. A prefab that
/// cannot be read is remembered too, and reported once.
#[derive(Resource, Debug, Default)]
pub struct PrefabCache {
    prefabs: HashMap<String, Option<Arc<PrefabFile>>>,
}

impl PrefabCache {
    /// Gives a prefab without reading a file: for tests and tools.
    pub fn insert(&mut self, path: impl Into<String>, prefab: PrefabFile) {
        self.prefabs.insert(path.into(), Some(Arc::new(prefab)));
    }

    fn get(&mut self, path: &str, root: Option<&ProjectRoot>) -> Option<Arc<PrefabFile>> {
        self.prefabs
            .entry(path.to_owned())
            .or_insert_with(|| {
                let file = root?.0.join("assets").join(path);
                let loaded = std::fs::read_to_string(&file)
                    .map_err(|error| error.to_string())
                    .and_then(|text| PrefabFile::from_json(&text));
                match loaded {
                    Ok(prefab) => Some(Arc::new(prefab)),
                    Err(error) => {
                        error!("prefab {path} cannot be used: {error}");
                        None
                    }
                }
            })
            .clone()
    }
}

pub struct SpawnerPlugin;

/// The systems that create the copies asked for during a fixed step.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct SpawnerSet;

impl Plugin for SpawnerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PrefabCache>()
            .add_message::<Spawned>()
            .add_systems(
                FixedUpdate,
                (run_spawner_actions, spawn_pending)
                    .chain()
                    .in_set(SpawnerSet),
            );
    }
}

fn run_spawner_actions(
    mut requests: MessageReader<ActionRequest>,
    mut spawners: Query<&mut Spawner>,
) {
    for request in requests.read() {
        if request.component != SpawnerData::NAME || request.action != "spawn" {
            continue;
        }
        let Ok(mut spawner) = spawners.get_mut(request.target) else {
            continue;
        };
        let count = request
            .parameters
            .get("count")
            .copied()
            .filter(|count| count.is_finite() && *count >= 1.0)
            .map_or(1, |count| count.round().min(1000.0) as u32);
        spawner.request(count);
    }
}

/// Creates the copies asked for, around each spawner.
fn spawn_pending(world: &mut World) {
    let mut asked: Vec<(Entity, AssetRef, u32)> = Vec::new();
    let mut spawners = world.query::<(Entity, &mut Spawner)>();
    for (entity, mut spawner) in spawners.iter_mut(world) {
        if spawner.pending > 0 {
            asked.push((entity, spawner.prefab.clone(), spawner.pending));
            spawner.pending = 0;
        }
    }
    for (entity, reference, count) in asked {
        let path = match asset_path(world, &reference) {
            Ok(path) => path,
            Err(why) => {
                error!("prefab {reference} cannot be used: {why}");
                continue;
            }
        };
        let root = world.get_resource::<ProjectRoot>().cloned();
        let Some(prefab) = world
            .resource_mut::<PrefabCache>()
            .get(&path, root.as_ref())
        else {
            continue;
        };
        let center = world
            .get::<GlobalTransform>(entity)
            .map_or(Vec3::ZERO, GlobalTransform::translation);
        for _ in 0..count {
            let Some(offset) = world
                .get_mut::<Spawner>(entity)
                .map(|mut spawner| spawner.offset())
            else {
                break;
            };
            let at = center + offset;
            let objects = prefab.instantiate(None, at.to_array());
            let scene = SceneFile {
                objects,
                ..SceneFile::new("Spawned")
            };
            let Some(&copy) = spawn_scene(world, &scene).first() else {
                continue;
            };
            if let Some(mut spawner) = world.get_mut::<Spawner>(entity) {
                spawner.spawned += 1;
            }
            world.write_message(Spawned {
                spawner: entity,
                root: copy,
            });
            world.write_message(BehaviorEvent {
                source: entity,
                component: SpawnerData::NAME,
                event: "spawned",
            });
        }
    }
}
