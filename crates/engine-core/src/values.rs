//! The value types of Hydro (ADR 0007).
//!
//! A value on disk carries no type: what declares it says how to read it, a
//! catalog field, an action parameter, later a Logic variable or a prefab
//! parameter. Reading refuses a wrong type with a message and never converts
//! silently. A value whose declaration is unknown is kept as it is.

use serde::Serialize;
use serde_json::{Number, Value};
use uuid::Uuid;

use crate::assets::AssetRef;

/// The largest integer an `int` holds, 2^53 − 1. Studio carries numbers as
/// `Double`, which is exact up to there and no further.
pub const MAX_INT: i64 = (1 << 53) - 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ValueType {
    Bool,
    /// A whole number from −(2^53 − 1) to 2^53 − 1.
    Int,
    /// A finite number.
    Float,
    Text,
    Vector2,
    Vector3,
    /// A quaternion `[x, y, z, w]`.
    Rotation,
    /// `[r, g, b]` or `[r, g, b, a]`, each from 0 to 1.
    Color,
    /// One of the values its declaration lists.
    Choice,
    /// An object of the scene, by its identifier, or `null`.
    Object,
    /// An asset of the project: see [`AssetRef`].
    Asset,
    /// One of several shapes, `{"<shape>": {…}}`, each shape typed by its
    /// own declared fields.
    Variant,
}

/// A value read with its type.
#[derive(Debug, Clone, PartialEq)]
pub enum TypedValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    Vector2([f64; 2]),
    Vector3([f64; 3]),
    Rotation([f64; 4]),
    Color { rgba: [f64; 4], alpha: bool },
    Choice(String),
    Object(Option<Uuid>),
    Asset(AssetRef),
    Variant(String, Value),
}

impl ValueType {
    pub const ALL: [ValueType; 12] = [
        Self::Bool,
        Self::Int,
        Self::Float,
        Self::Text,
        Self::Vector2,
        Self::Vector3,
        Self::Rotation,
        Self::Color,
        Self::Choice,
        Self::Object,
        Self::Asset,
        Self::Variant,
    ];

    /// The name files and the catalog use.
    pub fn name(self) -> &'static str {
        match self {
            Self::Bool => "bool",
            Self::Int => "int",
            Self::Float => "float",
            Self::Text => "text",
            Self::Vector2 => "vector2",
            Self::Vector3 => "vector3",
            Self::Rotation => "rotation",
            Self::Color => "color",
            Self::Choice => "choice",
            Self::Object => "object",
            Self::Asset => "asset",
            Self::Variant => "variant",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// Reads `value` as this type, or says what is wrong in words.
    pub fn parse(self, value: &Value) -> Result<TypedValue, String> {
        let wrong = || {
            Err(format!(
                "expected {}, found {}",
                self.describe(),
                describe(value)
            ))
        };
        match self {
            Self::Bool => value.as_bool().map(TypedValue::Bool).map_or_else(wrong, Ok),
            Self::Int => match value.as_i64() {
                Some(n) if (-MAX_INT..=MAX_INT).contains(&n) => Ok(TypedValue::Int(n)),
                Some(_) => Err(format!(
                    "{} is out of range: a whole number goes from -{MAX_INT} to {MAX_INT}",
                    describe(value)
                )),
                None if value.is_u64() => Err(format!(
                    "{} is out of range: a whole number goes from -{MAX_INT} to {MAX_INT}",
                    describe(value)
                )),
                None => wrong(),
            },
            Self::Float => match value.as_f64() {
                Some(n) if n.is_finite() => Ok(TypedValue::Float(n)),
                _ => wrong(),
            },
            Self::Text => value
                .as_str()
                .map(|t| TypedValue::Text(t.to_owned()))
                .map_or_else(wrong, Ok),
            Self::Choice => value
                .as_str()
                .map(|t| TypedValue::Choice(t.to_owned()))
                .map_or_else(wrong, Ok),
            Self::Vector2 => numbers::<2>(value)
                .map(TypedValue::Vector2)
                .map_or_else(wrong, Ok),
            Self::Vector3 => numbers::<3>(value)
                .map(TypedValue::Vector3)
                .map_or_else(wrong, Ok),
            Self::Rotation => numbers::<4>(value)
                .map(TypedValue::Rotation)
                .map_or_else(wrong, Ok),
            Self::Color => {
                let rgba = match (numbers::<3>(value), numbers::<4>(value)) {
                    (Some([r, g, b]), _) => Some(([r, g, b, 1.0], false)),
                    (_, Some(rgba)) => Some((rgba, true)),
                    _ => None,
                };
                match rgba {
                    Some((rgba, alpha)) if rgba.iter().all(|c| (0.0..=1.0).contains(c)) => {
                        Ok(TypedValue::Color { rgba, alpha })
                    }
                    Some(_) => Err(format!(
                        "a color goes from 0 to 1, found {}",
                        describe(value)
                    )),
                    None => wrong(),
                }
            }
            Self::Object => match value {
                Value::Null => Ok(TypedValue::Object(None)),
                Value::String(text) if text.is_empty() => Ok(TypedValue::Object(None)),
                Value::String(text) => Uuid::parse_str(text)
                    .map(|id| TypedValue::Object(Some(id)))
                    .map_err(|_| {
                        format!("expected {}, found {}", self.describe(), describe(value))
                    }),
                _ => wrong(),
            },
            Self::Asset => AssetRef::from_json(value).map(TypedValue::Asset),
            Self::Variant => match value {
                Value::Object(fields) if fields.len() == 1 => {
                    let (shape, data) = fields.iter().next().expect("one field");
                    Ok(TypedValue::Variant(shape.clone(), data.clone()))
                }
                _ => wrong(),
            },
        }
    }

    /// Checks `value` without keeping it.
    pub fn check(self, value: &Value) -> Result<(), String> {
        self.parse(value).map(drop)
    }

    fn describe(self) -> &'static str {
        match self {
            Self::Bool => "true or false",
            Self::Int => "a whole number",
            Self::Float => "a number",
            Self::Text | Self::Choice => "a text",
            Self::Vector2 => "two numbers",
            Self::Vector3 => "three numbers",
            Self::Rotation => "four numbers (a rotation)",
            Self::Color => "a color of three or four numbers",
            Self::Object => "an object of the scene",
            Self::Asset => "an asset",
            Self::Variant => "one shape, as {\"<shape>\": {…}}",
        }
    }
}

