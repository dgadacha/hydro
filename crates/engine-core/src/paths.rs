//! Asset and scene paths stored in project files.

/// Checks a path stored in a project file: relative to the project, written
/// with forward slashes, and unable to leave the project folder.
pub fn validate_relative(path: &str) -> Result<(), String> {
    if path.is_empty() {
        return Err("path is empty".into());
    }
    if path.contains('\\') {
        return Err(format!("{path}: use forward slashes"));
    }
    if path.starts_with('/') || path.contains(':') {
        return Err(format!("{path}: absolute paths are not allowed"));
    }
    for part in path.split('/') {
        match part {
            "" => return Err(format!("{path}: empty path segment")),
            "." | ".." => return Err(format!("{path}: '{part}' segments are not allowed")),
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::validate_relative;

    #[test]
    fn accepts_normalized_relative_paths() {
        assert!(validate_relative("models/gem.glb").is_ok());
        assert!(validate_relative("scenes/Main.scene.json").is_ok());
    }

    #[test]
    fn rejects_paths_that_escape_or_are_not_portable() {
        for bad in [
            "",
            "/etc/passwd",
            "C:/Windows/x.glb",
            "../secret.glb",
            "models/../../x.glb",
            "models//x.glb",
            "./x.glb",
            "models\\x.glb",
        ] {
            assert!(
                validate_relative(bad).is_err(),
                "{bad:?} should be rejected"
            );
        }
    }
}
