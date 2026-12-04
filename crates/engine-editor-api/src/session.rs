//! One editor session: a Bevy app ticked by the host instead of by winit.

use std::collections::VecDeque;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use bevy::app::PluginsState;
use bevy::camera::primitives::Aabb;
use bevy::light::DirectionalLightShadowMap;
use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{
    ExitCondition, PresentMode, PrimaryWindow, RawHandleWrapper, WindowCreated, WindowResized,
    WindowResolution, WindowScaleFactorChanged, WindowWrapper,
};
use engine_core::commands::{Outcome, SceneCommand};
use engine_core::components::{
    CameraData, ColliderData, ComponentData, MeshRendererData, TransformData,
};
use engine_core::prefab::{PrefabFile, prefab_path};
use engine_core::{ProjectFile, SceneEditor, Uuid, io};
use engine_runtime::behaviors::PointerCapture;
use engine_runtime::behaviors::{InterfaceDrawingPlugin, InterfacePreview};
use engine_runtime::{
    BehaviorsPlugin, ObjectId, ObjectIndex, ProjectAssets, SceneDocument, ScenePlugin, SceneState,
    SimulationPlugin, behaviors, respawn_scene,
};
use engine_runtime::{ConsoleEntry, ConsolePlugin, GameConsole, console_layer};
use serde_json::json;

use crate::camera::OrbitCamera;
use crate::tools::{
    EditorTools, OverlayGizmos, Space, Tool, configure_gizmos, draw_editor_overlay,
    drive_editor_input, ray_aabb,
};
use crate::viewport::{HostView, ViewportInput, ViewportInputQueue, ViewportSize};

/// Logging is process-wide: only the first session of a process installs it.
static LOGGING_INSTALLED: AtomicBool = AtomicBool::new(false);

/// Side of each shadow cascade in the editing viewport, in texels. Bevy's
/// default of 2048 costs about 50 MiB more for the four cascades (measured in
/// docs/STATUS.md); the player keeps the default.
const EDITOR_SHADOW_MAP_SIZE: usize = 1024;

/// Number of recent ticks kept for the timing percentiles.
const TIMING_WINDOW: usize = 240;

/// Numbers the host can show or check. Times are for `tick` as a whole,
/// measured on the calling thread.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SessionStats {
    pub ticks: u64,
    pub objects: u32,
    pub tick_ms_p50: f32,
    pub tick_ms_p95: f32,
    pub tick_ms_max: f32,
    pub viewport_attached: bool,
    pub viewport_width_px: u32,
    pub viewport_height_px: u32,
}

/// What the host checks after every tick to know what to refresh. Reading it
/// costs nothing: it is a handful of counters and flags.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EditorState {
    /// Changes whenever the scene document does, undo and redo included.
    pub scene_revision: u64,
    /// Changes whenever the selection does, from the host or from a click.
    pub selection_revision: u64,
    /// The scene differs from the file on disk.
    pub modified: bool,
    pub can_undo: bool,
    pub can_redo: bool,
    pub tool: Tool,
    pub space: Space,
    /// A gizmo handle is being dragged.
    pub dragging: bool,
    /// Axis of the handle under the pointer: 0 for X, 1 for Y, 2 for Z.
    pub hovered_axis: Option<u8>,
    pub play: PlayState,
    /// The running game wants the pointer hidden and locked (a first
    /// person view). The host decides when to give it.
    pub wants_pointer: bool,
    pub grid: bool,
    /// The viewport shows the scene from above, like a map.
    pub top_view: bool,
    /// Gizmo drags stop on round values.
    pub snap: bool,
    /// The game interface is drawn over the scene.
    pub show_interface: bool,
    /// The wall tool's point on the ground, X and Z in meters: the end of
    /// the wall being drawn, or where the next one would start.
    pub wall_cursor: Option<[f32; 2]>,
    /// Length of the wall being drawn, in meters.
    pub wall_length: Option<f32>,
}

/// Whether the game is running in the viewport.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlayState {
    #[default]
    Stopped,
    Playing,
    Paused,
}

/// The running game: a world of its own, made from a copy of the scene. The
/// editing world is never touched by it, so Stop has nothing to undo.
struct PlayWorld {
    app: App,
    paused: bool,
}

pub struct EditorSession {
    app: App,
    project_root: PathBuf,
    project: ProjectFile,
    scene_path: PathBuf,
    editor: SceneEditor,
    /// The viewport window, in the world that is drawing: the game while it
    /// runs, the editing world otherwise.
    window: Option<Entity>,
    // Keeps the wrapper alive as long as the renderer may hold the handle.
    host_view: Option<WindowWrapper<HostView>>,
    viewport_size: Option<ViewportSize>,
    play: Option<PlayWorld>,
    /// The console of the last game, kept after Stop.
    last_console: Vec<ConsoleEntry>,
    ticks: u64,
    timings: VecDeque<Duration>,
}

impl EditorSession {
    /// Opens a project and loads its main scene. No window is created: call
    /// [`Self::attach_viewport`] to start drawing.
    pub fn new(project_root: &Path) -> Result<Self, String> {
        let project_root = std::path::absolute(project_root)
            .map_err(|error| format!("cannot open project {}: {error}", project_root.display()))?;
        if !project_root.is_dir() {
            return Err(format!(
                "project folder {} does not exist",
                project_root.display()
            ));
        }

        let mut app = App::new();
        app.add_plugins(base_plugins(&project_root))
            // No simulation here: in the editor the world shows the document
            // and nothing moves on its own. Physics runs in Play mode.
            .add_plugins(ScenePlugin::from_disk(project_root.clone()))
            // The interface as it looks when the game starts, never updated
            // by a game: nothing runs here.
            .add_plugins(InterfaceDrawingPlugin)
            .init_resource::<InterfacePreview>()
            .init_resource::<ViewportInputQueue>()
            .insert_resource(EditorTools::with_grid())
            .insert_resource(DirectionalLightShadowMap {
                size: EDITOR_SHADOW_MAP_SIZE,
            })
            .init_gizmo_group::<OverlayGizmos>()
            .add_systems(Startup, (spawn_editor_camera, configure_gizmos))
            .add_systems(Update, (drive_editor_input, draw_editor_overlay).chain())
            .add_systems(Update, preview_interface);

        finish_plugins(&mut app);

        app.update(); // runs startup: the scene is loaded now

        match app.world().get_resource::<SceneState>() {
            Some(SceneState::Loaded { .. }) => {}
            Some(SceneState::Failed(message)) => return Err(message.clone()),
            None => return Err("the scene did not load".into()),
        }
        // From here on the editor owns the document.
        let SceneDocument { project, scene } = app
            .world_mut()
            .remove_resource::<SceneDocument>()
            .ok_or("the scene did not load")?;
        silence_scene_cameras(app.world_mut());

        Ok(Self {
            app,
            scene_path: project.main_scene_path(&project_root),
            project_root,
            project,
            editor: SceneEditor::new(scene),
            window: None,
            host_view: None,
            viewport_size: None,
            play: None,
            last_console: Vec::new(),
            ticks: 1,
            timings: VecDeque::with_capacity(TIMING_WINDOW),
        })
    }