impl TypedValue {
    pub fn value_type(&self) -> ValueType {
        match self {
            Self::Bool(_) => ValueType::Bool,
            Self::Int(_) => ValueType::Int,
            Self::Float(_) => ValueType::Float,
            Self::Text(_) => ValueType::Text,
            Self::Vector2(_) => ValueType::Vector2,
            Self::Vector3(_) => ValueType::Vector3,
            Self::Rotation(_) => ValueType::Rotation,
            Self::Color { .. } => ValueType::Color,
            Self::Choice(_) => ValueType::Choice,
            Self::Object(_) => ValueType::Object,
            Self::Asset(_) => ValueType::Asset,
            Self::Variant(..) => ValueType::Variant,
        }
    }

    /// The value as a file stores it.
    pub fn to_json(&self) -> Value {
        fn list(values: &[f64]) -> Value {
            Value::Array(values.iter().map(|&n| float(n)).collect())
        }
        match self {
            Self::Bool(b) => Value::Bool(*b),
            Self::Int(n) => Value::from(*n),
            Self::Float(n) => float(*n),
            Self::Text(t) | Self::Choice(t) => Value::String(t.clone()),
            Self::Vector2(v) => list(v),
            Self::Vector3(v) => list(v),
            Self::Rotation(v) => list(v),
            Self::Color { rgba, alpha } => list(if *alpha { &rgba[..] } else { &rgba[..3] }),
            Self::Object(None) => Value::Null,
            Self::Object(Some(id)) => Value::String(id.to_string()),
            Self::Asset(reference) => reference.to_json(),
            Self::Variant(shape, data) => {
                let mut fields = serde_json::Map::new();
                fields.insert(shape.clone(), data.clone());
                Value::Object(fields)
            }
        }
    }
}

fn float(n: f64) -> Value {
    Number::from_f64(n).map_or(Value::Null, Value::Number)
}

fn numbers<const N: usize>(value: &Value) -> Option<[f64; N]> {
    let items = value.as_array()?;
    if items.len() != N {
        return None;
    }
    let mut out = [0.0; N];
    for (slot, item) in out.iter_mut().zip(items) {
        *slot = item.as_f64().filter(|n| n.is_finite())?;
    }
    Some(out)
}

