//! Logic sheets: the rules of an object (ADR 0008).
//!
//! A sheet is the data of the `Logic` component: typed variables and rules.
//! A rule is an event, an optional condition and an ordered list of
//! actions. Every event, condition and action names an operation by its
//! ID; this build understands the ones [`operations`] lists. The sheet
//! stays raw JSON, like every component: a check reads it, nothing
//! rebuilds it, so an operation or a field this build does not know is
//! kept as it is and reported.

use std::collections::{BTreeMap, HashSet};

use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::bindings::{BindingData, BindingsData};
use crate::catalog;
use crate::scene::{SceneFile, SceneObject};
use crate::values::ValueType;

/// Key of the component that holds an object's sheet.
pub const LOGIC_COMPONENT: &str = "Logic";

/// Newest sheet format this build reads.
pub const LOGIC_SCHEMA_VERSION: u32 = 1;

/// What an operation is used as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationKind {
    Event,
    Condition,
    Action,
    Expression,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperationInfo {
    pub id: &'static str,
    pub kind: OperationKind,
    pub title: &'static str,
    /// Why this build cannot run it, when its system is missing. An editor
    /// lists it greyed out; a rule that uses it is skipped (ADR 0010).
    pub unavailable: Option<&'static str>,
}

const OPERATIONS: &[OperationInfo] = &[
    OperationInfo {
        id: "component.event",
        kind: OperationKind::Event,
        title: "Behavior Event",
        unavailable: None,
    },
    OperationInfo {
        id: "event.received",
        kind: OperationKind::Event,
        title: "Custom Event Received",
        unavailable: None,
    },
    OperationInfo {
        id: "compare",
        kind: OperationKind::Condition,
        title: "Compare",
        unavailable: None,
    },
    OperationInfo {
        id: "all",
        kind: OperationKind::Condition,
        title: "All Of",
        unavailable: None,
    },
    OperationInfo {
        id: "any",
        kind: OperationKind::Condition,
        title: "Any Of",
        unavailable: None,
    },
    OperationInfo {
        id: "not",
        kind: OperationKind::Condition,
        title: "Not",
        unavailable: None,
    },
    OperationInfo {
        id: "component.action",
        kind: OperationKind::Action,
        title: "Behavior Action",
        unavailable: None,
    },
    OperationInfo {
        id: "variable.set",
        kind: OperationKind::Action,
        title: "Set Variable",
        unavailable: None,
    },
    OperationInfo {
        id: "variable.add",
        kind: OperationKind::Action,
        title: "Add to Variable",
        unavailable: None,
    },
    OperationInfo {
        id: "event.send",
        kind: OperationKind::Action,
        title: "Send Custom Event",
        unavailable: None,
    },
    OperationInfo {
        id: "wait",
        kind: OperationKind::Action,
        title: "Wait",
        unavailable: None,
    },
    OperationInfo {
        id: "math.add",
        kind: OperationKind::Expression,
        title: "Add",
        unavailable: None,
    },
    OperationInfo {
        id: "math.subtract",
        kind: OperationKind::Expression,
        title: "Subtract",
        unavailable: None,
    },
    OperationInfo {
        id: "math.multiply",
        kind: OperationKind::Expression,
        title: "Multiply",
        unavailable: None,
    },
    OperationInfo {
        id: "math.divide",
        kind: OperationKind::Expression,
        title: "Divide",
        unavailable: None,
    },
    OperationInfo {
        id: "object.started",
        kind: OperationKind::Event,
        title: "On Start",
        unavailable: None,
    },
    OperationInfo {
        id: "trigger.entered",
        kind: OperationKind::Event,
        title: "Trigger Enter",
        unavailable: None,
    },
    OperationInfo {
        id: "trigger.exited",
        kind: OperationKind::Event,
        title: "Trigger Exit",
        unavailable: None,
    },
    OperationInfo {
        id: "input.pressed",
        kind: OperationKind::Event,
        title: "Key Pressed",
        unavailable: None,
    },
    OperationInfo {
        id: "input.released",
        kind: OperationKind::Event,
        title: "Key Released",
        unavailable: None,
    },
    OperationInfo {
        id: "audio.play",
        kind: OperationKind::Action,
        title: "Play Sound",
        unavailable: Some("it has no audio yet"),
    },
];

/// The key actions a Key Pressed or Key Released event can name, with
/// their titles (ADR 0013). Actions, not keys: each is bound to physical
/// key positions by the game's action map.
pub const KEY_ACTIONS: &[(&str, &str)] = &[
    ("forward", "Move Forward"),
    ("backward", "Move Backward"),
    ("left", "Move Left"),
    ("right", "Move Right"),
    ("jump", "Jump"),
    ("sprint", "Sprint"),
    ("crouch", "Crouch"),
    ("interact", "Interact"),
    ("pause", "Pause"),
];

/// When a key event fires, by the state of the game (ADR 0013). The first
/// is the default.
pub const KEY_EVENT_STATES: &[(&str, &str)] = &[
    ("running", "Game Running"),
    ("paused", "Game Paused"),
    ("always", "Always"),
];

/// Every operation this build understands.
pub fn operations() -> &'static [OperationInfo] {
    OPERATIONS
}

/// The operations a rule can use in this build.
pub fn available_operations() -> impl Iterator<Item = &'static OperationInfo> {
    OPERATIONS.iter().filter(|info| info.unavailable.is_none())
}

pub fn operation(id: &str) -> Option<&'static OperationInfo> {
    OPERATIONS.iter().find(|info| info.id == id)
}

const COMPARISONS: &[&str] = &["eq", "ne", "lt", "le", "gt", "ge"];

/// Checks the shape of a sheet: what makes the file unreadable. Problems a
/// user can fix in the editor are not refused here: see [`problems`].
pub fn validate_sheet(value: &Value) -> Result<(), String> {
    let sheet = value.as_object().ok_or("a logic sheet is an object")?;
    if let Some(version) = sheet.get("schemaVersion") {
        let version = version.as_u64().ok_or("schemaVersion is a whole number")?;
        if version > u64::from(LOGIC_SCHEMA_VERSION) {
            return Err(format!(
                "this logic sheet is in format {version}, newer than this version of Hydro ({LOGIC_SCHEMA_VERSION})"
            ));
        }
    }
    let mut ids = HashSet::new();
    for (index, variable) in list(sheet, "variables")?.iter().enumerate() {
        let place = format!("variable {}", index + 1);
        let variable = variable
            .as_object()
            .ok_or(format!("{place} is not an object"))?;
        let id = uuid_field(variable, "id").ok_or(format!("{place} has no id"))?;
        if !ids.insert(id) {
            return Err(format!("two variables have the id {id}"));
        }
        if !variable.get("name").is_some_and(Value::is_string) {
            return Err(format!("{place} has no name"));
        }
        let kind = variable
            .get("type")
            .and_then(Value::as_str)
            .ok_or(format!("{place} has no type"))?;
        // A type this build does not know is kept and reported.
        if let (Some(kind), Some(default)) = (ValueType::from_name(kind), variable.get("default")) {
            kind.check(default)
                .map_err(|message| format!("{place}: its default: {message}"))?;
        }
    }
    let mut ids = HashSet::new();
    for (index, event) in list(sheet, "events")?.iter().enumerate() {
        let place = format!("event {}", index + 1);
        let event = event
            .as_object()
            .ok_or(format!("{place} is not an object"))?;
        let id = uuid_field(event, "id").ok_or(format!("{place} has no id"))?;
        if !ids.insert(id) {
            return Err(format!("two events have the id {id}"));
        }
        if !event.get("name").is_some_and(Value::is_string) {
            return Err(format!("{place} has no name"));
        }
    }
    let mut ids = HashSet::new();
    for (index, rule) in list(sheet, "rules")?.iter().enumerate() {
        let place = format!("rule {}", index + 1);
        let rule = rule
            .as_object()
            .ok_or(format!("{place} is not an object"))?;
        let id = uuid_field(rule, "id").ok_or(format!("{place} has no id"))?;
        if !ids.insert(id) {
            return Err(format!("two rules have the id {id}"));
        }
        if rule
            .get("enabled")
            .is_some_and(|enabled| !enabled.is_boolean())
        {
            return Err(format!("{place}: enabled must be true or false"));
        }
        let when = rule.get("when").ok_or(format!("{place} has no event"))?;
        shape(when, &format!("{place}, its event"))?;
        if let Some(condition) = rule.get("if") {
            shape(condition, &format!("{place}, its condition"))?;
        }
        let actions = match rule.get("do") {
            None => &Vec::new(),
            Some(Value::Array(actions)) => actions,
            Some(_) => return Err(format!("{place}: its actions are a list")),
        };
        for (number, action) in actions.iter().enumerate() {
            shape(action, &format!("{place}, action {}", number + 1))?;
        }
    }
    Ok(())
}