    pub fn project_root(&self) -> &Path {
        &self.project_root
    }

    /// Starts drawing into a host `NSView`.
    ///
    /// # Safety
    /// `ns_view` must point to a live `NSView` that stays valid until
    /// [`Self::detach_viewport`] returns, and this must be called on the main thread.
    pub unsafe fn attach_viewport(
        &mut self,
        ns_view: NonNull<c_void>,
        size: ViewportSize,
    ) -> Result<(), String> {
        let size = size.validate()?;
        if self.window.is_some() {
            return Err("a viewport is already attached".into());
        }
        let host_view = WindowWrapper::new(HostView::new(ns_view));
        let window = spawn_host_window(self.drawing_app(), &host_view, size)?;
        self.window = Some(window);
        self.host_view = Some(host_view);
        self.viewport_size = Some(size);
        Ok(())
    }

    /// The world that draws into the viewport.
    fn drawing_app(&mut self) -> &mut App {
        match &mut self.play {
            Some(play) => &mut play.app,
            None => &mut self.app,
        }
    }

    /// Tells the engine the drawable changed size or moved to a screen with
    /// another backing scale. Takes effect on the next tick.
    pub fn resize_viewport(&mut self, size: ViewportSize) -> Result<(), String> {
        let size = size.validate()?;
        let entity = self.window.ok_or("no viewport attached")?;
        self.viewport_size = Some(size);
        let world = self.drawing_app().world_mut();
        let mut window = world
            .get_mut::<Window>(entity)
            .ok_or("the viewport window is gone")?;
        let next = resolution(size);
        if window.resolution == next {
            return Ok(());
        }
        let scale_changed = window.resolution.scale_factor() != next.scale_factor();
        window.resolution = next;
        world.write_message(WindowResized {
            window: entity,
            width: size.width_px as f32 / size.scale,
            height: size.height_px as f32 / size.scale,
        });
        if scale_changed {
            world.write_message(WindowScaleFactorChanged {
                window: entity,
                scale_factor: f64::from(size.scale),
            });
        }
        Ok(())
    }

    /// Stops drawing and releases the surface. When this returns the engine
    /// no longer references the host view.
    pub fn detach_viewport(&mut self) {
        if let Some(window) = self.window.take() {
            despawn_host_window(self.drawing_app(), window);
        }
        self.host_view = None;
        self.viewport_size = None;
    }

    pub fn is_viewport_attached(&self) -> bool {
        self.window.is_some()
    }

    pub fn push_input(&mut self, input: ViewportInput) {
        if let Some(play) = &mut self.play {
            // The editor camera and tools rest while the game runs. The
            // game only learns where the pointer is, to aim with, and its
            // buttons.
            match input {
                ViewportInput::PointerMoved { x, y } => {
                    if let Some(mut pointer) = play
                        .app
                        .world_mut()
                        .get_resource_mut::<behaviors::PointerPosition>()
                    {
                        pointer.0 = Some(Vec2::new(x, y));
                    }
                }
                ViewportInput::PointerButton { button, pressed } => {
                    let window = self.window.unwrap_or(Entity::PLACEHOLDER);
                    behaviors::input::send_mouse_button(
                        play.app.world_mut(),
                        game_mouse_button(button),
                        pressed,
                        window,
                    );
                }
                _ => {}
            }
            return;
        }
        self.app
            .world_mut()
            .resource_mut::<ViewportInputQueue>()
            .0
            .push(input);
    }

    /// Advances the app by one frame: simulation, then handing the frame to
    /// Bevy's render thread if a viewport is attached.
    pub fn tick(&mut self) {
        let started = Instant::now();
        // Only the world on screen advances: the editing world rests while
        // the game runs.
        self.drawing_app().update();
        if self.timings.len() == TIMING_WINDOW {
            self.timings.pop_front();
        }
        self.timings.push_back(started.elapsed());
        self.ticks += 1;
        if self.play.is_none() {
            self.commit_gizmo_drag();
            self.commit_wall();
        }
    }

    /// Adds a wall drawn with the wall tool to the document, as one undoable
    /// step: a cube with a collider, in the color of the last wall drawn.
    fn commit_wall(&mut self) {
        let Some(segment) = self.tools_mut().take_wall() else {
            return;
        };
        let Some(transform) = segment.transform() else {
            return;
        };
        let color = self
            .tools()
            .last_wall
            .and_then(|id| self.editor.scene().object(id))
            .and_then(|wall| wall.component::<MeshRendererData>())
            .map_or(DEFAULT_WALL_COLOR, |renderer| renderer.color);
        let components = [
            (
                TransformData::NAME.to_owned(),
                json!({
                    "position": json_floats(&transform.translation.to_array()),
                    "rotation": json_floats(&transform.rotation.to_array()),
                    "scale": json_floats(&transform.scale.to_array()),
                }),
            ),
            (
                MeshRendererData::NAME.to_owned(),
                json!({"mesh": {"primitive": "cube"}, "color": json_floats(&color)}),
            ),
            (
                ColliderData::NAME.to_owned(),
                // Every property written, as the inspector shows them.
                json!({"shape": {"box": {"size": [1.0, 1.0, 1.0]}}, "sensor": false, "layer": "default"}),
            ),
        ]
        .into_iter()
        .collect();
        let command = SceneCommand::CreateObject {
            id: None,
            name: "Wall".into(),
            parent: None,
            components,
        };
        match self.execute("Draw Wall", &[command]) {
            Ok(outcome) => self.tools_mut().last_wall = outcome.created.first().copied(),
            Err(message) => error!("the wall could not be added: {message}"),
        }
    }

