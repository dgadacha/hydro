//! Small gameplay behaviors that links tie together: Score counts,
//! Collectible is picked up, Timer says when time is up.

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use engine_core::components::{
    Affects, CollectibleData, InteractMode, InteractableData, ScoreData, TimerData, TimerMode,
};

use super::bindings::{ActionRequest, BehaviorEvent};
use super::input::{MoveIntent, PlayerInput};
use super::motor::CharacterMotor;
use super::world::{Layer, concerns};

/// The furthest a score goes, either way.
pub const SCORE_LIMIT: i64 = 999_999_999;

/// Runtime state of the `Score` component.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Score {
    initial: i64,
    value: i64,
}

impl Score {
    pub fn new(data: &ScoreData) -> Self {
        let initial = i64::from(data.initial).clamp(-SCORE_LIMIT, SCORE_LIMIT);
        Self {
            initial,
            value: initial,
        }
    }

    pub fn value(&self) -> i64 {
        self.value
    }

    /// Sets the score, within its limits. Tells whether it changed.
    fn set(&mut self, value: i64) -> bool {
        let value = value.clamp(-SCORE_LIMIT, SCORE_LIMIT);
        let changed = value != self.value;
        self.value = value;
        changed
    }
}

/// Runtime state of the `Collectible` component.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Collectible {
    pub consume: bool,
    pub affects: Affects,
    collected: bool,
}

impl Collectible {
    pub fn new(data: &CollectibleData) -> Self {
        Self {
            consume: data.consume,
            affects: data.affects,
            collected: false,
        }
    }

    pub fn is_collected(&self) -> bool {
        self.collected
    }
}

/// Runtime state of the `Timer` component.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct GameTimer {
    pub duration: f32,
    pub mode: TimerMode,
    running: bool,
    elapsed: f32,
    finished: bool,
}

impl GameTimer {
    pub fn new(data: &TimerData) -> Self {
        Self {
            duration: data.duration,
            mode: data.mode,
            running: data.auto_start,
            elapsed: 0.0,
            finished: false,
        }
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// What a clock would show: the time left when counting down, the time
    /// gone by otherwise.
    pub fn time(&self) -> f32 {
        match self.mode {
            TimerMode::Countdown => (self.duration - self.elapsed).max(0.0),
            TimerMode::Elapsed => self.elapsed,
        }
    }
}

/// Runtime state of the `Interactable` component.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Interactable {
    pub mode: InteractMode,
    pub range: f32,
}

impl Interactable {
    pub fn new(data: &InteractableData) -> Self {
        Self {
            mode: data.mode,
            range: data.range,
        }
    }
}

pub struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (
                run_score_actions,
                run_timers,
                // After the physics step that detected the contact.
                collect.after(PhysicsSet::Writeback),
                press_interactables,
                walk_into_interactables.after(PhysicsSet::Writeback),
            ),
        );
    }
}

fn run_score_actions(
    mut requests: MessageReader<ActionRequest>,
    mut scores: Query<&mut Score>,
    mut events: MessageWriter<BehaviorEvent>,
) {
    for request in requests.read() {
        if request.component != "Score" {
            continue;
        }
        let Ok(mut score) = scores.get_mut(request.target) else {
            continue;
        };
        let changed = match request.action.as_str() {
            "add" => {
                let amount = request.number("amount").unwrap_or(0.0);
                // A score is a whole number: 2.6 adds 3.
                amount.is_finite() && {
                    let next = score.value.saturating_add(amount.round() as i64);
                    score.set(next)
                }
            }
            "reset" => {
                let initial = score.initial;
                score.set(initial)
            }
            _ => false,
        };
        if changed {
            events.write(BehaviorEvent {
                source: request.target,
                component: "Score",
                event: "changed",
            });
        }
    }
}