fn list<'a>(sheet: &'a Map<String, Value>, key: &str) -> Result<&'a [Value], String> {
    match sheet.get(key) {
        None => Ok(&[]),
        Some(Value::Array(items)) => Ok(items),
        Some(_) => Err(format!("{key} is a list")),
    }
}

fn uuid_field(object: &Map<String, Value>, key: &str) -> Option<Uuid> {
    object
        .get(key)?
        .as_str()
        .and_then(|text| Uuid::parse_str(text).ok())
}

/// An operation node is an object with an `op`.
fn shape(node: &Value, place: &str) -> Result<(), String> {
    match node.get("op") {
        Some(Value::String(_)) if node.is_object() => Ok(()),
        _ => Err(format!("{place} names no operation")),
    }
}

/// Something wrong in a sheet, for the user. The rule is skipped when
/// rules run; nothing is thrown away.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct LogicProblem {
    /// The object that holds the sheet.
    pub object: Uuid,
    /// The rule, when the problem is inside one.
    pub rule: Option<Uuid>,
    /// Where, in words: `Rule 2, action 1`.
    pub place: String,
    pub message: String,
}

/// What is wrong with the sheets of `scene`, in the order of its objects.
pub fn problems(scene: &SceneFile) -> Vec<LogicProblem> {
    let mut found = Vec::new();
    for object in &scene.objects {
        if let Some(sheet) = object.components.get(LOGIC_COMPONENT) {
            Checker::new(scene, object, sheet, &mut found).sheet(sheet);
        }
    }
    found
}

/// Reads one sheet and writes its problems.
struct Checker<'a> {
    scene: &'a SceneFile,
    object: &'a SceneObject,
    /// Variables by ID: name and type, `None` for a type this build does
    /// not know.
    variables: BTreeMap<Uuid, (String, Option<ValueType>)>,
    rule: Option<Uuid>,
    place: String,
    found: &'a mut Vec<LogicProblem>,
}

