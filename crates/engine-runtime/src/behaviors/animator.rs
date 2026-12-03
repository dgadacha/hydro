//! Animator: plays the animations of the model of its object from the state
//! of the character it belongs to.
//!
//! The character is the nearest object, from this one up through its
//! parents, with a Character Motor (for the speed). Priorities: death
//! (asked by the Die action, and final), then a clip asked once (Attack,
//! Hit), then Run or Walk while it moves, then Idle.
//!
//! The model is drawn by the Mesh Renderer of the same object; Bevy loads
//! it on its own time. The Animator builds its animation graph once the
//! file is loaded, and gives it to the animation player of the model once
//! that player exists.

use std::time::Duration;

use bevy::animation::RepeatAnimation;
use bevy::gltf::Gltf;
use bevy::prelude::*;
use engine_core::components::{AnimatorData, ComponentData as _};

use super::bindings::{ActionRequest, BehaviorEvent};
use super::motor::CharacterMotor;

/// What the character is doing, for the Animator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Clip {
    Idle,
    Walk,
    Run,
    Attack,
    Hit,
    Death,
}

impl Clip {
    const ALL: [Clip; 6] = [
        Clip::Idle,
        Clip::Walk,
        Clip::Run,
        Clip::Attack,
        Clip::Hit,
        Clip::Death,
    ];

    fn name(self, data: &AnimatorData) -> &str {
        match self {
            Clip::Idle => &data.idle,
            Clip::Walk => &data.walk,
            Clip::Run => &data.run,
            Clip::Attack => &data.attack,
            Clip::Hit => &data.hit,
            Clip::Death => &data.death,
        }
    }

    /// Played once, not in a loop.
    fn once(self) -> bool {
        matches!(self, Clip::Attack | Clip::Hit | Clip::Death)
    }

    pub fn label(self) -> &'static str {
        match self {
            Clip::Idle => "Idle",
            Clip::Walk => "Walk",
            Clip::Run => "Run",
            Clip::Attack => "Attack",
            Clip::Hit => "Hit",
            Clip::Death => "Death",
        }
    }
}

/// The clip to play, and its speed. `asked` is a clip asked once that has
/// not finished; `has` says which clips are chosen.
pub fn choose(
    data: &AnimatorData,
    dead: bool,
    asked: Option<Clip>,
    speed: f32,
    has: impl Fn(Clip) -> bool,
) -> Option<(Clip, f32)> {
    if dead {
        return has(Clip::Death).then_some((Clip::Death, 1.0));
    }
    if let Some(clip) = asked.filter(|clip| has(*clip)) {
        return Some((clip, 1.0));
    }
    let moving = speed > 0.1;
    if moving && speed > data.run_speed && has(Clip::Run) {
        return Some((Clip::Run, (speed / data.run_speed).clamp(0.5, 2.0)));
    }
    if moving && has(Clip::Walk) {
        return Some((Clip::Walk, (speed / data.walk_speed).clamp(0.3, 3.0)));
    }
    has(Clip::Idle).then_some((Clip::Idle, 1.0))
}

/// Runtime state of the `Animator` component.
#[derive(Component, Debug, Clone)]
pub struct Animator {
    data: AnimatorData,
    /// The model of the Mesh Renderer, as a path under `assets`.
    model: Option<String>,
    gltf: Option<Handle<Gltf>>,
    graph: Option<Handle<AnimationGraph>>,
    nodes: Vec<(Clip, AnimationNodeIndex)>,
    /// The entity of the model that plays its animations.
    player: Option<Entity>,
    playing: Option<Clip>,
    asked: Option<Clip>,
    /// The Die action came: Death plays, and nothing after it.
    dying: bool,
    /// Death was played to its end: nothing more.
    finished_dying: bool,
}

impl Animator {
    pub fn new(data: &AnimatorData, model: Option<String>) -> Self {
        Self {
            data: data.clone(),
            model,
            gltf: None,
            graph: None,
            nodes: Vec::new(),
            player: None,
            playing: None,
            asked: None,
            dying: false,
            finished_dying: false,
        }
    }

