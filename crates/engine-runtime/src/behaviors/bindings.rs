//! Runs the links between behaviors: when one announces an event, the
//! actions linked to it are asked of their targets.
//!
//! Events are gathered at the end of a frame and their actions run at the
//! next physics step, so a link never changes the world while a system is
//! going through it, and a loop of links goes around once per step instead
//! of hanging the game.

use std::collections::BTreeMap;

use bevy::prelude::*;
use engine_core::bindings::BindingsData;

use super::world::{EnteredKillZone, ReachedCheckpoint};

/// A behavior announces something. `component` and `event` are the
/// identifiers of the catalog.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BehaviorEvent {
    pub source: Entity,
    pub component: &'static str,
    pub event: &'static str,
}

/// An action asked of a behavior of `target`, by a link.
#[derive(Message, Debug, Clone, PartialEq)]
pub struct ActionRequest {
    pub target: Entity,
    pub component: String,
    pub action: String,
    pub parameters: BTreeMap<String, f32>,
}

impl ActionRequest {
    /// True when this asks `action` of `component`.
    pub fn is(&self, component: &str, action: &str) -> bool {
        self.component == component && self.action == action
    }

    pub fn number(&self, name: &str) -> Option<f32> {
        self.parameters.get(name).copied()
    }
}

/// One link of an object, with its target found in the world.
#[derive(Debug, Clone, PartialEq)]
pub struct Link {
    pub component: String,
    pub event: String,
    /// `None` when the link has no target, or one that is not in the scene.
    pub target: Option<Entity>,
    pub target_component: String,
    pub action: String,
    pub parameters: BTreeMap<String, f32>,
}

/// The links of an object, in the order they run.
#[derive(Component, Debug, Clone, Default, PartialEq)]
pub struct Bindings(pub Vec<Link>);

impl Bindings {
    pub fn new(
        data: &BindingsData,
        mut find: impl FnMut(engine_core::Uuid) -> Option<Entity>,
    ) -> Self {
        Self(
            data.links
                .iter()
                .map(|link| Link {
                    component: link.component.clone(),
                    event: link.event.clone(),
                    target: link.target.and_then(&mut find),
                    target_component: link.target_component.clone(),
                    action: link.action.clone(),
                    parameters: link
                        .parameters
                        .iter()
                        .filter_map(|(name, value)| Some((name.clone(), value.as_f64()? as f32)))
                        .collect(),
                })
                .collect(),
        )
    }
}

/// The most actions links may ask in one frame. Beyond it they are dropped
/// and counted: a runaway cascade must not take the game down with it.
pub const MAX_ACTIONS_PER_FRAME: usize = 256;

/// What the links did since the game started.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BindingStats {
    /// Actions asked of a target.
    pub asked: u64,
    /// Actions dropped because a frame asked too many.
    pub dropped: u64,
    /// Links skipped because their target is not in the scene.
    pub skipped: u64,
}

/// Every event a behavior really announces, as (component, event). The
/// catalog must declare exactly these: a test compares the two.
pub const EVENTS: &[(&str, &str)] = &[
    ("KillZone", "entered"),
    ("Checkpoint", "reached"),
    ("Score", "changed"),
    ("Timer", "finished"),
    ("Interactable", "interacted"),
    ("Animator", "finished"),
    ("Spawner", "spawned"),
];

/// Every action a behavior really runs, as (component, action).
pub const ACTIONS: &[(&str, &str)] = &[
    ("Score", "add"),
    ("Score", "reset"),
    ("Timer", "start"),
    ("Timer", "stop"),
    ("Timer", "reset"),
    ("Animator", "attack"),
    ("Animator", "hit"),
    ("Animator", "die"),
    ("Interactable", "enable"),
    ("Interactable", "disable"),
    ("Spawner", "spawn"),
    ("Transform", "activate"),
    ("Transform", "deactivate"),
    ("GameFlow", "end"),
    ("GameFlow", "restart"),
    ("GameFlow", "pause"),
    ("GameFlow", "resume"),
    ("GameFlow", "setTimeScale"),
    ("UIText", "show"),
    ("UIText", "hide"),
];

pub struct BindingsPlugin;

impl Plugin for BindingsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<BehaviorEvent>()
            .add_message::<ActionRequest>()
            .init_resource::<BindingStats>()
            .add_systems(Last, (announce_built_ins, run_links).chain());
    }
}

/// The zones announce with their own typed messages: say the same thing in
/// the words of the catalog.
fn announce_built_ins(
    mut entered: MessageReader<EnteredKillZone>,
    mut reached: MessageReader<ReachedCheckpoint>,
    mut events: MessageWriter<BehaviorEvent>,
) {
    let mut say = |source, component, event| {
        events.write(BehaviorEvent {
            source,
            component,
            event,
        });
    };
    for message in entered.read() {
        say(message.zone, "KillZone", "entered");
    }
    for message in reached.read() {
        say(message.checkpoint, "Checkpoint", "reached");
    }
}

/// For each event of the frame, asks the actions linked to it, in the
/// order the events came and the links are stored.
pub(crate) fn run_links(
    mut events: MessageReader<BehaviorEvent>,
    bindings: Query<&Bindings>,
    mut requests: MessageWriter<ActionRequest>,
    mut stats: ResMut<BindingStats>,
    mut warned: Local<bool>,
) {
    let mut asked = 0;
    for event in events.read() {
        let Ok(links) = bindings.get(event.source) else {
            continue;
        };
        for link in &links.0 {
            if link.component != event.component || link.event != event.event {
                continue;
            }
            let Some(target) = link.target else {
                stats.skipped += 1;
                continue;
            };
            if asked == MAX_ACTIONS_PER_FRAME {
                stats.dropped += 1;
                if !*warned {
                    *warned = true;
                    warn!(
                        "links asked more than {MAX_ACTIONS_PER_FRAME} actions in one frame: the rest is dropped"
                    );
                }
                continue;
            }
            asked += 1;
            stats.asked += 1;
            requests.write(ActionRequest {
                target,
                component: link.target_component.clone(),
                action: link.action.clone(),
                parameters: link.parameters.clone(),
            });
        }
    }
}