    /// Writes a finished gizmo drag to the document, as one undoable step.
    fn commit_gizmo_drag(&mut self) {
        let Some(commit) = self.tools_mut().take_commit() else {
            return;
        };
        let (label, property) = match commit.tool {
            Tool::Rotate => ("Rotate", "rotation"),
            Tool::Scale => ("Scale", "scale"),
            Tool::Move | Tool::Select | Tool::Wall => ("Move", "position"),
        };
        let commands: Vec<SceneCommand> = commit
            .changes
            .iter()
            .map(|(id, transform)| {
                let value = match commit.tool {
                    Tool::Rotate => json_floats(&transform.rotation.to_array()),
                    Tool::Scale => json_floats(&transform.scale.to_array()),
                    Tool::Move | Tool::Select | Tool::Wall => {
                        json_floats(&transform.translation.to_array())
                    }
                };
                SceneCommand::SetProperty {
                    id: *id,
                    component: TransformData::NAME.to_owned(),
                    path: vec![property.to_owned()],
                    value,
                }
            })
            .collect();
        if let Err(message) = self.execute(label, &commands) {
            error!("the {label} could not be applied: {message}");
            self.sync_world(); // put the entities back where the document says
        }
    }

    fn tools(&self) -> &EditorTools {
        self.app.world().resource::<EditorTools>()
    }