impl<'a> Checker<'a> {
    fn new(
        scene: &'a SceneFile,
        object: &'a SceneObject,
        sheet: &Value,
        found: &'a mut Vec<LogicProblem>,
    ) -> Self {
        let variables = sheet
            .get("variables")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|variable| {
                let id = Uuid::parse_str(variable.get("id")?.as_str()?).ok()?;
                let name = variable.get("name")?.as_str()?.to_owned();
                let kind = variable
                    .get("type")
                    .and_then(Value::as_str)
                    .and_then(ValueType::from_name);
                Some((id, (name, kind)))
            })
            .collect();
        Self {
            scene,
            object,
            variables,
            rule: None,
            place: String::new(),
            found,
        }
    }

    fn report(&mut self, message: impl Into<String>) {
        self.found.push(LogicProblem {
            object: self.object.id,
            rule: self.rule,
            place: self.place.clone(),
            message: message.into(),
        });
    }

    fn sheet(&mut self, sheet: &Value) {
        for (index, variable) in sheet
            .get("variables")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let kind = variable
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if ValueType::from_name(kind).is_none() {
                self.place = format!("Variable {}", index + 1);
                self.report(format!(
                    "“{kind}” is not a type this version of Hydro knows."
                ));
            }
        }
        for (index, rule) in sheet
            .get("rules")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            self.rule = rule
                .get("id")
                .and_then(Value::as_str)
                .and_then(|id| Uuid::parse_str(id).ok());
            let label = rule
                .get("name")
                .and_then(Value::as_str)
                .filter(|name| !name.is_empty());
            let rule_place = label.map_or(format!("Rule {}", index + 1), |name| {
                format!("Rule “{name}”")
            });
            if rule.get("once").is_some_and(|once| !once.is_boolean()) {
                self.place = rule_place.clone();
                self.report("Once is on or off.");
            }
            if let Some(when) = rule.get("when") {
                self.place = format!("{rule_place}, its event");
                self.event(when);
            }
            if let Some(condition) = rule.get("if") {
                self.place = format!("{rule_place}, its condition");
                self.condition(condition);
            }
            for (number, action) in rule
                .get("do")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .enumerate()
            {
                self.place = format!("{rule_place}, action {}", number + 1);
                self.action(action);
            }
        }
    }

    /// The operation of `node` when this build knows it as `kind`.
    fn known(&mut self, node: &Value, kind: OperationKind) -> Option<&'static str> {
        let Some(id) = node.get("op").and_then(Value::as_str) else {
            self.report("This step names no operation.");
            return None;
        };
        match operation(id) {
            Some(info) if info.kind == kind && info.unavailable.is_some() => {
                self.report(format!(
                    "{} is not available in this version of Hydro: {}.",
                    info.title,
                    info.unavailable.unwrap_or_default()
                ));
                None
            }
            Some(info) if info.kind == kind => Some(info.id),
            Some(info) => {
                self.report(format!("{} cannot be used here.", info.title));
                None
            }
            None => {
                self.report(format!("“{id}” is an operation this version of Hydro does not know. It is kept as it is."));
                None
            }
        }
    }

    /// The object a reference names: `self`, an ID, or `null`.
    fn object_of(&mut self, reference: Option<&Value>, role: &str) -> Option<&'a SceneObject> {
        match reference {
            Some(Value::String(text)) if text == "self" => Some(self.object),
            Some(Value::String(text)) => match Uuid::parse_str(text)
                .ok()
                .and_then(|id| self.scene.object(id))
            {
                Some(object) => Some(object),
                None => {
                    self.report(format!(
                        "The object that {role} was deleted. Choose another one."
                    ));
                    None
                }
            },
            _ => {
                self.report(format!("Choose the object that {role}."));
                None
            }
        }
    }

    fn event(&mut self, node: &Value) {
        let Some(id) = self.known(node, OperationKind::Event) else {
            return;
        };
        if id == "object.started" {
            return;
        }
        if id.starts_with("input.") {
            match node.get("action").and_then(Value::as_str) {
                None => self.report("Choose the key action."),
                Some(action) if !KEY_ACTIONS.iter().any(|(id, _)| *id == action) => self.report(
                    format!("“{action}” is not a key action. Choose another one."),
                ),
                Some(_) => {}
            }
            match node.get("while") {
                None => {}
                Some(Value::String(state))
                    if KEY_EVENT_STATES.iter().any(|(id, _)| id == state) => {}
                Some(_) => self.report(
                    "Choose when the key counts: while the game runs, while it is paused, or always.",
                ),
            }
            return;
        }
        if id.starts_with("trigger.") {
            // Filters on what crosses (ADR 0015).
            if let Some(affects) = node.get("affects")
                && serde_json::from_value::<crate::components::Affects>(affects.clone()).is_err()
            {
                self.report("Choose what the trigger reacts to: anything, the player or enemies.");
            }
            if let Some(tag) = node.get("tag")
                && !tag
                    .as_str()
                    .is_some_and(|name| crate::tags::tag_problem(name).is_none())
            {
                self.report("Choose the tag of the objects the trigger reacts to.");
            }
            let Some(source) = self.object_of(node.get("source"), "is the trigger") else {
                return;
            };
            match source.components.get("Collider") {
                None => self.report(format!("“{}” has no Collider.", source.name)),
                Some(collider) if collider.get("sensor") != Some(&Value::Bool(true)) => self
                    .report(format!(
                        "The Collider of “{}” is solid: tick Sensor to make it a trigger.",
                        source.name
                    )),
                Some(_) => {}
            }
            return;
        }
        if id == "event.received" {
            let sheet = self.object.components.get(LOGIC_COMPONENT);
            if !declares(sheet, node.get("event")) {
                self.report("This custom event was deleted. Choose another one.");
            }
            return;
        }
        let Some(source) = self.object_of(node.get("source"), "announces the event") else {
            return;
        };
        let component = text(node, "component");
        let event = text(node, "event");
        if !source.components.contains_key(component) {
            self.report(format!("“{}” has no {}.", source.name, title(component)));
        } else if !catalog::component(component)
            .is_some_and(|info| info.events.iter().any(|e| e.id == event))
        {
            self.report(format!(
                "{} has no event named “{event}”.",
                title(component)
            ));
        }
    }

    fn condition(&mut self, node: &Value) {
        let Some(id) = self.known(node, OperationKind::Condition) else {
            return;
        };
        match id {
            "all" | "any" => match node.get("items").and_then(Value::as_array) {
                Some(items) => items.iter().for_each(|item| self.condition(item)),
                None => self.report("The list of conditions is missing."),
            },
            "not" => match node.get("item") {
                Some(item) => self.condition(item),
                None => self.report("The condition to turn around is missing."),
            },
            _ => {
                let operator = text(node, "operator");
                if !COMPARISONS.contains(&operator) {
                    self.report(format!("“{operator}” is not a comparison."));
                    return;
                }
                // A literal is read by the type of the other side; two
                // literals by what they are.
                let (left, right) = (node.get("left"), node.get("right"));
                let literal = |side: Option<&Value>| side.is_some_and(|n| n.get("value").is_some());
                let (left_type, right_type) = if literal(left) && !literal(right) {
                    let right_type = self.expression(right, None);
                    (self.expression(left, right_type), right_type)
                } else {
                    let left_type = self.expression(left, None);
                    (left_type, self.expression(right, left_type))
                };
                if let (Some(a), Some(b)) = (left_type, right_type)
                    && !compatible(a, b)
                {
                    self.report(format!(
                        "{} cannot be compared with {}.",
                        type_words(a),
                        type_words(b)
                    ));
                } else if let Some(kind) = left_type.or(right_type)
                    && !matches!(operator, "eq" | "ne")
                    && !numeric(kind)
                {
                    self.report(format!(
                        "Only numbers can be ordered, not {}.",
                        type_words(kind)
                    ));
                }
            }
        }
    }

    fn action(&mut self, node: &Value) {
        let Some(id) = self.known(node, OperationKind::Action) else {
            return;
        };
        match id {
            "component.action" => {
                let component = text(node, "component");
                let action = text(node, "action");
                // A tag names the objects of the moment the action runs: no
                // object of the scene has to have it or the component.
                if let Some(tag) = node.get("target").and_then(|target| target.get("tag")) {
                    match tag.as_str() {
                        Some(name) if crate::tags::tag_problem(name).is_none() => {}
                        _ => {
                            self.report("Choose the tag of the objects that act.");
                            return;
                        }
                    }
                } else {
                    let Some(target) = self.object_of(node.get("target"), "acts") else {
                        return;
                    };
                    if !target.components.contains_key(component) {
                        self.report(format!("“{}” has no {}.", target.name, title(component)));
                        return;
                    }
                }
                let Some(info) = catalog::component(component)
                    .and_then(|info| info.actions.iter().find(|a| a.id == action))
                else {
                    self.report(format!(
                        "{} has no action named “{action}”.",
                        title(component)
                    ));
                    return;
                };
                let given = node.get("parameters").and_then(Value::as_object);
                for parameter in &info.parameters {
                    match given.and_then(|given| given.get(parameter.name)) {
                        Some(value) => {
                            let found = self.expression(Some(value), Some(parameter.kind));
                            if let Some(found) = found
                                && !assignable(found, parameter.kind)
                            {
                                self.report(format!(
                                    "{} › {}: expected {}, found {}.",
                                    info.label,
                                    parameter.label,
                                    type_words(parameter.kind),
                                    type_words(found)
                                ));
                            }
                        }
                        None => {
                            self.report(format!("{} needs its {}.", info.label, parameter.label))
                        }
                    }
                }
                for name in given.into_iter().flat_map(|given| given.keys()) {
                    if !info.parameters.iter().any(|p| p.name == name.as_str()) {
                        self.report(format!("{} takes no “{name}”.", info.label));
                    }
                }
            }
            "wait" => {
                let seconds = node.get("seconds");
                if let Some(found) = self.expression(seconds, Some(ValueType::Float))
                    && !numeric(found)
                {
                    self.report(format!(
                        "Wait takes a number of seconds, not {}.",
                        type_words(found)
                    ));
                } else if seconds
                    .and_then(|seconds| seconds.get("value"))
                    .and_then(Value::as_f64)
                    .is_some_and(|seconds| seconds < 0.0)
                {
                    self.report("Wait cannot last less than zero seconds.");
                }
                if !matches!(
                    node.get("clock").map(|clock| clock.as_str()),
                    None | Some(Some("game" | "real"))
                ) {
                    self.report("Choose the clock of Wait: Game Time or Real Time.");
                }
            }
            "event.send" => {
                let Some(target) = self.object_of(node.get("target"), "receives the event") else {
                    return;
                };
                match target.components.get(LOGIC_COMPONENT) {
                    None => self.report(format!("“{}” has no rules to receive it.", target.name)),
                    Some(sheet) if !declares(Some(sheet), node.get("event")) => {
                        self.report(format!(
                            "“{}” does not receive this event. Choose another one.",
                            target.name
                        ))
                    }
                    Some(_) => {}
                }
            }
            _ => {
                let Some(kind) = self.variable(node.get("variable")) else {
                    return;
                };
                if id == "variable.add" && !numeric(kind) {
                    self.report(format!(
                        "Only a number can be added to; this variable holds {}.",
                        type_words(kind)
                    ));
                    return;
                }
                if let Some(found) = self.expression(node.get("value"), Some(kind))
                    && !assignable(found, kind)
                {
                    self.report(format!(
                        "Expected {}, found {}.",
                        type_words(kind),
                        type_words(found)
                    ));
                }
            }
        }
    }

    /// The type of a variable reference, or `None` when it reaches nothing.
    fn variable(&mut self, reference: Option<&Value>) -> Option<ValueType> {
        let id = reference
            .and_then(Value::as_str)
            .and_then(|text| Uuid::parse_str(text).ok());
        match id.and_then(|id| self.variables.get(&id)).cloned() {
            Some((_, Some(kind))) => Some(kind),
            Some((name, None)) => {
                self.report(format!(
                    "“{name}” has a type this version of Hydro does not know."
                ));
                None
            }
            None => {
                self.report("The variable was deleted. Choose another one.");
                None
            }
        }
    }

    /// Checks an expression, read as `expected` when it is a literal, and
    /// returns its type. `None`: unknown, already reported, or a literal
    /// with nothing to read it by.
    fn expression(
        &mut self,
        node: Option<&Value>,
        expected: Option<ValueType>,
    ) -> Option<ValueType> {
        let Some(node) = node else {
            self.report("A value is missing.");
            return None;
        };
        if let Some(literal) = node.get("value") {
            let kind = expected.or_else(|| literal_type(literal))?;
            if let Err(message) = kind.check(literal) {
                self.report(format!("{}.", capitalize(&message)));
                return None;
            }
            return Some(kind);
        }
        if node.get("variable").is_some() {
            return self.variable(node.get("variable"));
        }
        let id = self.known(node, OperationKind::Expression)?;
        let args = node
            .get("args")
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or_default();
        if args.len() != 2 {
            self.report("A calculation takes two values.");
            return None;
        }
        let hint = expected.filter(|kind| numeric(*kind));
        let a = self.expression(Some(&args[0]), hint);
        let b = self.expression(Some(&args[1]), hint.or(a));
        for side in [a, b].into_iter().flatten() {
            if !numeric(side) {
                self.report(format!(
                    "Only numbers can be calculated with, not {}.",
                    type_words(side)
                ));
                return None;
            }
        }
        if id == "math.divide" && args[1].get("value").and_then(Value::as_f64) == Some(0.0) {
            self.report("Division by zero.");
        }
        match (a?, b?) {
            (ValueType::Int, ValueType::Int) if id != "math.divide" => Some(ValueType::Int),
            _ => Some(ValueType::Float),
        }
    }
}

