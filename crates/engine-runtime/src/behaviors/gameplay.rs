//! Small gameplay behaviors that links tie together: Score counts,
//! Collectible is picked up, Timer says when time is up.

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use engine_core::components::{
    Affects, CollectibleData, InteractMode, InteractableData, PurchasableData, ScoreData,
    TimerData, TimerMode,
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
#[derive(Component, Debug, Clone, PartialEq)]
pub struct Interactable {
    pub mode: InteractMode,
    pub range: f32,
    pub prompt: String,
    /// Off after its Disable action: not usable, no prompt.
    pub enabled: bool,
}

impl Interactable {
    pub fn new(data: &InteractableData) -> Self {
        Self {
            mode: data.mode,
            range: data.range,
            prompt: data.prompt.trim().to_owned(),
            enabled: true,
        }
    }
}

/// Runtime state of the `Purchasable` component.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Purchasable {
    pub price: i64,
    /// The object whose Score is spent.
    pub wallet: Option<Entity>,
    pub once: bool,
    bought: bool,
}

impl Purchasable {
    pub fn new(data: &PurchasableData, wallet: Option<Entity>) -> Self {
        Self {
            price: i64::from(data.price),
            wallet,
            once: data.once,
            bought: false,
        }
    }

    /// Bought at least once in this game.
    pub fn is_bought(&self) -> bool {
        self.bought
    }
}

/// The entities an Interactable is looked for among: where it is, what it
/// is, and whether its collider is switched off (a deactivated object).
pub(crate) type InteractableItem<'a> = (Entity, &'a GlobalTransform, &'a Interactable, bool);

/// True when `entity` or one of its parents is hidden: a deactivated object,
/// or one the scene made inactive.
pub(crate) fn is_hidden(entity: Entity, shown: &Query<(&Visibility, Option<&ChildOf>)>) -> bool {
    let mut current = Some(entity);
    while let Some(entity) = current {
        let Ok((visibility, parent)) = shown.get(entity) else {
            return false;
        };
        if *visibility == Visibility::Hidden {
            return true;
        }
        current = parent.map(ChildOf::parent);
    }
    false
}

/// What the interact key would use from `place`: the nearest Interactable
/// in Press mode within its own range, not hidden nor switched off.
pub(crate) fn usable_from<'a>(
    place: Vec3,
    interactables: impl Iterator<Item = InteractableItem<'a>>,
    hidden: impl Fn(Entity) -> bool,
) -> Option<(Entity, &'a Interactable)> {
    interactables
        .filter(|(entity, _, item, disabled)| {
            item.mode == InteractMode::Press && item.enabled && !disabled && !hidden(*entity)
        })
        .map(|(entity, at, item, ..)| (entity, item, at.translation().distance(place)))
        .filter(|(_, item, distance)| *distance <= item.range)
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(entity, item, _)| (entity, item))
}

pub struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (
                (run_score_actions, run_purchases).chain(),
                run_interactable_actions,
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

/// Buy: the price leaves the Wallet's Score and the purchase is announced,
/// in one step; without enough points, nothing is taken and the refusal is
/// announced. Requests are handled one after the other: two purchases in
/// the same step cannot spend the same points.
fn run_purchases(
    mut requests: MessageReader<ActionRequest>,
    mut purchasables: Query<&mut Purchasable>,
    mut scores: Query<&mut Score>,
    mut events: MessageWriter<BehaviorEvent>,
) {
    for request in requests.read() {
        if request.component != "Purchasable" || request.action != "buy" {
            continue;
        }
        let Ok(mut item) = purchasables.get_mut(request.target) else {
            continue;
        };
        if item.once && item.bought {
            continue;
        }
        let paid = item
            .wallet
            .and_then(|wallet| scores.get_mut(wallet).ok().map(|score| (wallet, score)))
            .filter(|(_, score)| score.value >= item.price)
            .map(|(wallet, mut score)| {
                let left = score.value - item.price;
                (wallet, score.set(left))
            });
        match paid {
            Some((wallet, changed)) => {
                item.bought = true;
                if changed {
                    events.write(BehaviorEvent {
                        source: wallet,
                        component: "Score",
                        event: "changed",
                    });
                }
                events.write(BehaviorEvent {
                    source: request.target,
                    component: "Purchasable",
                    event: "purchased",
                });
            }
            None => {
                if item.wallet.is_some_and(|wallet| !scores.contains(wallet)) {
                    warn!("Purchasable: its Wallet has no Score to spend");
                }
                events.write(BehaviorEvent {
                    source: request.target,
                    component: "Purchasable",
                    event: "refused",
                });
            }
        }
    }
}

/// Enable and Disable.
fn run_interactable_actions(
    mut requests: MessageReader<ActionRequest>,
    mut interactables: Query<&mut Interactable>,
) {
    for request in requests.read() {
        if request.component != "Interactable" {
            continue;
        }
        if let Ok(mut item) = interactables.get_mut(request.target) {
            match request.action.as_str() {
                "enable" => item.enabled = true,
                "disable" => item.enabled = false,
                _ => {}
            }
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
#[allow(clippy::type_complexity)]
fn press_interactables(
    mut players: Query<(&GlobalTransform, &mut MoveIntent), With<PlayerInput>>,
    interactables: Query<(
        Entity,
        &GlobalTransform,
        &Interactable,
        Has<ColliderDisabled>,
    )>,
    shown: Query<(&Visibility, Option<&ChildOf>)>,
    mut events: MessageWriter<BehaviorEvent>,
) {
    for (place, mut intent) in &mut players {
        if !std::mem::take(&mut intent.interact_pressed) {
            continue;
        }
        // A deactivated object (an opened door) cannot be used any more.
        let hidden = |entity| is_hidden(entity, &shown);
        if let Some((entity, _)) = usable_from(place.translation(), interactables.iter(), hidden) {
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
                    .is_ok_and(|item| item.mode == InteractMode::Trigger && item.enabled)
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