    fn tools_mut(&mut self) -> Mut<'_, EditorTools> {
        self.app.world_mut().resource_mut::<EditorTools>()
    }

    /// Rebuilds the entities from the document and drops from the selection
    /// what no longer exists.
    fn sync_world(&mut self) {
        respawn_scene(self.app.world_mut(), self.editor.scene());
        silence_scene_cameras(self.app.world_mut());
        let kept: Vec<Uuid> = self
            .tools()
            .selection()
            .iter()
            .copied()
            .filter(|id| self.editor.scene().object(*id).is_some())
            .collect();
        self.tools_mut().select(kept);
    }

    // MARK: Document

    /// Runs commands as one undoable step. On error nothing changes. What
    /// the commands created becomes the selection.
    pub fn execute(&mut self, label: &str, commands: &[SceneCommand]) -> Result<Outcome, String> {
        if self.play.is_some() {
            return Err("Stop the game to edit the scene.".into());
        }
        let before = self.editor.revision();
        let outcome = self.editor.transact(label, commands)?;
        if self.editor.revision() != before {
            self.sync_world();
            if !outcome.created.is_empty() {
                self.tools_mut().select(outcome.created.clone());
            }
        }
        Ok(outcome)
    }

    /// Reverts the last step. Returns its label, or `None` when there is none.
    pub fn undo(&mut self) -> Option<String> {
        if self.play.is_some() {
            return None;
        }
        let label = self.editor.undo()?;
        self.sync_world();
        Some(label)
    }

    pub fn redo(&mut self) -> Option<String> {
        if self.play.is_some() {
            return None;
        }
        let label = self.editor.redo()?;
        self.sync_world();
        Some(label)
    }

    /// Writes the scene to its file, replacing it in one step.
    /// Saves the scene in the newest format: every reference to an existing
    /// asset is written by identifier, giving the file one when it has none
    /// (ADR 0007). The document then holds what was written.
    pub fn save(&mut self) -> Result<(), String> {
        let mut scene = self.editor.scene().clone();
        let assets = &mut self.app.world_mut().resource_mut::<ProjectAssets>().0;
        engine_core::assets::upgrade_references(&mut scene.objects, assets)?;
        scene.schema_version = engine_core::scene::SCENE_SCHEMA_VERSION;
        io::save_scene(&self.scene_path, &scene)
            .map_err(|errors| engine_core::scene::describe(&errors))?;
        self.editor.replace_saved(scene);
        Ok(())
    }

    // MARK: Prefabs

    /// The prefab an object is saved as, named after it: its path under
    /// `assets`, and whether that file exists already.
    pub fn prefab_target(&self, id: Uuid) -> Result<(String, bool), String> {
        let object = self
            .editor
            .scene()
            .object(id)
            .ok_or_else(|| format!("object {id} does not exist"))?;
        let path = prefab_path(&object.name);
        let exists = self.assets_root().join(&path).is_file();
        Ok((path, exists))
    }

    /// Saves an object and everything below it as the prefab named after
    /// it, replacing a prefab of that name. Returns its path under
    /// `assets` and the references to other objects it had to empty.
    pub fn save_prefab(&mut self, id: Uuid) -> Result<(String, Vec<String>), String> {
        let (path, _) = self.prefab_target(id)?;
        let (mut prefab, extraction) = PrefabFile::from_scene(self.editor.scene(), id)?;
        let assets = &mut self.app.world_mut().resource_mut::<ProjectAssets>().0;
        engine_core::assets::upgrade_references(&mut prefab.objects, assets)?;
        let file = self.assets_root().join(&path);
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder)
                .map_err(|error| format!("cannot create {}: {error}", folder.display()))?;
        }
        io::write_atomic(&file, prefab.to_json().as_bytes())
            .map_err(|error| format!("cannot write {}: {error}", file.display()))?;
        self.app
            .world_mut()
            .resource_mut::<ProjectAssets>()
            .ensure_id(&path)?;
        Ok((path, extraction.cleared))
    }

    /// Adds a copy of the prefab at `path` (under `assets`) where the camera
    /// looks, as one undoable step. The copy is then selected.
    pub fn add_prefab(&mut self, path: &str) -> Result<Outcome, String> {
        engine_core::paths::validate_relative(path)?;
        let file = self.assets_root().join(path);
        let text = std::fs::read_to_string(&file)
            .map_err(|error| format!("cannot read {}: {error}", file.display()))?;
        let prefab = PrefabFile::from_json(&text)?;
        let at = self
            .orbit_camera_ref()
            .map_or([0.0; 3], |orbit| orbit.pivot.to_array());
        let objects = prefab.instantiate(None, at);
        let label = format!("Add {}", prefab.name());
        self.execute(&label, &[SceneCommand::AddObjects { objects }])
    }

    /// Renames or moves an asset (paths under `assets`) with its identity
    /// (ADR 0007). The open scene, its history and the prefabs that name the
    /// asset follow it: they name it by identity with its new path. The
    /// scene is then to be saved; the prefabs are written now.
    pub fn rename_asset(&mut self, from: &str, to: &str) -> Result<(), String> {
        if self.play.is_some() {
            return Err("Stop the game before renaming an asset.".into());
        }
        let assets = &mut self.app.world_mut().resource_mut::<ProjectAssets>().0;
        assets.rename(from, to)?;
        let id = assets
            .id_of(to)
            .ok_or("the renamed asset lost its identity")?;
        // The files on disk follow first: the open scene may never be saved.
        engine_core::assets::follow_rename_in_files(&self.project_root, assets, from, to, id)?;
        if self
            .editor
            .rewrite(|scene| engine_core::assets::follow_rename(&mut scene.objects, from, to, id))
        {
            self.sync_world();
        }
        Ok(())
    }

    /// What is wrong with the identities of the project's assets, in words:
    /// two files sharing one, a sidecar left without its file. The folder is
    /// read again, so a change made in the Finder is seen. Nothing is
    /// repaired (ADR 0007).
    pub fn asset_problems(&mut self) -> Vec<String> {
        let registry = engine_core::assets::AssetRegistry::scan(&self.project_root);
        let problems = registry
            .problems()
            .iter()
            .map(ToString::to_string)
            .collect();
        self.app
            .world_mut()
            .insert_resource(ProjectAssets(registry));
        problems
    }

    /// The names of the animations of a model (path under `assets`).
    pub fn model_animations(&self, path: &str) -> Result<Vec<String>, String> {
        engine_core::paths::validate_relative(path)?;
        let file = self.assets_root().join(path);
        let bytes = std::fs::read(&file)
            .map_err(|error| format!("cannot read {}: {error}", file.display()))?;
        engine_core::model::animation_names(&bytes)
    }

    fn assets_root(&self) -> PathBuf {
        self.project_root.join("assets")
    }

    pub fn state(&self) -> EditorState {
        let tools = self.tools();
        EditorState {
            scene_revision: self.editor.revision(),
            selection_revision: tools.selection_revision,
            modified: self.editor.is_modified(),
            can_undo: self.editor.undo_label().is_some(),
            can_redo: self.editor.redo_label().is_some(),
            tool: tools.tool,
            space: tools.space,
            dragging: tools.is_dragging(),
            hovered_axis: tools.hovered_axis().map(|axis| axis as u8),
            play: match &self.play {
                None => PlayState::Stopped,
                Some(play) if play.paused => PlayState::Paused,
                Some(_) => PlayState::Playing,
            },
            wants_pointer: self.play.as_ref().is_some_and(|play| {
                !play.paused
                    && play
                        .app
                        .world()
                        .get_resource::<PointerCapture>()
                        .is_some_and(|capture| capture.wanted)
            }),
            grid: tools.show_grid,
            snap: tools.snap,
            show_interface: tools.show_interface,
            wall_cursor: tools.wall_cursor().map(|point| [point.x, point.z]),
            wall_length: tools.wall_length(),
            top_view: self.orbit_camera_ref().is_some_and(|orbit| orbit.top),
        }
    }

    // MARK: Play

    /// Starts the game in a world of its own, built from a copy of the scene
    /// as it is now, saved or not. The viewport shows the game until
    /// [`Self::stop`]. Fails, changing nothing, if the scene cannot be played.
    pub fn play(&mut self) -> Result<(), String> {
        if self.play.is_some() {
            return Err("the game is already running".into());
        }
        self.last_console.clear();
        let scene = self.editor.scene();
        let has_camera = scene
            .objects
            .iter()
            .any(|object| object.has::<CameraData>() && scene.is_active_in_hierarchy(object.id));
        if !has_camera {
            return Err(
                "The scene has no active camera. Add a Camera object, or activate one, then press Play."
                    .into(),
            );
        }
        // A behavior that points at nothing would silently do nothing: say it now.
        if let Some(problem) = engine_core::catalog::broken_references(scene)
            .into_iter()
            .next()
        {
            return Err(problem);
        }
        // An asset a behavior uses must be there, and a prefab readable.
        let assets = self.app.world().resource::<ProjectAssets>();
        for (reference, asker) in engine_core::catalog::asset_references(scene) {
            let readable = match assets.resolve(&reference) {
                Ok(path) if path.ends_with(engine_core::prefab::PREFAB_SUFFIX) => {
                    std::fs::read_to_string(self.assets_root().join(&path))
                        .is_ok_and(|text| PrefabFile::from_json(&text).is_ok())
                        .then_some(())
                        .ok_or_else(|| format!("{path} cannot be read"))
                }
                Ok(_) => Ok(()),
                Err(why) => Err(why.to_string()),
            };
            if let Err(why) = readable {
                return Err(format!(
                    "{asker} {why}. Choose another one in the inspector."
                ));
            }
        }

        let mut app = App::new();
        app.add_plugins(base_plugins(&self.project_root))
            .add_plugins((
                SimulationPlugin,
                BehaviorsPlugin,
                ConsolePlugin,
                ScenePlugin {
                    project_root: self.project_root.clone(),
                    scene: Some(SceneDocument {
                        project: self.project.clone(),
                        scene: scene.clone(),
                    }),
                },
            ));
        finish_plugins(&mut app);
        app.update(); // runs startup: the scene is in the game world now
        match app.world().get_resource::<SceneState>() {
            Some(SceneState::Loaded { .. }) => {}
            Some(SceneState::Failed(message)) => return Err(message.clone()),
            None => return Err("the scene did not load".into()),
        }

        // Hand the viewport over: the editing world lets go of the surface
        // before the game world takes it.
        if let Some(window) = self.window.take() {
            despawn_host_window(&mut self.app, window);
        }
        self.tools_mut().request_cancel();
        self.play = Some(PlayWorld { app, paused: false });
        self.reattach_window()
    }

    /// Ends the game and gives the viewport back to the editing world, which
    /// is exactly as Play left it. Does nothing if the game is not running.
    pub fn stop(&mut self) -> Result<(), String> {
        self.release_game_input();
        let Some(mut play) = self.play.take() else {
            return Ok(());
        };
        if let Some(window) = self.window.take() {
            despawn_host_window(&mut play.app, window);
        }
        // Still readable after Stop, until the next Play.
        self.last_console = play
            .app
            .world()
            .get_resource::<GameConsole>()
            .map(|console| console.after(0).cloned().collect())
            .unwrap_or_default();
        drop(play);
        self.reattach_window()
    }

    /// The console of the game running, or of the last one, after entry
    /// number `after`.
    pub fn console_after(&self, after: u64) -> Vec<ConsoleEntry> {
        match &self.play {
            Some(play) => play
                .app
                .world()
                .get_resource::<GameConsole>()
                .map(|console| console.after(after).cloned().collect())
                .unwrap_or_default(),
            None => self
                .last_console
                .iter()
                .filter(|entry| entry.number > after)
                .cloned()
                .collect(),
        }
    }

    /// Freezes or resumes the simulation. The game keeps being drawn.
    pub fn set_paused(&mut self, paused: bool) -> Result<(), String> {
        if paused {
            self.release_game_input();
        }
        let play = self.play.as_mut().ok_or("the game is not running")?;
        play.paused = paused;
        let mut time = play.app.world_mut().resource_mut::<Time<Virtual>>();
        if paused {
            time.pause();
        } else {
            // Unpausing does not replay the time spent paused.
            time.unpause();
        }
        Ok(())
    }

    // MARK: Game input

    /// A key of the keyboard went down or up while the game runs. `mac_key`
    /// is the macOS virtual key code, which names a position on the keyboard,
    /// not a letter: W A S D and Z Q S D are the same codes. Keys the game
    /// does not know are ignored. Does nothing when the game is not running.
    pub fn game_key(&mut self, mac_key: u16, pressed: bool) {
        let (Some(play), Some(code)) = (&mut self.play, key_code(mac_key)) else {
            return;
        };
        let window = self.window.unwrap_or(Entity::PLACEHOLDER);
        behaviors::input::send_key(play.app.world_mut(), code, pressed, window);
    }

    /// The mouse moved by this many points while the pointer is captured.
    pub fn game_mouse_motion(&mut self, dx: f32, dy: f32) {
        if let Some(play) = &mut self.play {
            behaviors::input::send_mouse_motion(play.app.world_mut(), Vec2::new(dx, dy));
        }
    }

    /// Tells the game whether the host hides the pointer and sends relative
    /// movement. Until then the game ignores mouse movement.
    pub fn set_pointer_captured(&mut self, captured: bool) {
        if let Some(play) = &mut self.play
            && let Some(mut capture) = play.app.world_mut().get_resource_mut::<PointerCapture>()
        {
            capture.granted = captured;
        }
        // A captured pointer is nowhere on the screen.
        if captured
            && let Some(play) = &mut self.play
            && let Some(mut pointer) = play
                .app
                .world_mut()
                .get_resource_mut::<behaviors::PointerPosition>()
        {
            pointer.0 = None;
        }
    }

    /// Releases every key and the pointer: the game lost the keyboard
    /// (pause, another window, Escape). No key stays stuck down.
    pub fn release_game_input(&mut self) {
        if let Some(play) = &mut self.play {
            behaviors::input::release_all_keys(play.app.world_mut());
            if let Some(mut capture) = play.app.world_mut().get_resource_mut::<PointerCapture>() {
                capture.granted = false;
            }
        }
    }

    /// Values of the running game for the inspector, by object id then by
    /// component name. `{}` when the game is not running.
    pub fn live_values_json(&mut self) -> String {
        match &mut self.play {
            Some(play) => behaviors::live_values(play.app.world_mut()).to_string(),
            None => "{}".into(),
        }
    }

    /// Opens the viewport window in the world that now draws, if the host
    /// has a view attached.
    fn reattach_window(&mut self) -> Result<(), String> {
        let (Some(size), true) = (self.viewport_size, self.host_view.is_some()) else {
            return Ok(());
        };
        let app = match &mut self.play {
            Some(play) => &mut play.app,
            None => &mut self.app,
        };
        let host_view = self.host_view.as_ref().ok_or("no host view")?;
        self.window = Some(spawn_host_window(app, host_view, size)?);
        Ok(())
    }

    // MARK: Selection and tools

    pub fn selection(&self) -> Vec<Uuid> {
        self.tools().selection().to_vec()
    }

    /// Replaces the selection. Ids that are not in the scene are ignored.
    pub fn set_selection(&mut self, ids: &[Uuid]) {
        let known: Vec<Uuid> = ids
            .iter()
            .copied()
            .filter(|id| self.editor.scene().object(*id).is_some())
            .collect();
        self.tools_mut().select(known);
    }

    pub fn set_tool(&mut self, tool: Tool) {
        let mut tools = self.tools_mut();
        if tools.is_dragging() {
            tools.request_cancel();
        }
        tools.tool = tool;
    }

    pub fn set_space(&mut self, space: Space) {
        self.tools_mut().space = space;
    }

    pub fn set_grid(&mut self, visible: bool) {
        self.tools_mut().show_grid = visible;
    }

    /// Gizmo drags stop on round values: quarter meters, quarter scale
    /// units, 15 degrees.
    pub fn set_snap(&mut self, snap: bool) {
        self.tools_mut().snap = snap;
    }

    /// Draws the game interface over the scene, or not.
    pub fn set_show_interface(&mut self, shown: bool) {
        self.tools_mut().show_interface = shown;
    }

    /// Shows the scene from above without perspective, like a map, or back
    /// to the 3D view. The point looked at stays the same.
    pub fn set_top_view(&mut self, top: bool) {
        let world = self.app.world_mut();
        let mut cameras = world.query::<(&mut OrbitCamera, &mut Transform, &mut Projection)>();
        for (mut orbit, mut transform, mut projection) in cameras.iter_mut(world) {
            orbit.top = top;
            *transform = orbit.transform();
            *projection = orbit.projection();
        }
    }

    /// The accent the user chose in macOS, sRGB from 0 to 1. The selection
    /// of the viewport is drawn in it. The game never sees it.
    pub fn set_accent_color(&mut self, red: f32, green: f32, blue: f32) {
        self.tools_mut().set_accent(red, green, blue);
    }

    /// Abandons the gizmo drag in progress, if any. Takes effect on the next tick.
    pub fn cancel_interaction(&mut self) {
        self.tools_mut().request_cancel();
    }

    /// Turns the editor camera to look at the selection. Returns false when
    /// nothing is selected.
    pub fn focus_selection(&mut self) -> bool {
        let scene = self.editor.scene();
        let placed: Vec<(Vec3, f32)> = self
            .tools()
            .selection()
            .iter()
            .map(|id| {
                let (scale, _, position) = scene.world_matrix(*id).to_scale_rotation_translation();
                (position, scale.abs().max_element())
            })
            .collect();
        if placed.is_empty() {
            return false;
        }
        let center = placed.iter().map(|(p, _)| *p).sum::<Vec3>() / placed.len() as f32;
        let radius = placed
            .iter()
            .map(|(position, size)| position.distance(center) + size * 0.75)
            .fold(0.5_f32, f32::max);
        let world = self.app.world_mut();
        let mut cameras = world.query::<(&mut OrbitCamera, &mut Transform, &mut Projection)>();
        for (mut orbit, mut transform, mut projection) in cameras.iter_mut(world) {
            orbit.focus(center, radius * 2.5);
            *transform = orbit.transform();
            *projection = orbit.projection();
        }
        true
    }

    /// Puts the selected objects on what is under them: each one goes down,
    /// or up when it is sunk, until its lowest point touches the first
    /// surface below its top. The lowest point is that of its Collider, or
    /// else of what it draws, children included. Without anything below,
    /// the ground of the grid (height 0). One undoable step; returns false
    /// when nothing had to move.
    pub fn drop_to_ground(&mut self) -> Result<bool, String> {
        if self.play.is_some() {
            return Err("Stop the game to edit the scene.".into());
        }
        let scene = self.editor.scene().clone();
        let selection: Vec<Uuid> = self.tools().selection().to_vec();
        // A selected child moves with its selected parent.
        let roots: Vec<Uuid> = selection
            .iter()
            .copied()
            .filter(|id| {
                !selection
                    .iter()
                    .any(|other| other != id && scene.subtree(*other).contains(id))
            })
            .collect();
        let world = self.app.world_mut();
        let index = world.resource::<ObjectIndex>();
        let entity_of: std::collections::HashMap<Uuid, Entity> = scene
            .objects
            .iter()
            .filter_map(|object| index.get(object.id).map(|entity| (object.id, entity)))
            .collect();
        let moving: Vec<Entity> = roots
            .iter()
            .flat_map(|id| scene.subtree(*id))
            .filter_map(|id| entity_of.get(&id).copied())
            .collect();
        let mut boxes = world.query::<(Entity, &Aabb, &GlobalTransform, &InheritedVisibility)>();
        let mut parents = world.query::<&ChildOf>();
        let surfaces: Vec<(Aabb, GlobalTransform)> = boxes
            .iter(world)
            .filter(|(entity, _, _, shown)| {
                shown.get()
                    && !std::iter::successors(Some(*entity), |e| {
                        parents.get(world, *e).ok().map(ChildOf::parent)
                    })
                    .any(|e| moving.contains(&e))
            })
            .map(|(_, aabb, transform, _)| (*aabb, *transform))
            .collect();

        let mut commands = Vec::new();
        for root in roots {
            let Some(object) = scene.object(root) else {
                continue;
            };
            let matrix = scene.world_matrix(root);
            // The lowest and highest points, and the middle, in the world.
            let points: Vec<Vec3> = match object.component::<ColliderData>() {
                Some(collider) => {
                    let half = match collider.shape {
                        engine_core::components::ColliderShape::Box { size } => {
                            Vec3::from_array(size) / 2.0
                        }
                        engine_core::components::ColliderShape::Sphere { radius } => {
                            Vec3::splat(radius)
                        }
                        engine_core::components::ColliderShape::Capsule { radius, height } => {
                            Vec3::new(radius, height / 2.0, radius)
                        }
                    };
                    box_corners(Vec3::ZERO, half)
                        .into_iter()
                        .map(|corner| matrix.transform_point3(corner))
                        .collect()
                }
                None => {
                    let mut found = Vec::new();
                    let entities: Vec<Entity> = scene
                        .subtree(root)
                        .into_iter()
                        .filter_map(|id| entity_of.get(&id).copied())
                        .collect();
                    for (entity, aabb, transform, _) in boxes.iter(world) {
                        let owned = std::iter::successors(Some(entity), |e| {
                            parents.get(world, *e).ok().map(ChildOf::parent)
                        })
                        .any(|e| entities.contains(&e));
                        if owned {
                            found.extend(
                                box_corners(aabb.center.into(), aabb.half_extents.into())
                                    .into_iter()
                                    .map(|corner| transform.transform_point(corner)),
                            );
                        }
                    }
                    found
                }
            };
            if points.is_empty() {
                continue;
            }
            let bottom = points.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
            let top = points.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
            let middle = points.iter().copied().sum::<Vec3>() / points.len() as f32;
            let surface =
                surface_under(&surfaces, Vec3::new(middle.x, top + 0.001, middle.z)).unwrap_or(0.0);
            let lift = surface - bottom;
            if lift.abs() < 1e-4 {
                continue;
            }
            // The new place, in the space of the parent.
            let (_, _, position) = matrix.to_scale_rotation_translation();
            let target = position + Vec3::Y * lift;
            let local = match object.parent {
                Some(parent) => scene
                    .world_matrix(parent)
                    .inverse()
                    .transform_point3(target),
                None => target,
            };
            commands.push(SceneCommand::SetProperty {
                id: root,
                component: TransformData::NAME.into(),
                path: vec!["position".into()],
                value: json_floats(&local.to_array()),
            });
        }
        if commands.is_empty() {
            return Ok(false);
        }
        self.execute("Drop to Ground", &commands)?;
        Ok(true)
    }

    /// Asks for a picture of the viewport, written as PNG after a later tick.
    pub fn request_screenshot(&mut self, path: &Path) -> Result<(), String> {
        if self.window.is_none() {
            return Err("no viewport attached".into());
        }
        let path: PathBuf = path.into();
        self.drawing_app()
            .world_mut()
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
        Ok(())
    }

    /// The whole scene document as JSON, for the host to show:
    /// `{"revision", "modified", "undoLabel", "redoLabel", "project", "scene"}`,
    /// where `project` and `scene` have the same shape as the files on disk.
    ///
    /// The host reads it once, then again only when `scene_revision` in
    /// [`EditorState`] changes. It is never needed once per frame.
    pub fn scene_snapshot_json(&self) -> Result<String, String> {
        serde_json::to_string(&json!({
            "revision": self.editor.revision(),
            "modified": self.editor.is_modified(),
            "undoLabel": self.editor.undo_label(),
            "redoLabel": self.editor.redo_label(),
            "project": self.project,
            "scene": self.editor.scene(),
            // Links that will not run as written. They never stop the game.
            "bindingProblems": engine_core::bindings::problems(self.editor.scene()),
        }))
        .map_err(|error| format!("cannot encode the scene: {error}"))
    }

    fn orbit_camera_ref(&self) -> Option<OrbitCamera> {
        let world = self.app.world();
        let mut cameras = world.try_query::<&OrbitCamera>()?;
        cameras.iter(world).next().copied()
    }

    pub fn orbit_camera(&mut self) -> Option<OrbitCamera> {
        let world = self.app.world_mut();
        world.query::<&OrbitCamera>().iter(world).next().copied()
    }

    pub fn stats(&self) -> SessionStats {
        let world = self.app.world();
        let mut sorted: Vec<f32> = self
            .timings
            .iter()
            .map(|duration| duration.as_secs_f32() * 1000.0)
            .collect();
        sorted.sort_by(f32::total_cmp);
        let percentile = |fraction: f32| {
            sorted
                .get(((sorted.len() as f32 - 1.0) * fraction).round() as usize)
                .copied()
                .unwrap_or(0.0)
        };
        let drawing = match &self.play {
            Some(play) => play.app.world(),
            None => world,
        };
        let (width, height) = self
            .window
            .and_then(|window| drawing.get::<Window>(window))
            .map_or((0, 0), |window| {
                (
                    window.resolution.physical_width(),
                    window.resolution.physical_height(),
                )
            });
        SessionStats {
            ticks: self.ticks,
            objects: world
                .get_resource::<ObjectIndex>()
                .map_or(0, |index| index.len() as u32),
            tick_ms_p50: percentile(0.5),
            tick_ms_p95: percentile(0.95),
            tick_ms_max: sorted.last().copied().unwrap_or(0.0),
            viewport_attached: self.window.is_some(),
            viewport_width_px: width,
            viewport_height_px: height,
        }
    }
}