/// True when `sheet` declares the custom event `reference` names.
fn declares(sheet: Option<&Value>, reference: Option<&Value>) -> bool {
    let Some(id) = reference.and_then(Value::as_str) else {
        return false;
    };
    sheet
        .and_then(|sheet| sheet.get("events"))
        .and_then(Value::as_array)
        .is_some_and(|events| {
            events
                .iter()
                .any(|event| event.get("id").and_then(Value::as_str) == Some(id))
        })
}

fn text<'v>(node: &'v Value, key: &str) -> &'v str {
    node.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn title(component: &str) -> String {
    catalog::component(component).map_or(component.to_owned(), |info| info.title.to_owned())
}

fn numeric(kind: ValueType) -> bool {
    matches!(kind, ValueType::Int | ValueType::Float)
}

/// Two types that can be compared.
fn compatible(a: ValueType, b: ValueType) -> bool {
    a == b
        || (numeric(a) && numeric(b))
        || matches!(
            (a, b),
            (ValueType::Text, ValueType::Choice) | (ValueType::Choice, ValueType::Text)
        )
}

/// A value of type `found` can go where `wanted` is read.
fn assignable(found: ValueType, wanted: ValueType) -> bool {
    found == wanted || (found == ValueType::Int && wanted == ValueType::Float)
}

/// The type a literal has on its own, with nothing to read it by.
fn literal_type(value: &Value) -> Option<ValueType> {
    match value {
        Value::Bool(_) => Some(ValueType::Bool),
        Value::Number(number) if number.is_i64() || number.is_u64() => Some(ValueType::Int),
        Value::Number(_) => Some(ValueType::Float),
        Value::String(_) => Some(ValueType::Text),
        _ => None,
    }
}

fn type_words(kind: ValueType) -> &'static str {
    match kind {
        ValueType::Bool => "true or false",
        ValueType::Int => "a whole number",
        ValueType::Float => "a number",
        ValueType::Text => "a text",
        ValueType::Vector2 => "two numbers",
        ValueType::Vector3 => "three numbers",
        ValueType::Rotation => "a rotation",
        ValueType::Color => "a color",
        ValueType::Choice => "a choice",
        ValueType::Object => "an object",
        ValueType::Asset => "an asset",
        ValueType::Variant => "a shape",
    }
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or(String::new(), |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

/// The variables of one running sheet, with their declared types (ADR
/// 0009). Each object that runs a sheet has its own: nothing is shared.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Values {
    slots: BTreeMap<Uuid, (ValueType, Value)>,
}

/// A number as the evaluator reads it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Number {
    Whole(i64),
    Real(f64),
}

impl Number {
    fn of(value: &Value) -> Option<Self> {
        match value.as_i64() {
            Some(whole) => Some(Self::Whole(whole)),
            None => value.as_f64().map(Self::Real),
        }
    }

    fn real(self) -> f64 {
        match self {
            Self::Whole(whole) => whole as f64,
            Self::Real(real) => real,
        }
    }
}

fn real_value(real: f64) -> Result<Value, String> {
    serde_json::Number::from_f64(real)
        .map(Value::Number)
        .ok_or_else(|| "The result is not a number.".to_owned())
}

