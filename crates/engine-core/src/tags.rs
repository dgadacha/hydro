//! Tags: names that group objects, so that a rule can act on all of them
//! (ADR 0011). They live in the `Tags` component: `{"names": ["enemy"]}`.

use std::collections::BTreeSet;

use serde_json::Value;

/// Key of the component that holds an object's tags.
pub const TAGS_COMPONENT: &str = "Tags";

/// Longest tag name, in characters.
pub const MAX_TAG_LENGTH: usize = 64;

/// Why `name` is not a tag name, if it is not one.
pub fn tag_problem(name: &str) -> Option<String> {
    if name.is_empty() {
        Some("a tag has no name".into())
    } else if name.chars().count() > MAX_TAG_LENGTH {
        Some(format!(
            "the tag “{name}” is longer than {MAX_TAG_LENGTH} characters"
        ))
    } else if name.trim() != name {
        Some(format!("the tag “{name}” starts or ends with a space"))
    } else {
        None
    }
}

/// Checks the shape of a `Tags` component.
pub fn validate_tags(value: &Value) -> Result<(), String> {
    let names = match value.get("names") {
        None => return Ok(()),
        Some(Value::Array(names)) => names,
        Some(_) => return Err("names must be a list".into()),
    };
    for name in names {
        let Some(name) = name.as_str() else {
            return Err("a tag must be text".into());
        };
        if let Some(problem) = tag_problem(name) {
            return Err(problem);
        }
    }
    Ok(())
}

/// The names of a `Tags` component, each once. What is not a valid name is
/// left out.
pub fn tag_names(value: &Value) -> BTreeSet<String> {
    value
        .get("names")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|name| tag_problem(name).is_none())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::validate_component;
    use serde_json::json;

    #[test]
    fn tags_are_checked_and_read_once_each() {
        let good = json!({"names": ["enemy", "wave-1", "enemy"]});
        assert_eq!(validate_component(TAGS_COMPONENT, &good), Ok(()));
        assert_eq!(
            tag_names(&good).into_iter().collect::<Vec<_>>(),
            ["enemy", "wave-1"]
        );
        assert_eq!(validate_component(TAGS_COMPONENT, &json!({})), Ok(()));
        let long = "x".repeat(MAX_TAG_LENGTH + 1);
        for (value, expected) in [
            (json!({"names": "enemy"}), "names must be a list"),
            (json!({"names": [3]}), "a tag must be text"),
            (json!({"names": [""]}), "a tag has no name"),
            (
                json!({"names": [" enemy"]}),
                "the tag “ enemy” starts or ends with a space",
            ),
            (
                json!({"names": [long.clone()]}),
                &*format!("the tag “{long}” is longer than 64 characters"),
            ),
        ] {
            assert_eq!(
                validate_component(TAGS_COMPONENT, &value),
                Err(expected.to_owned())
            );
        }
        // Compared exactly.
        assert!(tag_names(&json!({"names": ["Enemy"]})).contains("Enemy"));
        assert!(!tag_names(&json!({"names": ["Enemy"]})).contains("enemy"));
    }
}