    /// The clip playing now.
    pub fn playing(&self) -> Option<Clip> {
        self.playing
    }

    fn node(&self, clip: Clip) -> Option<AnimationNodeIndex> {
        self.nodes.iter().find(|(c, _)| *c == clip).map(|(_, n)| *n)
    }
}

pub struct AnimatorPlugin;

impl Plugin for AnimatorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, run_animator_actions)
            .add_systems(
                Update,
                (load_models, build_graphs, attach_players, play_clips).chain(),
            );
    }
}

fn run_animator_actions(
    mut requests: MessageReader<ActionRequest>,
    mut animators: Query<&mut Animator>,
) {
    for request in requests.read() {
        if request.component != AnimatorData::NAME {
            continue;
        }
        let Ok(mut animator) = animators.get_mut(request.target) else {
            continue;
        };
        match request.action.as_str() {
            "attack" => animator.asked = Some(Clip::Attack),
            "hit" => animator.asked = Some(Clip::Hit),
            "die" => animator.dying = true,
            _ => {}
        }
    }
}

/// Asks for the model file, to read its animations.
fn load_models(asset_server: Option<Res<AssetServer>>, mut animators: Query<&mut Animator>) {
    let Some(asset_server) = asset_server else {
        return;
    };
    for mut animator in &mut animators {
        if animator.gltf.is_none()
            && let Some(model) = animator.model.clone()
        {
            animator.gltf = Some(asset_server.load(model));
        }
    }
}

/// Once the file is loaded: one graph with the chosen clips.
fn build_graphs(
    gltfs: Option<Res<Assets<Gltf>>>,
    graphs: Option<ResMut<Assets<AnimationGraph>>>,
    mut animators: Query<&mut Animator>,
) {
    let (Some(gltfs), Some(mut graphs)) = (gltfs, graphs) else {
        return;
    };
    for mut animator in &mut animators {
        if animator.graph.is_some() {
            continue;
        }
        let Some(gltf) = animator.gltf.as_ref().and_then(|handle| gltfs.get(handle)) else {
            continue;
        };
        let mut graph = AnimationGraph::new();
        let mut nodes = Vec::new();
        for clip in Clip::ALL {
            let name = clip.name(&animator.data);
            if name.is_empty() {
                continue;
            }
            // A clip without a name in the file is "Animation<n>".
            let found = gltf.named_animations.get(name).cloned().or_else(|| {
                name.strip_prefix("Animation")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|n| gltf.animations.get(n).cloned())
            });
            match found {
                Some(handle) => nodes.push((clip, graph.add_clip(handle, 1.0, graph.root))),
                None => warn!(
                    "Animator: the model {} has no animation named {name}",
                    animator.model.as_deref().unwrap_or("")
                ),
            }
        }
        animator.nodes = nodes;
        animator.graph = Some(graphs.add(graph));
    }
}

/// Gives the graph to the animation player of the model, once the model is
/// in the world: the player is somewhere below the Animator's object.
fn attach_players(
    mut commands: Commands,
    mut animators: Query<(Entity, &mut Animator)>,
    players: Query<Entity, (With<AnimationPlayer>, Without<AnimationGraphHandle>)>,
    parents: Query<&ChildOf>,
) {
    for player in &players {
        let owner =
            std::iter::successors(Some(player), |e| parents.get(*e).ok().map(ChildOf::parent))
                .find(|e| animators.contains(*e));
        let Some(owner) = owner else {
            continue;
        };
        let Ok((_, mut animator)) = animators.get_mut(owner) else {
            continue;
        };
        let Some(graph) = animator.graph.clone() else {
            continue;
        };
        commands
            .entity(player)
            .insert((AnimationGraphHandle(graph), AnimationTransitions::new()));
        animator.player = Some(player);
    }
}

