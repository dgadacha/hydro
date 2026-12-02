//! What the editor needs to know about a model file without loading it:
//! the names of its animations.

use serde_json::Value;

/// The names of the animations of a glTF model, binary (`.glb`) or text
/// (`.gltf`), in file order. An animation without a name is called
/// `Animation <n>`, as the engine names it when it loads the file.
pub fn animation_names(bytes: &[u8]) -> Result<Vec<String>, String> {
    let json: Value = if bytes.starts_with(b"glTF") {
        serde_json::from_slice(glb_json(bytes)?).map_err(|e| format!("not a glTF model: {e}"))?
    } else {
        serde_json::from_slice(bytes).map_err(|e| format!("not a glTF model: {e}"))?
    };
    let animations = json
        .get("animations")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    Ok(animations
        .iter()
        .enumerate()
        .map(|(index, animation)| {
            animation
                .get("name")
                .and_then(Value::as_str)
                .filter(|name| !name.is_empty())
                .map_or_else(|| format!("Animation{index}"), str::to_owned)
        })
        .collect())
}

/// The JSON chunk of a binary glTF: a 12 byte header, then chunks of
/// (length, type, data); the first one is the JSON.
fn glb_json(bytes: &[u8]) -> Result<&[u8], String> {
    let word = |at: usize| -> Result<u32, String> {
        bytes
            .get(at..at + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .ok_or_else(|| "the model file is cut short".to_owned())
    };
    if word(4)? != 2 {
        return Err("only glTF 2 models are supported".into());
    }
    let length = word(12)? as usize;
    if word(16)? != 0x4E4F_534A {
        return Err("the model file has no JSON chunk".into());
    }
    bytes
        .get(20..20 + length)
        .ok_or_else(|| "the model file is cut short".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A binary glTF holding `json` and nothing else.
    fn glb(json: &str) -> Vec<u8> {
        let mut chunk = json.as_bytes().to_vec();
        while !chunk.len().is_multiple_of(4) {
            chunk.push(b' ');
        }
        let mut out = b"glTF".to_vec();
        out.extend(2u32.to_le_bytes());
        out.extend(((12 + 8 + chunk.len()) as u32).to_le_bytes());
        out.extend((chunk.len() as u32).to_le_bytes());
        out.extend(b"JSON");
        out.extend(chunk);
        out
    }

    #[test]
    fn names_come_in_file_order_and_unnamed_ones_get_a_number() {
        let json = r#"{"asset": {"version": "2.0"}, "animations": [{"name": "Idle"}, {}, {"name": "Walk"}]}"#;
        let names = vec![
            "Idle".to_owned(),
            "Animation1".to_owned(),
            "Walk".to_owned(),
        ];
        assert_eq!(animation_names(&glb(json)).unwrap(), names);
        assert_eq!(
            animation_names(json.as_bytes()).unwrap(),
            names,
            ".gltf too"
        );
    }

    #[test]
    fn a_model_without_animations_or_a_broken_file() {
        assert!(
            animation_names(&glb(r#"{"asset": {"version": "2.0"}}"#))
                .unwrap()
                .is_empty()
        );
        assert!(animation_names(b"glTF\x02\x00").is_err());
        assert!(animation_names(b"not a model").is_err());
    }
}
