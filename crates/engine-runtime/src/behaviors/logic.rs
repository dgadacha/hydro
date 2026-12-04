//! Runs the rules of logic sheets (ADR 0009).
//!
//! A sheet is compiled when its object is spawned: targets are found in
//! the world, and a rule with a problem is skipped whole. Events are taken
//! in `Last`, after the links: for each event, sheets in the order their
//! objects were spawned, then rules in their order, then actions in
//! theirs. Actions asked of behaviors become `ActionRequest`s, read at the
//! next physics step like those of links. A Wait keeps the rest of its rule
//! on the owner, counted in game time; a despawn drops it.

use std::collections::{BTreeMap, VecDeque};

use bevy::prelude::*;
use bevy_rapier3d::prelude::{
    Collider, ColliderDisabled, CollisionEvent, PhysicsSet, RigidBody, Sensor,
};
use engine_core::Uuid;
use engine_core::logic::{LogicProblem, Values};
use serde_json::Value;

use super::bindings::{ActionRequest, BehaviorEvent};

/// The most custom events rules may send in one frame. Beyond it the rest
/// is dropped and the rule that sent it reported: a loop of events must not
/// hang the game. Waits that end and events of behaviors are never dropped.
pub const MAX_CUSTOM_EVENTS_PER_FRAME: usize = 256;

/// Every operation the runtime runs. The registry of `engine-core` must
/// list exactly these: a test compares the two.
pub const HANDLED: &[&str] = &[
    "component.event",
    "event.received",
    "object.started",
    "trigger.entered",
    "trigger.exited",
    "input.pressed",
    "input.released",
    "compare",
    "all",
    "any",
    "not",
    "component.action",
    "variable.set",
    "variable.add",
    "event.send",
    "wait",
    "math.add",
    "math.subtract",
    "math.multiply",
    "math.divide",
];

/// What starts a rule.
#[derive(Debug, Clone, PartialEq)]
enum Trigger {
    Behavior {
        source: Entity,
        component: String,
        event: String,
    },
    Custom(String),
    Start,
    Touch {
        source: Entity,
        entered: bool,
        /// Only what is on this layer counts (ADR 0015).
        affects: engine_core::components::Affects,
        /// Only what has this tag counts.
        tag: Option<String>,
    },
    Key {
        action: &'static str,
        pressed: bool,
        during: KeyState,
    },
}

/// In which state of the game a key event fires (ADR 0013).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeyState {
    Running,
    Paused,
    Always,
}

/// Something entered or left a trigger that rules listen to (ADR 0010).
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct TriggerTouch {
    pub trigger: Entity,
    pub visitor: Entity,
    pub entered: bool,
    /// What the visitor was when it entered: its layer and its tags. An
    /// Exit says the same, even for a visitor destroyed inside (ADR 0015).
    pub visitor_is: Visitor,
}

/// The layer and the tags of what crosses a trigger, for the filters of
/// rules.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Visitor {
    pub layer: engine_core::components::CollisionLayer,
    pub tags: Vec<String>,
}

/// A sensor that a rule listens to: the physics engine reports what
/// crosses it.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TriggerSource;

/// Whom an action asks.
#[derive(Debug, Clone, PartialEq)]
enum Target {
    One(Entity),
    /// Every object of the tag when the action runs (ADR 0011).
    Tag(String),
}