impl Values {
    /// The variables of `sheet` at their defaults. A variable of a type this
    /// version does not know is left out: a rule that uses it is skipped.
    pub fn new(sheet: &Value) -> Self {
        let slots = sheet
            .get("variables")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|variable| {
                let id = Uuid::parse_str(variable.get("id")?.as_str()?).ok()?;
                let kind = ValueType::from_name(variable.get("type")?.as_str()?)?;
                let value = match (variable.get("default"), kind) {
                    (Some(value), ValueType::Float) => {
                        value.as_f64().and_then(|real| real_value(real).ok())?
                    }
                    (Some(value), _) => value.clone(),
                    (None, ValueType::Bool) => Value::Bool(false),
                    (None, ValueType::Int) => json!(0),
                    (None, ValueType::Float) => json!(0.0),
                    (None, ValueType::Text | ValueType::Choice) => json!(""),
                    (None, _) => Value::Null,
                };
                Some((id, (kind, value)))
            })
            .collect();
        Self { slots }
    }

    pub fn get(&self, id: Uuid) -> Option<&Value> {
        self.slots.get(&id).map(|(_, value)| value)
    }

    /// True when every variable `node` names exists here.
    pub fn knows(&self, node: &Value) -> bool {
        match node {
            Value::Object(map) => map.iter().all(|(key, value)| match key.as_str() {
                "variable" => value
                    .as_str()
                    .and_then(|id| Uuid::parse_str(id).ok())
                    .is_some_and(|id| self.slots.contains_key(&id)),
                "value" => true,
                _ => self.knows(value),
            }),
            Value::Array(items) => items.iter().all(|item| self.knows(item)),
            _ => true,
        }
    }

    fn slot(&self, reference: Option<&Value>) -> Result<(Uuid, ValueType), String> {
        reference
            .and_then(Value::as_str)
            .and_then(|id| Uuid::parse_str(id).ok())
            .and_then(|id| Some((id, self.slots.get(&id)?.0)))
            .ok_or_else(|| "The variable was deleted.".to_owned())
    }

    /// The value of an expression.
    pub fn eval(&self, node: &Value) -> Result<Value, String> {
        if let Some(literal) = node.get("value") {
            return Ok(literal.clone());
        }
        if node.get("variable").is_some() {
            let (id, _) = self.slot(node.get("variable"))?;
            return Ok(self.slots[&id].1.clone());
        }
        let op = node.get("op").and_then(Value::as_str).unwrap_or_default();
        let args = node.get("args").and_then(Value::as_array);
        let [a, b] = args.map(Vec::as_slice).unwrap_or_default() else {
            return Err("A calculation takes two values.".into());
        };
        let number = |value: Value| {
            Number::of(&value).ok_or_else(|| "Only numbers can be calculated with.".to_owned())
        };
        let (a, b) = (number(self.eval(a)?)?, number(self.eval(b)?)?);
        if op == "math.divide" && b.real() == 0.0 {
            return Err("Division by zero.".into());
        }
        if let (Number::Whole(a), Number::Whole(b)) = (a, b)
            && op != "math.divide"
        {
            let result = match op {
                "math.add" => a.checked_add(b),
                "math.subtract" => a.checked_sub(b),
                "math.multiply" => a.checked_mul(b),
                _ => return Err(format!("“{op}” is not a calculation.")),
            };
            return result
                .map(|whole| json!(whole))
                .ok_or_else(|| "A whole number went past its limits.".to_owned());
        }
        let (a, b) = (a.real(), b.real());
        real_value(match op {
            "math.add" => a + b,
            "math.subtract" => a - b,
            "math.multiply" => a * b,
            "math.divide" => a / b,
            _ => return Err(format!("“{op}” is not a calculation.")),
        })
    }

    /// Whether a condition holds.
    pub fn test(&self, node: &Value) -> Result<bool, String> {
        let op = node.get("op").and_then(Value::as_str).unwrap_or_default();
        let items = || {
            node.get("items")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
        };
        match op {
            "all" => {
                for item in items() {
                    if !self.test(item)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            "any" => {
                for item in items() {
                    if self.test(item)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            "not" => Ok(!self.test(node.get("item").unwrap_or(&Value::Null))?),
            "compare" => {
                let left = self.eval(node.get("left").unwrap_or(&Value::Null))?;
                let right = self.eval(node.get("right").unwrap_or(&Value::Null))?;
                let operator = node
                    .get("operator")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let order = match (Number::of(&left), Number::of(&right)) {
                    (Some(Number::Whole(a)), Some(Number::Whole(b))) => Some(a.cmp(&b)),
                    (Some(a), Some(b)) => a.real().partial_cmp(&b.real()),
                    _ => None,
                };
                use std::cmp::Ordering::{Equal, Greater, Less};
                Ok(match (operator, order) {
                    ("eq", Some(order)) => order == Equal,
                    ("ne", Some(order)) => order != Equal,
                    ("eq", None) => left == right,
                    ("ne", None) => left != right,
                    ("lt", Some(order)) => order == Less,
                    ("le", Some(order)) => order != Greater,
                    ("gt", Some(order)) => order == Greater,
                    ("ge", Some(order)) => order != Less,
                    _ => return Err("Only numbers can be ordered.".into()),
                })
            }
            _ => Err(format!("“{op}” is not a condition.")),
        }
    }

    /// Writes `value` into a variable, read as its type.
    pub fn set(&mut self, reference: Option<&Value>, value: Value) -> Result<(), String> {
        let (id, kind) = self.slot(reference)?;
        let value = match kind {
            ValueType::Float => real_value(
                value
                    .as_f64()
                    .ok_or_else(|| format!("Expected {}.", type_words(kind)))?,
            )?,
            _ => value,
        };
        kind.check(&value)
            .map_err(|message| format!("{}.", capitalize(&message)))?;
        self.slots.insert(id, (kind, value));
        Ok(())
    }

    /// Adds `amount` to a number variable.
    pub fn add(&mut self, reference: Option<&Value>, amount: Value) -> Result<(), String> {
        let (id, kind) = self.slot(reference)?;
        let current = Number::of(&self.slots[&id].1);
        let amount = Number::of(&amount);
        let sum = match (kind, current, amount) {
            (ValueType::Int, Some(Number::Whole(a)), Some(Number::Whole(b))) => a
                .checked_add(b)
                .map(|whole| json!(whole))
                .ok_or_else(|| "A whole number went past its limits.".to_owned())?,
            (ValueType::Float, Some(a), Some(b)) => real_value(a.real() + b.real())?,
            _ => return Err(format!("Expected {}.", type_words(kind))),
        };
        self.set(reference, sum)
    }
}

/// The rules equivalent to the links of `owner`: one per link, in the same
/// order. Rule IDs are derived from the object and the link's position, so
/// the same links give the same sheet.
pub fn rules_from_links(owner: Uuid, links: &BindingsData) -> Value {
    let rules: Vec<Value> = links
        .links
        .iter()
        .enumerate()
        .map(|(index, link)| {
            let parameters: Map<String, Value> = link
                .parameters
                .iter()
                .map(|(name, value)| (name.clone(), json!({"value": value})))
                .collect();
            json!({
                "id": Uuid::new_v5(&owner, format!("link-{index}").as_bytes()).to_string(),
                "when": {"op": "component.event", "source": "self", "component": link.component, "event": link.event},
                "do": [{
                    "op": "component.action",
                    "target": link.target.map(|id| id.to_string()),
                    "component": link.target_component,
                    "action": link.action,
                    "parameters": parameters,
                }],
            })
        })
        .collect();
    json!({"schemaVersion": LOGIC_SCHEMA_VERSION, "variables": [], "rules": rules})
}

/// The links a sheet is equivalent to, when every rule has the shape of a
/// link: an event of `self`, no condition, one behavior action with
/// literal parameters. `None` otherwise.
pub fn links_from_rules(sheet: &Value) -> Option<BindingsData> {
    let rules = sheet.get("rules")?.as_array()?;
    let links = rules
        .iter()
        .map(|rule| {
            let when = rule.get("when")?;
            let [action] = rule.get("do")?.as_array()?.as_slice() else {
                return None;
            };
            if rule.get("if").is_some()
                || rule.get("enabled") == Some(&Value::Bool(false))
                || rule
                    .get("once")
                    .is_some_and(|once| once != &Value::Bool(false))
                || when.get("op")? != "component.event"
                || when.get("source")? != "self"
                || action.get("op")? != "component.action"
            {
                return None;
            }
            let parameters = action
                .get("parameters")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .map(|(name, value)| Some((name.clone(), value.get("value")?.clone())))
                .collect::<Option<BTreeMap<_, _>>>()?;
            let target = match action.get("target")? {
                Value::Null => None,
                Value::String(id) => Some(Uuid::parse_str(id).ok()?),
                _ => return None,
            };
            Some(BindingData {
                component: when.get("component")?.as_str()?.to_owned(),
                event: when.get("event")?.as_str()?.to_owned(),
                target,
                target_component: action.get("component")?.as_str()?.to_owned(),
                action: action.get("action")?.as_str()?.to_owned(),
                parameters,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some(BindingsData { links })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOOR: &str = "00000000-0000-4000-8000-000000000001";
    const GAME: &str = "00000000-0000-4000-8000-000000000002";
    const OPEN: &str = "0a000000-0000-4000-8000-000000000001";
    const COUNT: &str = "0a000000-0000-4000-8000-000000000002";
    const RULE: &str = "0b000000-0000-4000-8000-000000000001";

    /// A door with a sheet, and the object whose score it raises.
    fn scene(sheet: Value) -> SceneFile {
        SceneFile::from_json(
            &json!({"schemaVersion": 2, "id": "scene-logic", "name": "Logic", "objects": [
                {"id": DOOR, "name": "Door", "parent": null, "active": true,
                 "components": {"Interactable": {}, "Logic": sheet}},
                {"id": GAME, "name": "Game", "parent": null, "active": true, "components": {"Score": {}}},
            ]})
            .to_string(),
        )
        .unwrap()
    }

    fn sheet(condition: Option<Value>, actions: Value) -> Value {
        let mut rule = json!({
            "id": RULE, "name": "Open",
            "when": {"op": "component.event", "source": "self", "component": "Interactable", "event": "interacted"},
            "do": actions,
        });
        if let Some(condition) = condition {
            rule["if"] = condition;
        }
        json!({"schemaVersion": 1,
            "variables": [
                {"id": OPEN, "name": "Open", "type": "bool", "default": false},
                {"id": COUNT, "name": "Count", "type": "int", "default": 0},
            ],
            "rules": [rule]})
    }

    fn messages(scene: &SceneFile) -> Vec<String> {
        problems(scene)
            .into_iter()
            .map(|p| format!("{}: {}", p.place, p.message))
            .collect()
    }

    #[test]
    fn a_door_that_opens_once_and_counts_has_no_problem() {
        let scene = scene(sheet(
            Some(json!({"op": "all", "items": [
                {"op": "compare", "left": {"variable": OPEN}, "operator": "eq", "right": {"value": false}},
                {"op": "not", "item": {"op": "compare", "left": {"variable": COUNT}, "operator": "ge", "right": {"value": 3}}},
            ]})),
            json!([
                {"op": "variable.set", "variable": OPEN, "value": {"value": true}},
                {"op": "variable.add", "variable": COUNT, "value": {"op": "math.multiply", "args": [{"value": 2}, {"value": 1}]}},
                {"op": "component.action", "target": GAME, "component": "Score", "action": "add",
                 "parameters": {"amount": {"variable": COUNT}}},
            ]),
        ));
        assert_eq!(messages(&scene), Vec::<String>::new());
    }

    #[test]
    fn a_literal_is_read_by_the_type_it_is_compared_with() {
        let mut value = sheet(
            Some(json!({"op": "all", "items": [
                {"op": "compare", "left": {"variable": "0a000000-0000-4000-8000-000000000003"}, "operator": "eq", "right": {"value": GAME}},
                {"op": "compare", "left": {"value": "models/key.glb"}, "operator": "ne", "right": {"variable": "0a000000-0000-4000-8000-000000000004"}},
                {"op": "compare", "left": {"variable": COUNT}, "operator": "lt", "right": {"value": 2.5}},
            ]})),
            json!([]),
        );
        value["variables"].as_array_mut().unwrap().extend([
            json!({"id": "0a000000-0000-4000-8000-000000000003", "name": "Holder", "type": "object", "default": null}),
            json!({"id": "0a000000-0000-4000-8000-000000000004", "name": "Key", "type": "asset", "default": "models/key.glb"}),
        ]);
        validate_sheet(&value).unwrap();
        assert_eq!(
            messages(&scene(value)),
            ["Rule “Open”, its condition: Expected a whole number, found the number 2.5."]
        );
    }

    #[test]
    fn an_unknown_operation_is_kept_and_reported() {
        let actions = json!([
            {"op": "camera.shake", "strength": 0.4},
            {"op": "variable.set", "variable": OPEN, "value": {"value": true}},
        ]);
        let value = sheet(None, actions.clone());
        validate_sheet(&value).unwrap();
        let scene = scene(value);
        assert_eq!(
            messages(&scene),
            [
                "Rule “Open”, action 1: “camera.shake” is an operation this version of Hydro does not know. It is kept as it is."
            ]
        );
        // The scene keeps it through a save.
        let again = SceneFile::from_json(&scene.to_json()).unwrap();
        assert_eq!(
            again.objects[0].components["Logic"]["rules"][0]["do"],
            actions
        );
        assert_eq!(
            problems(&again)[0].rule,
            Some(Uuid::parse_str(RULE).unwrap())
        );
    }

    #[test]
    fn wrong_types_and_broken_references_are_reported_in_words() {
        let ghost = "00000000-0000-4000-8000-0000000000ff";
        let scene = scene(sheet(
            Some(
                json!({"op": "compare", "left": {"variable": OPEN}, "operator": "lt", "right": {"value": 2}}),
            ),
            json!([
                {"op": "variable.set", "variable": OPEN, "value": {"value": "yes"}},
                {"op": "variable.add", "variable": OPEN, "value": {"value": 1}},
                {"op": "variable.set", "variable": ghost, "value": {"value": 1}},
                {"op": "component.action", "target": ghost, "component": "Score", "action": "add",
                 "parameters": {"amount": {"value": 1}}},
                {"op": "component.action", "target": "self", "component": "Score", "action": "add",
                 "parameters": {"amount": {"value": 1}}},
                {"op": "component.action", "target": GAME, "component": "Score", "action": "add",
                 "parameters": {"amount": {"variable": OPEN}}},
                {"op": "component.action", "target": GAME, "component": "Score", "action": "add",
                 "parameters": {"amount": {"op": "math.divide", "args": [{"value": 1}, {"value": 0}]}}},
                {"op": "compare", "left": {"value": 1}, "operator": "eq", "right": {"value": 1}},
            ]),
        ));
        assert_eq!(
            messages(&scene),
            [
                "Rule “Open”, its condition: Expected true or false, found the number 2.",
                "Rule “Open”, its condition: Only numbers can be ordered, not true or false.",
                "Rule “Open”, action 1: Expected true or false, found the text \"yes\".",
                "Rule “Open”, action 2: Only a number can be added to; this variable holds true or false.",
                "Rule “Open”, action 3: The variable was deleted. Choose another one.",
                "Rule “Open”, action 4: The object that acts was deleted. Choose another one.",
                "Rule “Open”, action 5: “Door” has no Score.",
                "Rule “Open”, action 6: Add › Amount: expected a number, found true or false.",
                "Rule “Open”, action 7: Division by zero.",
                "Rule “Open”, action 8: Compare cannot be used here.",
            ]
        );
    }

    #[test]
    fn a_broken_shape_refuses_the_file() {
        let base = sheet(None, json!([]));
        let mut cases = Vec::new();
        let mut future = base.clone();
        future["schemaVersion"] = json!(2);
        cases.push((future, "newer than this version of Hydro"));
        let mut twice = base.clone();
        twice["variables"][1]["id"] = json!(OPEN);
        cases.push((twice, "two variables have the id"));
        let mut wrong_default = base.clone();
        wrong_default["variables"][0]["default"] = json!(3);
        cases.push((
            wrong_default,
            "variable 1: its default: expected true or false",
        ));
        let mut no_op = base.clone();
        no_op["rules"][0]["do"] = json!([{"variable": OPEN}]);
        cases.push((no_op, "rule 1, action 1 names no operation"));
        for (value, words) in cases {
            let message = validate_sheet(&value).unwrap_err();
            assert!(message.contains(words), "{message}");
            let mut scene = scene(json!({}));
            scene.objects[0].components.insert("Logic".into(), value);
            assert!(
                SceneFile::from_json(&scene.to_json()).is_err(),
                "{words}: the file is refused"
            );
        }
        // A type this build does not know is kept and reported.
        let mut later = base.clone();
        later["variables"][0]["type"] = json!("list");
        validate_sheet(&later).unwrap();
        later["rules"][0]["do"] =
            json!([{"op": "variable.set", "variable": OPEN, "value": {"value": 1}}]);
        assert_eq!(
            messages(&scene(later)),
            [
                "Variable 1: “list” is not a type this version of Hydro knows.",
                "Rule “Open”, action 1: “Open” has a type this version of Hydro does not know.",
            ]
        );
        // Inside a step, a part without an operation is reported.
        let nested = sheet(
            Some(json!({"op": "not", "item": {"variable": OPEN}})),
            json!([]),
        );
        validate_sheet(&nested).unwrap();
        assert_eq!(
            messages(&scene(nested)),
            ["Rule “Open”, its condition: This step names no operation."]
        );
    }

    #[test]
    fn links_become_rules_one_each_and_come_back_unchanged() {
        let links: BindingsData = serde_json::from_value(json!({"links": [
            {"component": "Interactable", "event": "interacted", "target": GAME,
             "targetComponent": "Score", "action": "add", "parameters": {"amount": 5}},
            {"component": "Interactable", "event": "interacted", "target": null,
             "targetComponent": "Score", "action": "reset"},
        ]}))
        .unwrap();
        let door = Uuid::parse_str(DOOR).unwrap();
        let rules = rules_from_links(door, &links);
        validate_sheet(&rules).unwrap();
        assert_eq!(rules["rules"].as_array().unwrap().len(), 2);
        assert_eq!(
            rules,
            rules_from_links(door, &links),
            "the same links give the same sheet"
        );
        assert_eq!(links_from_rules(&rules), Some(links));
        // The first rule is a valid rule of the scene; the second keeps its
        // empty target and says so, as the link did.
        let found = messages(&scene(rules));
        assert_eq!(found, ["Rule 2, action 1: Choose the object that acts."]);
        // A rule a link cannot say has no link form.
        let with_condition = sheet(
            Some(
                json!({"op": "compare", "left": {"variable": OPEN}, "operator": "eq", "right": {"value": true}}),
            ),
            json!([]),
        );
        assert_eq!(links_from_rules(&with_condition), None);
    }

    #[test]
    fn a_prefab_copy_points_its_rules_at_its_own_objects() {
        use crate::PrefabFile;
        let child = "00000000-0000-4000-8000-000000000003";
        let rule = |target: &str| {
            json!({"id": Uuid::new_v4().to_string(),
                "when": {"op": "component.event", "source": "self", "component": "Interactable", "event": "interacted"},
                "do": [{"op": "component.action", "target": target, "component": "Score", "action": "add",
                        "parameters": {"amount": {"value": 1}}}]})
        };
        let mut scene = scene(json!({"rules": [rule(child), rule(GAME), rule("self")]}));
        let mut counter = SceneObject::new("Counter");
        counter.id = Uuid::parse_str(child).unwrap();
        counter.parent = Some(Uuid::parse_str(DOOR).unwrap());
        counter.components.insert("Score".into(), json!({}));
        scene.objects.push(counter);

        let (prefab, extraction) =
            PrefabFile::from_scene(&scene, Uuid::parse_str(DOOR).unwrap()).unwrap();
        assert_eq!(
            extraction.cleared,
            ["Door › Logic"],
            "the target outside the prefab is emptied"
        );
        let copy = prefab.instantiate(None, [0.0; 3]);
        let targets: Vec<Value> = copy[0].components["Logic"]["rules"]
            .as_array()
            .unwrap()
            .iter()
            .map(|rule| rule["do"][0]["target"].clone())
            .collect();
        assert_eq!(
            targets,
            [json!(copy[1].id.to_string()), Value::Null, json!("self")]
        );
    }

    #[test]
    fn values_compute_compare_and_refuse_what_would_break() {
        let sheet = sheet(None, json!([]));
        let mut values = Values::new(&sheet);
        let open = json!(OPEN);
        let count = json!(COUNT);
        assert_eq!(
            values.get(Uuid::parse_str(OPEN).unwrap()),
            Some(&json!(false))
        );
        values.set(Some(&open), json!(true)).unwrap();
        values.add(Some(&count), json!(2)).unwrap();
        let sum = json!({"op": "math.multiply", "args": [{"variable": COUNT}, {"value": 3}]});
        assert_eq!(values.eval(&sum).unwrap(), json!(6));
        let half = json!({"op": "math.divide", "args": [{"variable": COUNT}, {"value": 4}]});
        assert_eq!(values.eval(&half).unwrap(), json!(0.5));
        let holds = json!({"op": "all", "items": [
            {"op": "compare", "left": {"variable": OPEN}, "operator": "eq", "right": {"value": true}},
            {"op": "not", "item": {"op": "compare", "left": {"variable": COUNT}, "operator": "gt", "right": {"value": 2.5}}},
        ]});
        assert!(values.test(&holds).unwrap());
        // What would break the game is an error, never a panic.
        let by_zero = json!({"op": "math.divide", "args": [{"value": 1}, {"op": "math.subtract", "args": [{"variable": COUNT}, {"value": 2}]}]});
        assert_eq!(values.eval(&by_zero).unwrap_err(), "Division by zero.");
        let huge = json!({"op": "math.multiply", "args": [{"value": i64::MAX}, {"value": 2}]});
        assert_eq!(
            values.eval(&huge).unwrap_err(),
            "A whole number went past its limits."
        );
        assert!(values.set(Some(&open), json!(3)).is_err());
        assert!(values.add(Some(&open), json!(1)).is_err());
        assert!(
            values.set(Some(&json!(RULE)), json!(1)).is_err(),
            "no such variable"
        );
    }

    #[test]
    fn custom_events_and_wait_are_checked() {
        let event = "0c000000-0000-4000-8000-000000000001";
        let mut value = sheet(
            None,
            json!([
                {"op": "wait", "seconds": {"value": -1}},
                {"op": "wait", "seconds": {"variable": OPEN}},
                {"op": "wait", "seconds": {"value": 1}, "clock": "real"},
                {"op": "wait", "seconds": {"value": 1}, "clock": "wall"},
                {"op": "event.send", "target": "self", "event": event},
                {"op": "event.send", "target": GAME, "event": event},
                {"op": "event.send", "target": "self", "event": "0c000000-0000-4000-8000-0000000000ff"},
            ]),
        );
        value["events"] = json!([{"id": event, "name": "Opened"}]);
        value["rules"][0]["when"] =
            json!({"op": "event.received", "event": "0c000000-0000-4000-8000-0000000000ee"});
        validate_sheet(&value).unwrap();
        assert_eq!(
            messages(&scene(value.clone())),
            [
                "Rule “Open”, its event: This custom event was deleted. Choose another one.",
                "Rule “Open”, action 1: Wait cannot last less than zero seconds.",
                "Rule “Open”, action 2: Wait takes a number of seconds, not true or false.",
                "Rule “Open”, action 4: Choose the clock of Wait: Game Time or Real Time.",
                "Rule “Open”, action 6: “Game” has no rules to receive it.",
                "Rule “Open”, action 7: “Door” does not receive this event. Choose another one.",
            ]
        );
        let mut twice = value.clone();
        twice["events"] = json!([{"id": event, "name": "A"}, {"id": event, "name": "B"}]);
        assert!(
            validate_sheet(&twice)
                .unwrap_err()
                .contains("two events have the id")
        );
    }

    #[test]
    fn a_tag_target_is_checked_without_an_object_and_has_no_link_form() {
        let act = |target: Value, component: &str, action: &str| {
            json!({"op": "component.action", "target": target, "component": component,
                   "action": action, "parameters": {}})
        };
        let value = sheet(
            None,
            json!([
                act(json!({"tag": "enemy"}), "Transform", "activate"),
                act(json!({"tag": "nobody has it"}), "Score", "reset"),
                act(json!({"tag": ""}), "Transform", "activate"),
                act(json!({"tag": 3}), "Transform", "activate"),
                act(json!({"tag": "enemy"}), "Transform", "fly"),
            ]),
        );
        validate_sheet(&value).unwrap();
        assert_eq!(
            messages(&scene(value.clone())),
            [
                "Rule “Open”, action 3: Choose the tag of the objects that act.",
                "Rule “Open”, action 4: Choose the tag of the objects that act.",
                "Rule “Open”, action 5: Transform has no action named “fly”.",
            ]
        );
        let one = sheet(
            None,
            json!([act(json!({"tag": "enemy"}), "Transform", "activate")]),
        );
        assert_eq!(links_from_rules(&one), None, "a tag has no link form");
    }

    #[test]
    fn a_prefab_keeps_the_tags_and_the_tag_targets_of_its_objects() {
        use crate::PrefabFile;
        let mut scene = scene(sheet(
            None,
            json!([{"op": "component.action", "target": {"tag": "lamp"}, "component": "Transform",
                    "action": "activate", "parameters": {}}]),
        ));
        scene.objects[0].components.insert(
            crate::tags::TAGS_COMPONENT.into(),
            json!({"names": ["lamp"]}),
        );
        let (prefab, extraction) =
            PrefabFile::from_scene(&scene, Uuid::parse_str(DOOR).unwrap()).unwrap();
        assert!(extraction.cleared.is_empty());
        let copy = prefab.instantiate(None, [0.0; 3]);
        assert_eq!(copy[0].components["Tags"], json!({"names": ["lamp"]}));
        assert_eq!(
            copy[0].components["Logic"]["rules"][0]["do"][0]["target"],
            json!({"tag": "lamp"})
        );
    }

    #[test]
    fn triggers_start_and_unavailable_operations_are_checked() {
        let mut value = sheet(
            None,
            json!([{"op": "audio.play", "sound": "sounds/door.ogg"}, {"op": "variable.set", "variable": OPEN, "value": {"value": true}}]),
        );
        value["rules"][0]["when"] = json!({"op": "trigger.entered", "source": "self"});
        let rule = value["rules"][0].clone();
        let mut start = rule.clone();
        start["id"] = json!("0b000000-0000-4000-8000-000000000002");
        start["name"] = json!("Start");
        start["when"] = json!({"op": "object.started"});
        start["do"] = json!([]);
        let mut exit = start.clone();
        exit["id"] = json!("0b000000-0000-4000-8000-000000000003");
        exit["name"] = json!("Leave");
        exit["when"] = json!({"op": "trigger.exited", "source": GAME});
        value["rules"].as_array_mut().unwrap().extend([start, exit]);
        validate_sheet(&value).unwrap();
        let mut found = scene(value.clone());
        assert_eq!(
            messages(&found),
            [
                "Rule “Open”, its event: “Door” has no Collider.",
                "Rule “Open”, action 1: Play Sound is not available in this version of Hydro: it has no audio yet.",
                "Rule “Leave”, its event: “Game” has no Collider.",
            ]
        );
        found.objects[0].components.insert(
            "Collider".into(),
            json!({"shape": {"box": {"size": [1, 1, 1]}}, "sensor": true}),
        );
        found.objects[1].components.insert(
            "Collider".into(),
            json!({"shape": {"box": {"size": [1, 1, 1]}}}),
        );
        assert_eq!(
            messages(&found),
            [
                "Rule “Open”, action 1: Play Sound is not available in this version of Hydro: it has no audio yet.",
                "Rule “Leave”, its event: The Collider of “Game” is solid: tick Sensor to make it a trigger.",
            ]
        );
        // Its fields are kept as they are.
        let again = SceneFile::from_json(&found.to_json()).unwrap();
        assert_eq!(
            again.objects[0].components["Logic"]["rules"][0]["do"][0],
            json!({"op": "audio.play", "sound": "sounds/door.ogg"})
        );
        assert!(available_operations().all(|info| info.id != "audio.play"));
    }

    #[test]
    fn key_events_name_a_key_action_and_a_game_state() {
        let mut value = sheet(None, json!([]));
        value["rules"][0]["when"] = json!({"op": "input.pressed", "action": "pause"});
        let mut rules = vec![value["rules"][0].clone()];
        for (number, when) in [
            json!({"op": "input.released", "action": "jump", "while": "always"}),
            json!({"op": "input.pressed"}),
            json!({"op": "input.pressed", "action": "fire"}),
            json!({"op": "input.released", "action": "jump", "while": "sometimes"}),
        ]
        .into_iter()
        .enumerate()
        {
            let mut rule = rules[0].clone();
            rule["id"] = json!(format!("0c000000-0000-4000-8000-00000000000{number}"));
            rule["name"] = json!(format!("Key {}", number + 2));
            rule["when"] = when;
            rules.push(rule);
        }
        value["rules"] = json!(rules);
        validate_sheet(&value).unwrap();
        assert_eq!(
            messages(&scene(value)),
            [
                "Rule “Key 3”, its event: Choose the key action.",
                "Rule “Key 4”, its event: “fire” is not a key action. Choose another one.",
                "Rule “Key 5”, its event: Choose when the key counts: while the game runs, while it is paused, or always.",
            ]
        );
        assert_eq!(KEY_EVENT_STATES[0].0, "running", "the default comes first");
    }

    #[test]
    fn trigger_filters_and_once_are_checked() {
        let mut value = sheet(None, json!([]));
        let mut rules = Vec::new();
        for (number, (when, once)) in [
            (json!({"op": "trigger.entered", "source": "self", "affects": "player", "tag": "key"}), json!(true)),
            (json!({"op": "trigger.exited", "source": "self", "affects": "monsters"}), json!(false)),
            (json!({"op": "trigger.entered", "source": "self", "tag": ""}), json!("yes")),
        ]
        .into_iter()
        .enumerate()
        {
            let mut rule = value["rules"][0].clone();
            rule["id"] = json!(format!("0c000000-0000-4000-8000-00000000001{number}"));
            rule["name"] = json!(format!("Zone {}", number + 1));
            rule["when"] = when;
            rule["once"] = once;
            rules.push(rule);
        }
        value["rules"] = json!(rules);
        validate_sheet(&value).unwrap();
        let mut found = scene(value.clone());
        found.objects[0].components.insert(
            "Collider".into(),
            json!({"shape": {"box": {"size": [1, 1, 1]}}, "sensor": true}),
        );
        assert_eq!(
            messages(&found),
            [
                "Rule “Zone 2”, its event: Choose what the trigger reacts to: anything, the player or enemies.",
                "Rule “Zone 3”: Once is on or off.",
                "Rule “Zone 3”, its event: Choose the tag of the objects the trigger reacts to.",
            ]
        );

        // A rule that runs once has no link form: as a link it would run
        // every time.
        let links: BindingsData = serde_json::from_value(json!({"links": [
            {"component": "Interactable", "event": "interacted", "target": GAME,
             "targetComponent": "Score", "action": "reset"},
        ]}))
        .unwrap();
        let mut link = rules_from_links(Uuid::parse_str(DOOR).unwrap(), &links);
        assert!(links_from_rules(&link).is_some());
        link["rules"][0]["once"] = json!(true);
        assert_eq!(links_from_rules(&link), None);
        link["rules"][0]["once"] = json!(false);
        assert!(links_from_rules(&link).is_some());
    }

    #[test]
    fn every_operation_has_one_id() {
        let ids: HashSet<_> = operations().iter().map(|info| info.id).collect();
        assert_eq!(ids.len(), operations().len());
    }
}