fn run_timers(
    time: Res<Time>,
    mut requests: MessageReader<ActionRequest>,
    mut timers: Query<(Entity, &mut GameTimer)>,
    mut events: MessageWriter<BehaviorEvent>,
) {
    for request in requests.read() {
        if request.component != "Timer" {
            continue;
        }
        let Ok((_, mut timer)) = timers.get_mut(request.target) else {
            continue;
        };
        match request.action.as_str() {
            // A finished timer needs a Reset before it runs again.
            "start" => timer.running = !timer.finished,
            "stop" => timer.running = false,
            "reset" => {
                timer.elapsed = 0.0;
                timer.finished = false;
                timer.running = false;
            }
            _ => {}
        }
    }
    let delta = time.delta_secs();
    for (entity, mut timer) in &mut timers {
        if !timer.running {
            continue;
        }
        timer.elapsed += delta;
        // One step of slack: 60 steps of 1/60 s must make a second.
        if timer.elapsed >= timer.duration - delta * 0.01 {
            timer.elapsed = timer.duration;
            timer.running = false;
            timer.finished = true;
            events.write(BehaviorEvent {
                source: entity,
                component: "Timer",
                event: "finished",
            });
        }
    }
}

/// A character touching a collectible collects it, once.
fn collect(
    mut commands: Commands,
    mut collisions: MessageReader<CollisionEvent>,
    mut collectibles: Query<&mut Collectible>,
    characters: Query<Option<&Layer>, With<CharacterMotor>>,
    mut events: MessageWriter<BehaviorEvent>,
) {
    for event in collisions.read() {
        let CollisionEvent::Started(a, b, _) = *event else {
            continue;
        };
        for (item, other) in [(a, b), (b, a)] {
            let Ok(layer) = characters.get(other) else {
                continue;
            };
            let Ok(mut collectible) = collectibles.get_mut(item) else {
                continue;
            };
            if collectible.collected || !concerns(collectible.affects, layer) {
                continue;
            }
            collectible.collected = true;
            events.write(BehaviorEvent {
                source: item,
                component: "Collectible",
                event: "collected",
            });
            if collectible.consume {
                // Gone from the game, but still an object: what points at it
                // keeps pointing at something.
                commands
                    .entity(item)
                    .insert((Visibility::Hidden, ColliderDisabled));
            }
        }
    }
}

/// The player pressed the interact key: the nearest thing within its own
/// range is used. One press uses one thing.
fn press_interactables(
    mut players: Query<(&GlobalTransform, &mut MoveIntent), With<PlayerInput>>,
    interactables: Query<(Entity, &GlobalTransform, &Interactable)>,
    mut events: MessageWriter<BehaviorEvent>,
) {
    for (place, mut intent) in &mut players {
        if !std::mem::take(&mut intent.interact_pressed) {
            continue;
        }
        let nearest = interactables
            .iter()
            .filter(|(_, _, item)| item.mode == InteractMode::Press)
            .map(|(entity, at, item)| {
                (
                    entity,
                    at.translation().distance(place.translation()),
                    item.range,
                )
            })
            .filter(|(_, distance, range)| distance <= range)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((entity, ..)) = nearest {
            events.write(BehaviorEvent {
                source: entity,
                component: "Interactable",
                event: "interacted",
            });
        }
    }
}

/// A character walked into an interactable in Trigger mode: every entry counts.
fn walk_into_interactables(
    mut collisions: MessageReader<CollisionEvent>,
    interactables: Query<&Interactable>,
    characters: Query<(), With<CharacterMotor>>,
    mut events: MessageWriter<BehaviorEvent>,
) {
    for event in collisions.read() {
        let CollisionEvent::Started(a, b, _) = *event else {
            continue;
        };
        for (item, other) in [(a, b), (b, a)] {
            if characters.contains(other)
                && interactables
                    .get(item)
                    .is_ok_and(|item| item.mode == InteractMode::Trigger)
            {
                events.write(BehaviorEvent {
                    source: item,
                    component: "Interactable",
                    event: "interacted",
                });
            }
        }
    }
}