#[derive(Debug, Clone, PartialEq)]
enum Step {
    Behavior {
        target: Target,
        component: String,
        action: String,
        parameters: BTreeMap<String, Value>,
    },
    Set {
        variable: Value,
        value: Value,
    },
    Add {
        variable: Value,
        value: Value,
    },
    Wait {
        seconds: Value,
        real: bool,
    },
    Send {
        target: Entity,
        event: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
struct Rule {
    id: Uuid,
    /// `Rule “Open”` or `Rule 2`, for reports.
    place: String,
    trigger: Trigger,
    condition: Option<Value>,
    steps: Vec<Step>,
    /// Runs at most once in this game (ADR 0015).
    once: bool,
    /// Its actions have started once.
    spent: bool,
}

/// The rest of a rule that waits.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Waiting {
    rule: usize,
    next: usize,
    left: f64,
    /// Counts real time, not game time (ADR 0014).
    real: bool,
}

/// The rules of an object, compiled, with its own variables.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct LogicSheet {
    /// Spawn order: sheets run in it.
    order: u64,
    entity: Entity,
    object: Uuid,
    name: String,
    rules: Vec<Rule>,
    values: Values,
    waiting: Vec<Waiting>,
    /// On Start has run.
    started: bool,
}

impl LogicSheet {
    /// The value of a variable, for tests and the inspector.
    pub fn value(&self, variable: Uuid) -> Option<&Value> {
        self.values.get(variable)
    }

    /// How many rules run (the others are skipped).
    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }

    /// How many rules wait.
    pub fn waiting(&self) -> usize {
        self.waiting.len()
    }
}

/// Gives each sheet its place in the order.
#[derive(Resource, Debug, Default)]
pub struct LogicOrder(u64);

/// What the rules did since the game started.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LogicStats {
    /// Rules started or resumed.
    pub runs: u64,
    /// Rules skipped at spawn because of a problem.
    pub skipped: u64,
    /// Events ignored because their rule was waiting.
    pub ignored: u64,
    /// Custom events dropped because a frame sent too many.
    pub cut: u64,
    /// Rules stopped by an error while they ran.
    pub errors: u64,
}

/// Something that went wrong with a rule, once per kind, with a count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogicReportEntry {
    pub object: Uuid,
    pub object_name: String,
    pub rule: Option<Uuid>,
    pub place: String,
    pub message: String,
    pub count: u64,
}

/// What went wrong with rules since the game started: what Studio's
/// console will show.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
pub struct LogicReport(pub Vec<LogicReportEntry>);

impl LogicReport {
    fn add(&mut self, object: Uuid, name: &str, rule: Option<Uuid>, place: &str, message: &str) {
        if let Some(entry) = self.0.iter_mut().find(|entry| {
            entry.object == object
                && entry.rule == rule
                && entry.place == place
                && entry.message == message
        }) {
            entry.count += 1;
            return;
        }
        warn!("Logic of “{name}”, {place}: {message}");
        self.0.push(LogicReportEntry {
            object,
            object_name: name.to_owned(),
            rule,
            place: place.to_owned(),
            message: message.to_owned(),
            count: 1,
        });
    }
}

pub struct LogicPlugin;

impl Plugin for LogicPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LogicOrder>()
            .init_resource::<LogicStats>()
            .init_resource::<LogicReport>()
            .init_resource::<TriggerContents>()
            .add_message::<TriggerTouch>()
            .add_systems(
                FixedUpdate,
                (count_waits, announce_touches.after(PhysicsSet::Writeback)),
            )
            .add_systems(Update, count_real_waits)
            .add_systems(Last, run_rules.after(super::bindings::run_links));
    }
}