/// Bevy's plugins for a world hosted by Studio: no window system, assets
/// read from the project. Logging is installed by the first world only.
/// Both worlds draw the game interface: the editing one as a preview.
fn base_plugins(project_root: &Path) -> bevy::app::PluginGroupBuilder {
    let plugins = DefaultPlugins
        .set(WindowPlugin {
            primary_window: None,
            exit_condition: ExitCondition::DontExit,
            close_when_requested: false,
            ..default()
        })
        .set(AssetPlugin {
            file_path: project_root.join("assets").to_string_lossy().into_owned(),
            ..default()
        });
    // Bevy's render thread stays enabled: the host's tick only runs the
    // simulation and hands the frame over (measured in docs/STATUS.md).
    if LOGGING_INSTALLED.swap(true, Ordering::SeqCst) {
        plugins.disable::<LogPlugin>()
    } else {
        // Warnings and errors also go to the console of the game.
        plugins.set(LogPlugin {
            custom_layer: console_layer,
            ..default()
        })
    }
}

/// Same steps as Bevy's default runner, without ever handing it control.
fn finish_plugins(app: &mut App) {
    while app.plugins_state() == PluginsState::Adding {
        bevy::tasks::tick_global_task_pools_on_main_thread();
    }
    app.finish();
    app.cleanup();
}

