//! Command line shared by the editor and the player.

use std::path::PathBuf;

use bevy::prelude::*;
use bevy::window::{WindowLevel, WindowResolution};

/// Automated run: play for a number of frames, optionally save a frame, then exit.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct SmokeOptions {
    pub frames: u32,
    pub screenshot: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaunchOptions {
    /// Absolute path of the project folder.
    pub project_root: PathBuf,
    pub smoke: Option<SmokeOptions>,
}

pub const USAGE: &str = "options:\n  --project <dir>       project folder (default: the game inside this application, else examples/basic-scene)\n  --smoke-frames <n>    run n frames, check the scene, then exit\n  --screenshot <file>   with --smoke-frames, save a PNG of the window";

impl LaunchOptions {
    /// Parses the arguments that follow the program name.
    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut project =
            bundled_project().unwrap_or_else(|| PathBuf::from("examples/basic-scene"));
        let mut frames = None;
        let mut screenshot = None;

        let mut args = args.into_iter();
        while let Some(flag) = args.next() {
            let mut value = || {
                args.next()
                    .ok_or_else(|| format!("missing value after {flag}"))
            };
            match flag.as_str() {
                "--project" => project = PathBuf::from(value()?),
                "--smoke-frames" => {
                    let text = value()?;
                    let count: u32 = text
                        .parse()
                        .map_err(|_| format!("--smoke-frames expects a number, got {text}"))?;
                    if count < 60 {
                        return Err("--smoke-frames needs at least 60 frames".into());
                    }
                    frames = Some(count);
                }
                "--screenshot" => screenshot = Some(PathBuf::from(value()?)),
                other => return Err(format!("unknown option {other}")),
            }
        }

        if screenshot.is_some() && frames.is_none() {
            return Err("--screenshot requires --smoke-frames".into());
        }
        // Not `canonicalize`: on Windows it returns a verbatim `\\?\` path, and
        // relative paths joined to it with forward slashes are no longer resolved.
        let project_root = std::path::absolute(&project)
            .map_err(|error| format!("cannot open project {}: {error}", project.display()))?;
        if !project_root.is_dir() {
            return Err(format!(
                "project folder {} does not exist",
                project_root.display()
            ));
        }

        Ok(Self {
            project_root,
            smoke: frames.map(|frames| SmokeOptions { frames, screenshot }),
        })
    }

    /// Parses the process arguments; prints usage and exits on error.
    pub fn from_env_or_exit() -> Self {
        Self::parse(std::env::args().skip(1)).unwrap_or_else(|message| {
            eprintln!("error: {message}\n{USAGE}");
            std::process::exit(2);
        })
    }

    /// Name of the project, for the title of the window.
    pub fn project_name(&self) -> Option<String> {
        engine_core::ProjectFile::load(&self.project_root)
            .ok()
            .map(|project| project.name)
    }

    /// Bevy's default plugins with the window and the asset root of this project.
    pub fn default_plugins(&self, title: &str) -> bevy::app::PluginGroupBuilder {
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: title.to_owned(),
                    resolution: WindowResolution::new(1280, 720),
                    // A self-check takes a picture: macOS does not draw a
                    // window that another one covers, so it stays on top.
                    window_level: if self.smoke.is_some() {
                        WindowLevel::AlwaysOnTop
                    } else {
                        WindowLevel::Normal
                    },
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                file_path: self
                    .project_root
                    .join("assets")
                    .to_string_lossy()
                    .into_owned(),
                ..default()
            })
    }
}

/// Folder of the project inside an exported game, relative to the folder of
/// the executable: `Game.app/Contents/MacOS/game` plays
/// `Game.app/Contents/Resources/project`.
pub const BUNDLED_PROJECT: &str = "../Resources/project";

/// The project shipped next to this executable, when it is an exported game.
fn bundled_project() -> Option<PathBuf> {
    let executable = std::env::current_exe().ok()?;
    let project = executable.parent()?.join(BUNDLED_PROJECT);
    project
        .join(engine_core::project::PROJECT_FILE)
        .is_file()
        .then_some(project)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<LaunchOptions, String> {
        LaunchOptions::parse(args.iter().map(|s| s.to_string()))
    }

    #[test]
    fn reads_project_and_smoke_options() {
        let dir = std::env::temp_dir();
        let options = parse(&[
            "--project",
            dir.to_str().unwrap(),
            "--smoke-frames",
            "120",
            "--screenshot",
            "out.png",
        ])
        .unwrap();
        assert!(options.project_root.is_absolute());
        assert_eq!(options.project_root, std::path::absolute(&dir).unwrap());
        assert_eq!(
            options.smoke,
            Some(SmokeOptions {
                frames: 120,
                screenshot: Some(PathBuf::from("out.png"))
            })
        );
    }

    #[test]
    fn rejects_bad_input() {
        assert!(parse(&["--project", "/definitely/not/here"]).is_err());
        assert!(parse(&["--project", ".", "--screenshot", "a.png"]).is_err());
        assert!(parse(&["--project", ".", "--smoke-frames", "abc"]).is_err());
        assert!(parse(&["--project", ".", "--smoke-frames", "10"]).is_err());
        assert!(parse(&["--project", ".", "--what"]).is_err());
        assert!(parse(&["--project"]).is_err());
    }
}