/// Compiles the sheet of `object` and puts it on `entity`. `problems` are
/// those of the scene being spawned; `find` gives the entity of an object.
pub fn insert_sheet(
    world: &mut World,
    entity: Entity,
    object: &engine_core::SceneObject,
    sheet: &Value,
    problems: &[LogicProblem],
    find: impl Fn(Uuid) -> Option<Entity>,
) {
    // A world without the game's plugins (the editor's) still spawns sheets.
    world.init_resource::<LogicOrder>();
    world.init_resource::<LogicStats>();
    world.init_resource::<LogicReport>();
    let values = Values::new(sheet);
    let resolve = |reference: Option<&Value>| match reference.and_then(Value::as_str) {
        Some("self") => Some(entity),
        Some(text) => Uuid::parse_str(text).ok().and_then(&find),
        None => None,
    };
    let mut rules = Vec::new();
    let mut skipped = Vec::new();
    for (index, rule) in sheet
        .get("rules")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        let Some(id) = rule
            .get("id")
            .and_then(Value::as_str)
            .and_then(|id| Uuid::parse_str(id).ok())
        else {
            continue;
        };
        let place = rule
            .get("name")
            .and_then(Value::as_str)
            .filter(|name| !name.is_empty())
            .map_or(format!("Rule {}", index + 1), |name| {
                format!("Rule “{name}”")
            });
        if rule.get("enabled") == Some(&Value::Bool(false)) {
            continue;
        }
        let compiled = if problems
            .iter()
            .any(|p| p.object == object.id && p.rule == Some(id))
        {
            Err("It has a problem: it does not run until it is fixed.".to_owned())
        } else if !values.knows(rule) {
            Err("It uses a variable this version of Hydro cannot run.".to_owned())
        } else {
            compile(rule, id, place.clone(), &resolve)
        };
        match compiled {
            Ok(rule) => rules.push(rule),
            Err(message) => skipped.push((id, place, message)),
        }
    }
    let order = {
        let mut order = world.resource_mut::<LogicOrder>();
        order.0 += 1;
        order.0
    };
    world.resource_mut::<LogicStats>().skipped += skipped.len() as u64;
    let mut report = world.resource_mut::<LogicReport>();
    for (id, place, message) in &skipped {
        report.add(object.id, &object.name, Some(*id), place, message);
    }
    // The triggers its rules listen to report what crosses them.
    for rule in &rules {
        if let Trigger::Touch { source, .. } = rule.trigger
            && let Ok(mut source) = world.get_entity_mut(source)
        {
            source.insert((TriggerSource, super::world::trigger_bundle()));
        }
    }
    world.entity_mut(entity).insert(LogicSheet {
        order,
        entity,
        object: object.id,
        name: object.name.clone(),
        rules,
        values,
        waiting: Vec::new(),
        started: false,
    });
}