/// Creates the window entity a world draws into, on the host's view.
fn spawn_host_window(
    app: &mut App,
    host_view: &WindowWrapper<HostView>,
    size: ViewportSize,
) -> Result<Entity, String> {
    let handle = RawHandleWrapper::new(host_view)
        .map_err(|error| format!("cannot use the host view: {error}"))?;
    let world = app.world_mut();
    let window = world
        .spawn((
            Window {
                title: "D2O Studio viewport".into(),
                resolution: resolution(size),
                // The host calls `tick` from its display link, so frames are
                // already paced. Without this the render thread waits for the
                // display and `tick` waits for the render thread.
                present_mode: PresentMode::AutoNoVsync,
                ..default()
            },
            PrimaryWindow,
            handle,
        ))
        .id();
    // winit normally announces windows. Without it, cameras created before
    // the window would never learn their render target.
    world.write_message(WindowCreated { window });
    world.write_message(WindowResized {
        window,
        width: size.width_px as f32 / size.scale,
        height: size.height_px as f32 / size.scale,
    });
    Ok(window)
}

/// Removes the window of a world and lets it release the surface.
fn despawn_host_window(app: &mut App, window: Entity) {
    app.world_mut().despawn(window);
    // Extraction sees the removal on the next update and the render world
    // drops the surface; a second update lets deferred cleanup run.
    app.update();
    app.update();
}

