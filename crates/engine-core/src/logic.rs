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
}

const OPERATIONS: &[OperationInfo] = &[
    OperationInfo {
        id: "component.event",
        kind: OperationKind::Event,
        title: "Behavior Event",
    },
    OperationInfo {
        id: "compare",
        kind: OperationKind::Condition,
        title: "Compare",
    },
    OperationInfo {
        id: "all",
        kind: OperationKind::Condition,
        title: "All Of",
    },
    OperationInfo {
        id: "any",
        kind: OperationKind::Condition,
        title: "Any Of",
    },
    OperationInfo {
        id: "not",
        kind: OperationKind::Condition,
        title: "Not",
    },
    OperationInfo {
        id: "component.action",
        kind: OperationKind::Action,
        title: "Behavior Action",
    },
    OperationInfo {
        id: "variable.set",
        kind: OperationKind::Action,
        title: "Set Variable",
    },
    OperationInfo {
        id: "variable.add",
        kind: OperationKind::Action,
        title: "Add to Variable",
    },
    OperationInfo {
        id: "math.add",
        kind: OperationKind::Expression,
        title: "Add",
    },
    OperationInfo {
        id: "math.subtract",
        kind: OperationKind::Expression,
        title: "Subtract",
    },
    OperationInfo {
        id: "math.multiply",
        kind: OperationKind::Expression,
        title: "Multiply",
    },
    OperationInfo {
        id: "math.divide",
        kind: OperationKind::Expression,
        title: "Divide",
    },
];

/// Every operation this build understands.
pub fn operations() -> &'static [OperationInfo] {
    OPERATIONS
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
        if self.known(node, OperationKind::Event).is_none() {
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
                let Some(target) = self.object_of(node.get("target"), "acts") else {
                    return;
                };
                let component = text(node, "component");
                let action = text(node, "action");
                if !target.components.contains_key(component) {
                    self.report(format!("“{}” has no {}.", target.name, title(component)));
                    return;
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
        match id.and_then(|id| self.variables.get(&id)) {
            Some((_, kind)) => *kind,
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
        assert_eq!(
            messages(&scene(later)),
            ["Variable 1: “list” is not a type this version of Hydro knows."]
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
    fn every_operation_has_one_id() {
        let ids: HashSet<_> = operations().iter().map(|info| info.id).collect();
        assert_eq!(ids.len(), operations().len());
    }
}