fn compile(
    rule: &Value,
    id: Uuid,
    place: String,
    resolve: &impl Fn(Option<&Value>) -> Option<Entity>,
) -> Result<Rule, String> {
    let missing = || "An object it names is not in the game.".to_owned();
    let text = |node: &Value, key: &str| {
        node.get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let when = &rule["when"];
    let trigger = match when.get("op").and_then(Value::as_str) {
        Some("component.event") => Trigger::Behavior {
            source: resolve(when.get("source")).ok_or_else(missing)?,
            component: text(when, "component"),
            event: text(when, "event"),
        },
        Some("event.received") => Trigger::Custom(text(when, "event")),
        Some("object.started") => Trigger::Start,
        Some(op @ ("trigger.entered" | "trigger.exited")) => Trigger::Touch {
            source: resolve(when.get("source")).ok_or_else(missing)?,
            entered: op == "trigger.entered",
            affects: match when.get("affects") {
                None => Default::default(),
                Some(affects) => serde_json::from_value(affects.clone())
                    .map_err(|_| "Its event cannot run.".to_owned())?,
            },
            tag: match when.get("tag") {
                None => None,
                Some(Value::String(tag)) if engine_core::tags::tag_problem(tag).is_none() => {
                    Some(tag.clone())
                }
                Some(_) => return Err("Its event cannot run.".into()),
            },
        },
        Some(op @ ("input.pressed" | "input.released")) => Trigger::Key {
            action: engine_core::logic::KEY_ACTIONS
                .iter()
                .map(|(id, _)| *id)
                .find(|id| when.get("action").and_then(Value::as_str) == Some(id))
                .ok_or("Its key action is not one the game knows.")?,
            pressed: op == "input.pressed",
            during: match when.get("while").and_then(Value::as_str) {
                None | Some("running") => KeyState::Running,
                Some("paused") => KeyState::Paused,
                Some("always") => KeyState::Always,
                Some(_) => return Err("Its event cannot run.".into()),
            },
        },
        _ => return Err("Its event cannot run.".into()),
    };
    let steps = rule
        .get("do")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|step| {
            Ok(match step.get("op").and_then(Value::as_str) {
                Some("component.action") => Step::Behavior {
                    target: match step
                        .get("target")
                        .and_then(|target| target.get("tag"))
                        .and_then(Value::as_str)
                    {
                        Some(tag) => Target::Tag(tag.to_owned()),
                        None => Target::One(resolve(step.get("target")).ok_or_else(missing)?),
                    },
                    component: text(step, "component"),
                    action: text(step, "action"),
                    parameters: step
                        .get("parameters")
                        .and_then(Value::as_object)
                        .map(|map| map.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
                        .unwrap_or_default(),
                },
                Some("variable.set") => Step::Set {
                    variable: step["variable"].clone(),
                    value: step["value"].clone(),
                },
                Some("variable.add") => Step::Add {
                    variable: step["variable"].clone(),
                    value: step["value"].clone(),
                },
                Some("wait") => Step::Wait {
                    seconds: step["seconds"].clone(),
                    real: match step.get("clock").and_then(Value::as_str) {
                        None | Some("game") => false,
                        Some("real") => true,
                        Some(_) => return Err("One of its actions cannot run.".to_owned()),
                    },
                },
                Some("event.send") => Step::Send {
                    target: resolve(step.get("target")).ok_or_else(missing)?,
                    event: text(step, "event"),
                },
                _ => return Err("One of its actions cannot run.".to_owned()),
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let once = match rule.get("once") {
        None => false,
        Some(Value::Bool(once)) => *once,
        Some(_) => return Err("Its Once is neither on nor off.".into()),
    };
    Ok(Rule {
        id,
        place,
        trigger,
        condition: rule.get("if").cloned(),
        steps,
        once,
        spent: false,
    })
}

/// Game-time Waits count at the physics step, as timers do.
fn count_waits(time: Res<Time>, sheets: Query<&mut LogicSheet>) {
    count_clock(false, f64::from(time.delta_secs()), sheets);
}

/// Real-time Waits count every frame, as real-time timers do (ADR 0014).
fn count_real_waits(
    real: Res<Time<bevy::time::Real>>,
    game: Res<Time<Virtual>>,
    sheets: Query<&mut LogicSheet>,
) {
    let delta = super::gameplay::real_frame_delta(&real, &game);
    count_clock(true, f64::from(delta), sheets);
}

fn count_clock(real: bool, delta: f64, mut sheets: Query<&mut LogicSheet>) {
    for mut sheet in &mut sheets {
        if !sheet.waiting.iter().any(|waiting| waiting.real == real) {
            continue;
        }
        for waiting in sheet.waiting.iter_mut().filter(|w| w.real == real) {
            waiting.left -= delta;
        }
    }
}

/// What is inside each trigger that rules listen to: an Exit only follows
/// an Enter.
#[derive(Resource, Debug, Default)]
pub struct TriggerContents(std::collections::HashMap<(Entity, Entity), Visitor>);

/// What a collider that crosses a trigger is: a sensor or not, its layer
/// and its tags.
type VisitorOf = (
    Has<Sensor>,
    Option<&'static super::world::Layer>,
    Option<&'static super::tags::Tagged>,
);

/// What enters or leaves the triggers rules listen to, after the physics
/// step that saw it. Only what moves enters: an object of a moving body
/// (character, dynamic or kinematic), not the floor a zone rests on, and
/// not another sensor. A trigger that was switched off or destroyed says
/// nothing more.
fn announce_touches(
    mut collisions: MessageReader<CollisionEvent>,
    sources: Query<Has<ColliderDisabled>, With<TriggerSource>>,
    visitors: Query<VisitorOf, With<Collider>>,
    bodies: Query<&RigidBody>,
    parents: Query<&ChildOf>,
    mut inside: ResMut<TriggerContents>,
    mut touches: MessageWriter<TriggerTouch>,
) {
    let moves = |mut entity: Entity| loop {
        if let Ok(body) = bodies.get(entity) {
            return *body != RigidBody::Fixed;
        }
        match parents.get(entity) {
            Ok(parent) => entity = parent.parent(),
            Err(_) => return false,
        }
    };
    for event in collisions.read() {
        match *event {
            CollisionEvent::Started(a, b, _) => {
                for (trigger, visitor) in [(a, b), (b, a)] {
                    let Ok((false, layer, tagged)) = visitors.get(visitor) else {
                        continue;
                    };
                    if sources.get(trigger) != Ok(false)
                        || !moves(visitor)
                        || inside.0.contains_key(&(trigger, visitor))
                    {
                        continue;
                    }
                    let visitor_is = Visitor {
                        layer: layer.map(|layer| layer.0).unwrap_or_default(),
                        tags: tagged
                            .map(|tagged| tagged.names().map(str::to_owned).collect())
                            .unwrap_or_default(),
                    };
                    inside.0.insert((trigger, visitor), visitor_is.clone());
                    touches.write(TriggerTouch {
                        trigger,
                        visitor,
                        entered: true,
                        visitor_is,
                    });
                }
            }
            CollisionEvent::Stopped(a, b, _) => {
                for (trigger, visitor) in [(a, b), (b, a)] {
                    // A visitor destroyed inside is gone from the world: it
                    // left.
                    if let Some(visitor_is) = inside.0.remove(&(trigger, visitor))
                        && sources.get(trigger) == Ok(false)
                    {
                        touches.write(TriggerTouch {
                            trigger,
                            visitor,
                            entered: false,
                            visitor_is,
                        });
                    }
                }
            }
        }
    }
}

/// A custom event sent by a rule, to run in this frame.
struct Sent {
    target: Entity,
    event: String,
    from: (Entity, usize),
}

/// What one frame of rules writes and counts.
struct Frame<'a, 'w> {
    requests: &'a mut MessageWriter<'w, ActionRequest>,
    stats: &'a mut LogicStats,
    report: &'a mut LogicReport,
    queue: VecDeque<Sent>,
    /// The objects of each tag, in spawn order.
    tags: BTreeMap<String, Vec<Entity>>,
    runs: usize,
    /// The rules already reported this frame as cut.
    cut: Vec<(Entity, usize)>,
}

impl Frame<'_, '_> {
    /// True when one more custom event fits in this frame. `blame` is the
    /// rule that sent it, reported when it does not.
    fn budget(&mut self, sheets: &Query<&mut LogicSheet>, blame: (Entity, usize)) -> bool {
        if self.runs < MAX_CUSTOM_EVENTS_PER_FRAME {
            self.runs += 1;
            return true;
        }
        self.stats.cut += 1;
        if !self.cut.contains(&blame) {
            self.cut.push(blame);
            if let Ok(sheet) = sheets.get(blame.0)
                && let Some(rule) = sheet.rules.get(blame.1)
            {
                let message = format!(
                    "A loop of events was cut: more than {MAX_CUSTOM_EVENTS_PER_FRAME} custom events in one frame."
                );
                self.report.add(
                    sheet.object,
                    &sheet.name,
                    Some(rule.id),
                    &rule.place,
                    &message,
                );
            }
        }
        false
    }

    /// Runs rule `index` of `entity` from step `from`.
    fn run(
        &mut self,
        sheets: &mut Query<&mut LogicSheet>,
        entity: Entity,
        index: usize,
        from: usize,
    ) {
        let Ok(mut sheet) = sheets.get_mut(entity) else {
            return;
        };
        let sheet = &mut *sheet;
        if from == 0 && sheet.rules[index].spent {
            return;
        }
        self.stats.runs += 1;
        let rule = &sheet.rules[index];
        if from == 0
            && let Some(condition) = &rule.condition
        {
            match sheet.values.test(condition) {
                Ok(true) => {}
                Ok(false) => return,
                Err(message) => {
                    self.stats.errors += 1;
                    let place = format!("{}, its condition", rule.place);
                    self.report
                        .add(sheet.object, &sheet.name, Some(rule.id), &place, &message);
                    return;
                }
            }
        }
        if from == 0 && sheet.rules[index].once {
            sheet.rules[index].spent = true;
        }
        let rule = &sheet.rules[index];
        for (number, step) in rule.steps.iter().enumerate().skip(from) {
            let done = match step {
                Step::Behavior {
                    target,
                    component,
                    action,
                    parameters,
                } => parameters
                    .iter()
                    .map(|(name, value)| {
                        let value = sheet.values.eval(value)?;
                        let number = value
                            .as_f64()
                            .ok_or_else(|| format!("“{name}” is not a number."))?;
                        Ok((name.clone(), number as f32))
                    })
                    .collect::<Result<BTreeMap<_, _>, String>>()
                    .map(|parameters| {
                        let one;
                        let targets: &[Entity] = match target {
                            Target::One(entity) => {
                                one = [*entity];
                                &one
                            }
                            Target::Tag(tag) => self.tags.get(tag).map_or(&[], Vec::as_slice),
                        };
                        for &target in targets {
                            self.requests.write(ActionRequest {
                                target,
                                component: component.clone(),
                                action: action.clone(),
                                parameters: parameters.clone(),
                            });
                        }
                    }),
                Step::Set { variable, value } => sheet
                    .values
                    .eval(value)
                    .and_then(|value| sheet.values.set(Some(variable), value)),
                Step::Add { variable, value } => sheet
                    .values
                    .eval(value)
                    .and_then(|value| sheet.values.add(Some(variable), value)),
                Step::Wait { seconds, real } => {
                    match sheet.values.eval(seconds).map(|v| v.as_f64()) {
                        Ok(Some(seconds)) if seconds.is_finite() && seconds >= 0.0 => {
                            sheet.waiting.push(Waiting {
                                rule: index,
                                next: number + 1,
                                left: seconds,
                                real: *real,
                            });
                            return;
                        }
                        Ok(_) => Err("Wait needs a number of seconds of zero or more.".to_owned()),
                        Err(message) => Err(message),
                    }
                }
                Step::Send { target, event } => {
                    self.queue.push_back(Sent {
                        target: *target,
                        event: event.clone(),
                        from: (entity, index),
                    });
                    Ok(())
                }
            };
            if let Err(message) = done {
                self.stats.errors += 1;
                let place = format!("{}, action {}", rule.place, number + 1);
                self.report
                    .add(sheet.object, &sheet.name, Some(rule.id), &place, &message);
                return;
            }
        }
    }

    /// Starts the rules of `entity` that `matches`, in their order, unless
    /// they wait.
    fn start(
        &mut self,
        sheets: &mut Query<&mut LogicSheet>,
        entity: Entity,
        matches: impl Fn(&Trigger) -> bool,
    ) {
        let Ok(sheet) = sheets.get(entity) else {
            return;
        };
        let wanted: Vec<(usize, bool)> = sheet
            .rules
            .iter()
            .enumerate()
            .filter(|(_, rule)| matches(&rule.trigger))
            .map(|(index, _)| (index, sheet.waiting.iter().any(|w| w.rule == index)))
            .collect();
        for (index, waits) in wanted {
            if waits {
                self.stats.ignored += 1;
                continue;
            }
            self.run(sheets, entity, index, 0);
        }
    }
}

/// Runs the rules of the frame: waits that are over, then the events of
/// behaviors, then the custom events those runs sent, until the queue is
/// empty or the frame's budget is spent.
#[allow(clippy::too_many_arguments)]
fn run_rules(
    mut events: MessageReader<BehaviorEvent>,
    mut touches: MessageReader<TriggerTouch>,
    keys: Option<Res<super::input::ActionEdges>>,
    flow: Option<Res<super::flow::GameFlowState>>,
    mut sheets: Query<&mut LogicSheet>,
    tagged: Query<(Entity, &super::tags::Tagged)>,
    mut requests: MessageWriter<ActionRequest>,
    mut stats: ResMut<LogicStats>,
    mut report: ResMut<LogicReport>,
) {
    let events: Vec<BehaviorEvent> = events.read().copied().collect();
    let touches: Vec<TriggerTouch> = touches.read().cloned().collect();
    // Sheets in spawn order.
    let mut listed: Vec<(u64, Entity)> = sheets
        .iter()
        .map(|sheet| (sheet.order, sheet.entity))
        .collect();
    listed.sort_unstable();
    let mut frame = Frame {
        requests: &mut requests,
        stats: &mut stats,
        report: &mut report,
        queue: VecDeque::new(),
        tags: super::tags::by_tag(tagged.iter()),
        runs: 0,
        cut: Vec::new(),
    };
    // Waits that are over, oldest sheet first.
    for &(_, entity) in &listed {
        let ready: Vec<Waiting> = match sheets.get_mut(entity) {
            Ok(mut sheet) => {
                let (ready, left): (Vec<_>, Vec<_>) =
                    sheet.waiting.iter().copied().partition(|w| w.left <= 1e-9);
                sheet.waiting = left;
                ready
            }
            Err(_) => continue,
        };
        for waiting in ready {
            frame.run(&mut sheets, entity, waiting.rule, waiting.next);
        }
    }
    // On Start, once per sheet spawned.
    for &(_, entity) in &listed {
        let Ok(mut sheet) = sheets.get_mut(entity) else {
            continue;
        };
        if sheet.started {
            continue;
        }
        sheet.started = true;
        frame.start(&mut sheets, entity, |trigger| *trigger == Trigger::Start);
    }
    for event in &events {
        for &(_, entity) in &listed {
            frame.start(&mut sheets, entity, |trigger| {
                matches!(trigger, Trigger::Behavior { source, component, event: name }
                    if *source == event.source && component == event.component && name == event.event)
            });
        }
    }
    for touch in &touches {
        for &(_, entity) in &listed {
            frame.start(&mut sheets, entity, |trigger| {
                matches!(trigger, Trigger::Touch { source, entered, affects, tag }
                    if *source == touch.trigger
                        && *entered == touch.entered
                        && affects.includes(touch.visitor_is.layer)
                        && tag.as_ref().is_none_or(|tag| touch.visitor_is.tags.contains(tag)))
            });
        }
    }
    // Keys, in the state the game is in at the start of the frame's rules.
    let ended = flow.as_ref().is_some_and(|flow| flow.is_ended());
    let paused = flow.as_ref().is_some_and(|flow| flow.is_paused());
    let fires = |during: KeyState| match during {
        KeyState::Running => !ended && !paused,
        KeyState::Paused => paused && !ended,
        KeyState::Always => true,
    };
    for &(key, down) in keys.iter().flat_map(|keys| keys.changes.iter()) {
        for &(_, entity) in &listed {
            frame.start(&mut sheets, entity, |trigger| {
                matches!(trigger, Trigger::Key { action, pressed, during }
                    if *action == key && *pressed == down && fires(*during))
            });
        }
    }
    while let Some(sent) = frame.queue.pop_front() {
        if !frame.budget(&sheets, sent.from) {
            continue;
        }
        frame.start(
            &mut sheets,
            sent.target,
            |trigger| matches!(trigger, Trigger::Custom(event) if *event == sent.event),
        );
    }
}