/// The physical key behind a macOS virtual key code (`NSEvent.keyCode`).
/// The names are those of a US keyboard; the codes are positions.
/// The game's mouse button for a button of the viewport.
pub fn game_mouse_button(button: crate::PointerButton) -> MouseButton {
    match button {
        crate::PointerButton::Primary => MouseButton::Left,
        crate::PointerButton::Secondary => MouseButton::Right,
        crate::PointerButton::Middle => MouseButton::Middle,
    }
}

pub fn key_code(mac_key: u16) -> Option<KeyCode> {
    Some(match mac_key {
        0 => KeyCode::KeyA,
        1 => KeyCode::KeyS,
        2 => KeyCode::KeyD,
        3 => KeyCode::KeyF,
        4 => KeyCode::KeyH,
        5 => KeyCode::KeyG,
        6 => KeyCode::KeyZ,
        7 => KeyCode::KeyX,
        8 => KeyCode::KeyC,
        9 => KeyCode::KeyV,
        11 => KeyCode::KeyB,
        12 => KeyCode::KeyQ,
        13 => KeyCode::KeyW,
        14 => KeyCode::KeyE,
        15 => KeyCode::KeyR,
        16 => KeyCode::KeyY,
        17 => KeyCode::KeyT,
        18 => KeyCode::Digit1,
        19 => KeyCode::Digit2,
        20 => KeyCode::Digit3,
        21 => KeyCode::Digit4,
        22 => KeyCode::Digit6,
        23 => KeyCode::Digit5,
        25 => KeyCode::Digit9,
        26 => KeyCode::Digit7,
        28 => KeyCode::Digit8,
        29 => KeyCode::Digit0,
        31 => KeyCode::KeyO,
        32 => KeyCode::KeyU,
        34 => KeyCode::KeyI,
        35 => KeyCode::KeyP,
        36 => KeyCode::Enter,
        37 => KeyCode::KeyL,
        38 => KeyCode::KeyJ,
        40 => KeyCode::KeyK,
        45 => KeyCode::KeyN,
        46 => KeyCode::KeyM,
        48 => KeyCode::Tab,
        49 => KeyCode::Space,
        53 => KeyCode::Escape,
        55 => KeyCode::SuperLeft,
        56 => KeyCode::ShiftLeft,
        58 => KeyCode::AltLeft,
        59 => KeyCode::ControlLeft,
        60 => KeyCode::ShiftRight,
        61 => KeyCode::AltRight,
        62 => KeyCode::ControlRight,
        123 => KeyCode::ArrowLeft,
        124 => KeyCode::ArrowRight,
        125 => KeyCode::ArrowDown,
        126 => KeyCode::ArrowUp,
        _ => return None,
    })
}