/// A value in a few words, for messages.
pub fn describe(value: &Value) -> String {
    match value {
        Value::Null => "nothing (null)".into(),
        Value::Bool(b) => format!("{b}"),
        Value::Number(n) => format!("the number {n}"),
        Value::String(t) => format!("the text \"{}\"", t.chars().take(40).collect::<String>()),
        Value::Array(items) => format!(
            "a list of {} item{}",
            items.len(),
            if items.len() == 1 { "" } else { "s" }
        ),
        Value::Object(_) => "a group of fields".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// One value of each type, in the form a file stores it.
    pub(crate) fn samples() -> Vec<(ValueType, Value)> {
        vec![
            (ValueType::Bool, json!(true)),
            (ValueType::Int, json!(MAX_INT)),
            (ValueType::Int, json!(-MAX_INT)),
            (ValueType::Float, json!(0.1)),
            (ValueType::Float, json!(-2.5e-7)),
            (ValueType::Text, json!("Wave 3 — 10 zombies")),
            (ValueType::Vector2, json!([1.5, -2.0])),
            (ValueType::Vector3, json!([0.1, 2.0, -3.25])),
            (
                ValueType::Rotation,
                json!([
                    0.0,
                    std::f64::consts::FRAC_1_SQRT_2,
                    0.0,
                    std::f64::consts::FRAC_1_SQRT_2
                ]),
            ),
            (ValueType::Color, json!([1.0, 0.5, 0.0])),
            (ValueType::Color, json!([1.0, 0.5, 0.0, 0.25])),
            (ValueType::Choice, json!("walk")),
            (
                ValueType::Object,
                json!("6a1f0c3e-9a41-4f1c-8b55-2d7f0e3a9b10"),
            ),
            (ValueType::Object, json!(null)),
            (ValueType::Asset, json!("models/gem.glb")),
            (
                ValueType::Asset,
                json!({"asset": "0b6e1f0e-8a52-4c0f-9a43-5d1d7f3f2c11", "path": "models/gem.glb"}),
            ),
            (
                ValueType::Variant,
                json!({"box": {"size": [1.0, 2.0, 1.0]}}),
            ),
        ]
    }

    #[test]
    fn every_type_round_trips_through_text() {
        for (kind, value) in samples() {
            let typed = kind
                .parse(&value)
                .unwrap_or_else(|e| panic!("{kind:?} {value}: {e}"));
            assert_eq!(typed.value_type(), kind);
            let text = serde_json::to_string(&typed.to_json()).unwrap();
            let again: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(again, value, "{kind:?} keeps its written form");
            assert_eq!(kind.parse(&again).unwrap(), typed);
        }
        let covered: std::collections::HashSet<_> = samples().into_iter().map(|(k, _)| k).collect();
        assert_eq!(
            covered.len(),
            ValueType::ALL.len(),
            "a sample for every type"
        );
    }

    #[test]
    fn a_wrong_type_is_refused_with_what_was_expected_and_found() {
        for (kind, value, words) in [
            (
                ValueType::Bool,
                json!(1),
                "expected true or false, found the number 1",
            ),
            (
                ValueType::Int,
                json!(3.5),
                "expected a whole number, found the number 3.5",
            ),
            (
                ValueType::Int,
                json!(3.0),
                "expected a whole number, found the number 3.0",
            ),
            (
                ValueType::Int,
                json!("3"),
                "expected a whole number, found the text \"3\"",
            ),
            (ValueType::Int, json!(MAX_INT + 1), "out of range"),
            (ValueType::Int, json!(u64::MAX), "out of range"),
            (
                ValueType::Float,
                json!("1"),
                "expected a number, found the text \"1\"",
            ),
            (ValueType::Float, json!(null), "found nothing (null)"),
            (ValueType::Text, json!(4), "expected a text"),
            (
                ValueType::Vector3,
                json!([1.0, 2.0]),
                "expected three numbers, found a list of 2 items",
            ),
            (
                ValueType::Vector3,
                json!([1.0, "2", 3.0]),
                "expected three numbers",
            ),
            (
                ValueType::Color,
                json!([2.0, 0.0, 0.0]),
                "a color goes from 0 to 1",
            ),
            (
                ValueType::Object,
                json!("cube"),
                "expected an object of the scene",
            ),
            (
                ValueType::Variant,
                json!({"box": {}, "sphere": {}}),
                "expected one shape",
            ),
            (ValueType::Asset, json!(5), "an asset reference is a path"),
        ] {
            let message = kind.parse(&value).unwrap_err();
            assert!(message.contains(words), "{kind:?} {value}: {message}");
        }
    }

    #[test]
    fn a_whole_number_is_a_float_but_not_the_reverse() {
        assert_eq!(
            ValueType::Float.parse(&json!(1)).unwrap(),
            TypedValue::Float(1.0)
        );
        assert!(ValueType::Int.parse(&json!(1.0)).is_err());
    }

    #[test]
    fn names_are_stable_and_unique() {
        let names: Vec<_> = ValueType::ALL.iter().map(|k| k.name()).collect();
        assert_eq!(
            names,
            [
                "bool", "int", "float", "text", "vector2", "vector3", "rotation", "color",
                "choice", "object", "asset", "variant"
            ]
        );
        for kind in ValueType::ALL {
            assert_eq!(ValueType::from_name(kind.name()), Some(kind));
            assert_eq!(serde_json::to_value(kind).unwrap(), json!(kind.name()));
        }
    }
}
