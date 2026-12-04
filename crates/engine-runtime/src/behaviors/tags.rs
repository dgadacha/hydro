//! Tags of objects in a running world (ADR 0011): what a rule's action on a
//! tag reaches, in the order the objects were spawned.

use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::*;

/// The tags of an object, and when it was spawned among tagged objects.
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct Tagged {
    names: BTreeSet<String>,
    order: u64,
}

impl Tagged {
    pub fn has(&self, name: &str) -> bool {
        self.names.contains(name)
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.names.iter().map(String::as_str)
    }
}

/// Counts tagged objects as they spawn.
#[derive(Resource, Debug, Default)]
struct TagOrder(u64);

/// Gives `entity` the tags of its `Tags` component.
pub(crate) fn insert_tags(world: &mut World, entity: Entity, value: &serde_json::Value) {
    let names = engine_core::tags::tag_names(value);
    if names.is_empty() {
        return;
    }
    let order = {
        let mut counter = world.get_resource_or_init::<TagOrder>();
        counter.0 += 1;
        counter.0
    };
    world.entity_mut(entity).insert(Tagged { names, order });
}

/// The objects of each tag, in spawn order.
pub(crate) fn by_tag<'a>(
    tagged: impl Iterator<Item = (Entity, &'a Tagged)>,
) -> BTreeMap<String, Vec<Entity>> {
    let mut sorted: Vec<(u64, Entity, &Tagged)> = tagged
        .map(|(entity, tags)| (tags.order, entity, tags))
        .collect();
    sorted.sort_unstable_by_key(|&(order, entity, _)| (order, entity));
    let mut groups: BTreeMap<String, Vec<Entity>> = BTreeMap::new();
    for (_, entity, tags) in sorted {
        for name in tags.names() {
            groups.entry(name.to_owned()).or_default().push(entity);
        }
    }
    groups
}