/// Color of a drawn wall when no wall was drawn before: a light gray.
const DEFAULT_WALL_COLOR: [f32; 4] = [0.72, 0.72, 0.74, 1.0];

fn resolution(size: ViewportSize) -> WindowResolution {
    let mut resolution = WindowResolution::default();
    resolution.set_scale_factor(size.scale);
    resolution.set_physical_resolution(size.width_px, size.height_px);
    resolution
}

fn spawn_editor_camera(mut commands: Commands) {
    let orbit = OrbitCamera::looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::new(4.5, 3.5, 7.5));
    commands.spawn((
        Name::new("Editor Camera"),
        Camera3d::default(),
        // The scene's cameras are silenced: the interface is drawn here.
        IsDefaultUiCamera,
        orbit.transform(),
        orbit,
    ));
}

/// The interface switch and the selection, for the interface drawn over
/// the scene: a text hidden at start shows while selected.
fn preview_interface(tools: Res<EditorTools>, mut preview: ResMut<InterfacePreview>) {
    let wanted = InterfacePreview {
        hidden: !tools.show_interface,
        revealed: tools.selection().to_vec(),
    };
    if *preview != wanted {
        *preview = wanted;
    }
}

/// In the editor the viewport is drawn by the editor camera, not by the
/// cameras that belong to the scene. Called after every rebuild of the world.
fn silence_scene_cameras(world: &mut World) {
    let mut cameras = world.query_filtered::<&mut Camera, With<ObjectId>>();
    for mut camera in cameras.iter_mut(world) {
        camera.is_active = false;
    }
}

/// The eight corners of a box.
fn box_corners(center: Vec3, half: Vec3) -> [Vec3; 8] {
    std::array::from_fn(|index| {
        let sign = Vec3::new(
            if index & 1 == 0 { -1.0 } else { 1.0 },
            if index & 2 == 0 { -1.0 } else { 1.0 },
            if index & 4 == 0 { -1.0 } else { 1.0 },
        );
        center + half * sign
    })
}

/// The height of the first surface below `from`, going straight down,
/// among drawn boxes. A box that `from` is inside of gives its top: what
/// is sunk in it comes back up on it.
fn surface_under(surfaces: &[(Aabb, GlobalTransform)], from: Vec3) -> Option<f32> {
    let mut best: Option<f32> = None;
    for (aabb, transform) in surfaces {
        let inverse = transform.affine().inverse();
        if !inverse.is_finite() {
            continue;
        }
        let center: Vec3 = aabb.center.into();
        let half: Vec3 = aabb.half_extents.into();
        let local = inverse.transform_point3(from);
        let inside = ((local - center).abs() - half).max_element() <= 0.0;
        // The direction is carried into the box's space with the point, so
        // `t` counts world meters straight down.
        let height = if inside {
            // Its top above this point: cast from high above it.
            let high = from + Vec3::Y * 10_000.0;
            ray_aabb(
                inverse.transform_point3(high),
                inverse.transform_vector3(Vec3::NEG_Y),
                center,
                half,
            )
            .map(|t| high.y - t)
        } else {
            ray_aabb(local, inverse.transform_vector3(Vec3::NEG_Y), center, half)
                .map(|t| from.y - t)
        };
        if let Some(height) = height
            && (inside || height <= from.y + 1e-3)
            && best.is_none_or(|best| height > best)
        {
            best = Some(height);
        }
    }
    best
}

/// `f32` values as JSON numbers written the short way (see `to_value`).
fn json_floats(values: &[f32]) -> serde_json::Value {
    engine_core::components::to_value(&values)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The accent the host sends is what the selection is drawn in. Tested on
    /// the tools: a whole session opens a window system, which a test thread
    /// must not do on macOS.
    #[test]
    fn the_surface_under_a_point_is_the_first_one_going_down() {
        let unit = Aabb::from_min_max(Vec3::splat(-0.5), Vec3::splat(0.5));
        let placed = |translation: Vec3, scale: Vec3| {
            GlobalTransform::from(Transform::from_translation(translation).with_scale(scale))
        };
        // A floor whose top is at 0, and a crate on it whose top is at 1.5.
        let surfaces = [
            (
                unit,
                placed(Vec3::new(0.0, -0.5, 0.0), Vec3::new(20.0, 1.0, 20.0)),
            ),
            (unit, placed(Vec3::new(0.0, 1.0, 0.0), Vec3::ONE)),
        ];
        let near = |a: Option<f32>, b: f32| a.is_some_and(|a| (a - b).abs() < 1e-4);
        assert!(
            near(surface_under(&surfaces, Vec3::new(0.0, 3.0, 0.0)), 1.5),
            "on the crate"
        );
        assert!(
            near(surface_under(&surfaces, Vec3::new(5.0, 3.0, 0.0)), 0.0),
            "beside it"
        );
        assert!(
            near(surface_under(&surfaces, Vec3::new(5.0, -0.2, 0.0)), 0.0),
            "sunk in the floor"
        );
        assert!(
            near(surface_under(&surfaces, Vec3::new(0.0, 1.2, 0.0)), 1.5),
            "sunk in the crate"
        );
        assert_eq!(
            surface_under(&surfaces, Vec3::new(50.0, 3.0, 0.0)),
            None,
            "nothing below"
        );
        // A tilted box: its top under the point, not its center.
        let tilted = [(
            unit,
            GlobalTransform::from(Transform::from_rotation(Quat::from_rotation_z(
                std::f32::consts::FRAC_PI_4,
            ))),
        )];
        let top = surface_under(&tilted, Vec3::new(0.0, 3.0, 0.0)).unwrap();
        assert!(
            (top - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-3,
            "{top}"
        );
    }

    #[test]
    fn the_accent_sent_by_the_host_colors_the_selection() {
        let mut tools = EditorTools::with_grid();
        assert_eq!(
            tools.accent, None,
            "macOS's default blue until the host says"
        );
        tools.set_accent(1.0, 0.25, 0.5);
        assert_eq!(tools.accent, Some(Color::srgb(1.0, 0.25, 0.5)));
    }
}
