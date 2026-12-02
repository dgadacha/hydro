//! `project.json`, the entry point of a project folder.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::paths::validate_relative;

pub const PROJECT_SCHEMA_VERSION: u32 = 1;
pub const PROJECT_FILE: &str = "project.json";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectFile {
    pub schema_version: u32,
    pub name: String,
    /// Scene opened first, relative to the project folder.
    pub main_scene: String,
    /// The exported game opens on a short "Made with Hydro" screen.
    #[serde(default = "yes")]
    pub made_with_hydro: bool,
}

fn yes() -> bool {
    true
}

impl ProjectFile {
    pub fn from_json(text: &str) -> Result<Self, String> {
        let value: serde_json::Value = serde_json::from_str(text)
            .map_err(|error| format!("invalid {PROJECT_FILE}: {error}"))?;
        if let Some(found) = value.get("schemaVersion").and_then(|v| v.as_u64())
            && found > u64::from(PROJECT_SCHEMA_VERSION)
        {
            return Err(format!(
                "project uses format version {found}, this build supports up to {PROJECT_SCHEMA_VERSION}; update the engine to open it"
            ));
        }
        let project: Self = serde_json::from_value(value)
            .map_err(|error| format!("invalid {PROJECT_FILE}: {error}"))?;
        validate_relative(&project.main_scene).map_err(|error| format!("mainScene: {error}"))?;
        Ok(project)
    }

    /// Reads `project.json` from a project folder.
    pub fn load(project_root: &Path) -> Result<Self, String> {
        let path = project_root.join(PROJECT_FILE);
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        Self::from_json(&text)
    }

    pub fn main_scene_path(&self, project_root: &Path) -> PathBuf {
        project_root.join(&self.main_scene)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_project_file() {
        let project = ProjectFile::from_json(
            r#"{"schemaVersion": 1, "name": "Demo", "mainScene": "scenes/Main.scene.json"}"#,
        )
        .unwrap();
        assert_eq!(project.name, "Demo");
        assert!(project.made_with_hydro, "on when the file does not say");
        let off = ProjectFile::from_json(
            r#"{"schemaVersion": 1, "name": "Demo", "mainScene": "scenes/Main.scene.json", "madeWithHydro": false}"#,
        )
        .unwrap();
        assert!(!off.made_with_hydro);
        assert_eq!(
            project.main_scene_path(Path::new("/games/demo")),
            Path::new("/games/demo/scenes/Main.scene.json")
        );
    }

    #[test]
    fn rejects_future_versions_and_escaping_paths() {
        assert!(ProjectFile::from_json(r#"{"schemaVersion": 2}"#).is_err());
        assert!(
            ProjectFile::from_json(
                r#"{"schemaVersion": 1, "name": "x", "mainScene": "../Main.scene.json"}"#
            )
            .is_err()
        );
    }
}