#[allow(clippy::type_complexity)]
fn play_clips(
    mut animators: Query<(Entity, &mut Animator)>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    parents: Query<&ChildOf>,
    motors: Query<&CharacterMotor>,
    mut events: MessageWriter<BehaviorEvent>,
) {
    for (entity, mut animator) in &mut animators {
        let Some(player_entity) = animator.player else {
            continue;
        };
        let Ok((mut player, mut transitions)) = players.get_mut(player_entity) else {
            continue;
        };
        if animator.finished_dying {
            continue;
        }
        let up =
            || std::iter::successors(Some(entity), |e| parents.get(*e).ok().map(ChildOf::parent));
        let speed = up()
            .find_map(|e| motors.get(e).ok())
            .map_or(0.0, CharacterMotor::ground_speed);
        let dead = animator.dying;

        // A clip played once that reached its end.
        if let Some(clip) = animator.playing.filter(|clip| clip.once())
            && let Some(node) = animator.node(clip)
            && player
                .animation(node)
                .is_none_or(|active| active.is_finished())
        {
            events.write(BehaviorEvent {
                source: entity,
                component: AnimatorData::NAME,
                event: "finished",
            });
            if clip == Clip::Death {
                animator.finished_dying = true;
                continue;
            }
            if animator.asked == Some(clip) {
                animator.asked = None;
            }
        }

        let has = |clip: Clip| animator.node(clip).is_some();
        let Some((clip, rate)) = choose(&animator.data, dead, animator.asked, speed, has) else {
            continue;
        };
        let Some(node) = animator.node(clip) else {
            continue;
        };
        if animator.playing != Some(clip) {
            let blend = Duration::from_secs_f32(animator.data.blend.max(0.0));
            let active = transitions.play(&mut player, node, blend);
            active.replay();
            if clip.once() {
                active.set_repeat(RepeatAnimation::Never);
            } else {
                active.repeat();
            }
            animator.playing = Some(clip);
        }
        if let Some(active) = player.animation_mut(node) {
            active.set_speed(rate);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> AnimatorData {
        AnimatorData {
            walk_speed: 1.5,
            run_speed: 4.0,
            ..AnimatorData::default()
        }
    }

    #[test]
    fn death_comes_first_then_a_clip_asked_then_moving_then_idle() {
        let all = |_: Clip| true;
        let d = data();
        assert_eq!(
            choose(&d, true, Some(Clip::Attack), 3.0, all),
            Some((Clip::Death, 1.0))
        );
        assert_eq!(
            choose(&d, false, Some(Clip::Attack), 3.0, all),
            Some((Clip::Attack, 1.0))
        );
        assert_eq!(choose(&d, false, None, 0.0, all), Some((Clip::Idle, 1.0)));
        assert_eq!(
            choose(&d, false, None, 0.05, all),
            Some((Clip::Idle, 1.0)),
            "too slow to walk"
        );
        // Walk at its own speed plays at 1; faster, faster.
        assert_eq!(choose(&d, false, None, 1.5, all), Some((Clip::Walk, 1.0)));
        assert_eq!(choose(&d, false, None, 3.0, all), Some((Clip::Walk, 2.0)));
        assert_eq!(choose(&d, false, None, 6.0, all), Some((Clip::Run, 1.5)));
    }

    #[test]
    fn a_clip_not_chosen_falls_back() {
        let d = data();
        let no_run = |clip: Clip| clip != Clip::Run;
        // Without Run, Walk plays faster; without Death, nothing new.
        assert_eq!(
            choose(&d, false, None, 6.0, no_run),
            Some((Clip::Walk, 3.0))
        );
        let only_idle = |clip: Clip| clip == Clip::Idle;
        assert_eq!(choose(&d, true, None, 0.0, only_idle), None);
        assert_eq!(
            choose(&d, false, Some(Clip::Attack), 0.0, only_idle),
            Some((Clip::Idle, 1.0)),
            "an attack without a clip changes nothing"
        );
    }
}
