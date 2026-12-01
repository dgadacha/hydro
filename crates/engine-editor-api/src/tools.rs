//! Viewport tools: selection, picking, and the move, rotate and scale gizmos.
//!
//! While a handle is dragged only the entities move. The scene document is
//! changed once, when the button is released, as a single undoable step.

use bevy::camera::primitives::Aabb;
use bevy::gizmos::config::{GizmoConfigGroup, GizmoConfigStore};
use bevy::math::Affine3A;
use bevy::prelude::*;
use engine_core::Uuid;
use engine_runtime::{ObjectId, ObjectIndex};

use crate::camera::OrbitCamera;
use crate::viewport::{PointerButton, ViewportInput, ViewportInputQueue};

/// A press that moves less than this, in points, is a click.
const CLICK_SLOP: f32 = 3.0;
/// How close to a handle the pointer must be, in points.
const HANDLE_REACH: f32 = 9.0;
/// Handle length as a fraction of the distance to the camera.
const HANDLE_SCALE: f32 = 0.16;
const MIN_SCALE: f32 = 0.001;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tool {
    #[default]
    Select,
    Move,
    Rotate,
    Scale,
    /// Draws walls: a drag on the ground makes one, from where it started to
    /// where it ends.
    Wall,
}

/// Axes the move and rotate handles follow. Scale always follows the object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Space {
    #[default]
    World,
    Local,
}

/// New local transforms to write to the document when a drag ends.
#[derive(Debug, Clone, PartialEq)]
pub struct GizmoCommit {
    pub tool: Tool,
    pub changes: Vec<(Uuid, Transform)>,
}

/// A wall drawn with the wall tool, on the ground, along its center line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallSegment {
    pub start: Vec3,
    pub end: Vec3,
}

/// Height of a drawn wall, in meters.
pub const WALL_HEIGHT: f32 = 4.0;
/// Thickness of a drawn wall, in meters.
pub const WALL_THICKNESS: f32 = 0.5;
/// A drag shorter than this draws nothing: it was a click.
pub const MIN_WALL_LENGTH: f32 = 0.25;

impl WallSegment {
    /// Where the wall's box goes: centered on the segment, standing on the
    /// ground, its X along the segment. It is one thickness longer than the
    /// segment, so that walls drawn corner to corner close the corner.
    /// None for a segment too short to be a wall.
    pub fn transform(&self) -> Option<Transform> {
        let along = Vec3::new(self.end.x - self.start.x, 0.0, self.end.z - self.start.z);
        let length = along.length();
        if !length.is_finite() || length < MIN_WALL_LENGTH {
            return None;
        }
        let middle = (self.start + self.end) / 2.0;
        Some(Transform {
            translation: Vec3::new(middle.x, WALL_HEIGHT / 2.0, middle.z),
            rotation: Quat::from_rotation_y((-along.z).atan2(along.x)),
            scale: Vec3::new(length + WALL_THICKNESS, WALL_HEIGHT, WALL_THICKNESS),
        })
    }
}

#[derive(Debug, Clone)]
struct Target {
    id: Uuid,
    entity: Entity,
    start: Transform,
    start_world: Vec3,
    start_world_rotation: Quat,
    /// World transform of the parent, identity at the root.
    parent: Affine3A,
}

#[derive(Debug, Clone)]
struct Drag {
    tool: Tool,
    axis_index: usize,
    axis: Vec3,
    pivot: Vec3,
    size: f32,
    /// Where the drag started: a distance along the axis, or a direction in
    /// the rotation plane.
    start_param: f32,
    start_vector: Vec3,
    targets: Vec<Target>,
}

#[derive(Debug, Clone, Copy)]
struct Press {
    at: Vec2,
    moved: bool,
}

/// State of the viewport tools.
#[derive(Resource, Debug, Default)]
pub struct EditorTools {
    pub tool: Tool,
    pub space: Space,
    pub show_grid: bool,
    /// Moves, sizes and turns stop on round values: see [`snap`].
    pub snap: bool,
    /// The game interface (UI Texts, crosshairs) is drawn over the scene.
    pub show_interface: bool,
    /// The accent the user chose in macOS, given by the host. The selection
    /// is drawn in it; macOS's default blue until the host says.
    pub accent: Option<Color>,
    selection: Vec<Uuid>,
    /// Grows whenever the selection changes, from the host or from a click.
    pub selection_revision: u64,
    pointer: Vec2,
    hover: Option<usize>,
    press: Option<Press>,
    drag: Option<Drag>,
    pending: Option<GizmoCommit>,
    /// The wall being drawn: while the button is held, or after a click
    /// until the next one.
    wall_draft: Option<WallSegment>,
    /// Where the pointer was when the wall's first point was pressed: a
    /// release far from it ends a dragged wall, a release close to it
    /// waits for a second click.
    wall_press: Option<Vec2>,
    /// Where a wall would start: the snapped point of the ground under the
    /// pointer, while the wall tool is chosen.
    wall_hover: Option<Vec3>,
    /// A drawn wall waiting to be added to the document.
    pending_wall: Option<WallSegment>,
    /// The last wall drawn: the next one takes its color.
    pub last_wall: Option<Uuid>,
    cancel_requested: bool,
}

impl EditorTools {
    /// The accent the user chose in macOS, sRGB from 0 to 1: the selection
    /// is drawn in it from now on.
    pub fn set_accent(&mut self, red: f32, green: f32, blue: f32) {
        self.accent = Some(Color::srgb(red, green, blue));
    }

    /// Tools as a new session has them: selection tool, grid shown,
    /// snapping on.
    pub fn with_grid() -> Self {
        Self {
            show_grid: true,
            snap: true,
            show_interface: true,
            ..Self::default()
        }
    }

    pub fn selection(&self) -> &[Uuid] {
        &self.selection
    }

    /// Replaces the selection. Returns whether it changed.
    pub fn select(&mut self, ids: Vec<Uuid>) -> bool {
        if self.selection == ids {
            return false;
        }
        self.selection = ids;
        self.selection_revision += 1;
        true
    }

    /// Axis of the handle under the pointer or being dragged: 0, 1 or 2.
    pub fn hovered_axis(&self) -> Option<usize> {
        self.hover
    }

    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// Asks to abandon the drag in progress; applied on the next tick.
    pub fn request_cancel(&mut self) {
        self.cancel_requested = true;
    }

    pub(crate) fn take_wall(&mut self) -> Option<WallSegment> {
        self.pending_wall.take()
    }

    /// The wall being drawn, for the overlay.
    pub fn wall_draft(&self) -> Option<WallSegment> {
        self.wall_draft
    }

    /// The point of the ground the wall tool aims at: the end of the wall
    /// being drawn, or where the next one would start.
    pub fn wall_cursor(&self) -> Option<Vec3> {
        self.wall_draft.map(|draft| draft.end).or(self.wall_hover)
    }

    /// Length of the wall being drawn, end to end, in meters.
    pub fn wall_length(&self) -> Option<f32> {
        self.wall_draft.map(|draft| {
            Vec2::new(draft.end.x - draft.start.x, draft.end.z - draft.start.z).length()
        })
    }

    pub(crate) fn take_commit(&mut self) -> Option<GizmoCommit> {
        self.pending.take()
    }
}

/// Lines drawn over the scene: selection outline and handles.
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct OverlayGizmos;

pub(crate) fn configure_gizmos(mut store: ResMut<GizmoConfigStore>) {
    let (config, _) = store.config_mut::<OverlayGizmos>();
    config.depth_bias = -1.0; // always in front of the scene
    config.line.width = 2.5;
    let (config, _) = store.config_mut::<DefaultGizmoConfigGroup>();
    config.line.width = 1.0;
}

// MARK: Geometry

/// Distance along a ray to an axis-aligned box, or `None` when it misses.
/// The direction does not have to be normalized.
pub fn ray_aabb(origin: Vec3, direction: Vec3, center: Vec3, half: Vec3) -> Option<f32> {
    let half = half.max(Vec3::splat(1e-4)); // a flat plane still has a thickness
    let (mut near, mut far) = (0.0_f32, f32::INFINITY);
    for axis in 0..3 {
        let (o, d) = (origin[axis] - center[axis], direction[axis]);
        if d.abs() < 1e-9 {
            if o.abs() > half[axis] {
                return None;
            }
            continue;
        }
        let (a, b) = ((-half[axis] - o) / d, (half[axis] - o) / d);
        near = near.max(a.min(b));
        far = far.min(a.max(b));
        if near > far {
            return None;
        }
    }
    Some(near)
}

/// Position along the axis line (`axis_origin + t * axis`) of the point
/// closest to a ray. `None` when the two are parallel.
pub fn closest_on_axis(
    ray_origin: Vec3,
    ray_direction: Vec3,
    axis_origin: Vec3,
    axis: Vec3,
) -> Option<f32> {
    let w = axis_origin - ray_origin;
    let (a, b, c) = (
        axis.dot(axis),
        axis.dot(ray_direction),
        ray_direction.dot(ray_direction),
    );
    let denominator = a * c - b * b;
    if denominator.abs() < 1e-6 * a * c {
        return None;
    }
    Some((b * ray_direction.dot(w) - c * axis.dot(w)) / denominator)
}

/// Where a ray crosses the plane through `point` with the given normal.
/// `None` when the ray runs along the plane or points away from it.
pub fn ray_plane(origin: Vec3, direction: Vec3, point: Vec3, normal: Vec3) -> Option<Vec3> {
    let facing = direction.dot(normal);
    if facing.abs() < 0.03 * direction.length() * normal.length() {
        return None;
    }
    let t = (point - origin).dot(normal) / facing;
    (t > 0.0).then(|| origin + direction * t)
}

pub fn distance_to_segment(point: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let length = ab.length_squared();
    let t = if length > 0.0 {
        ((point - a).dot(ab) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    point.distance(a + ab * t)
}

/// Signed angle from `from` to `to` around `axis`, in radians.
pub fn signed_angle(from: Vec3, to: Vec3, axis: Vec3) -> f32 {
    from.cross(to).dot(axis).atan2(from.dot(to))
}

/// The eight corners of a box in world space.
fn corners(aabb: &Aabb, transform: &GlobalTransform) -> [Vec3; 8] {
    let (center, half) = (Vec3::from(aabb.center), Vec3::from(aabb.half_extents));
    std::array::from_fn(|index| {
        let sign = Vec3::new(
            if index & 1 == 0 { -1.0 } else { 1.0 },
            if index & 2 == 0 { -1.0 } else { 1.0 },
            if index & 4 == 0 { -1.0 } else { 1.0 },
        );
        transform.transform_point(center + half * sign)
    })
}

/// Pivot, axes and size of the handles for the current selection.
#[derive(Debug, Clone, Copy)]
struct Frame {
    pivot: Vec3,
    axes: [Vec3; 3],
    size: f32,
}

fn frame(
    tools: &EditorTools,
    index: &ObjectIndex,
    transforms: &Query<&GlobalTransform>,
    camera: &GlobalTransform,
) -> Option<Frame> {
    // No handles to select or draw walls with.
    if matches!(tools.tool, Tool::Select | Tool::Wall) {
        return None;
    }
    let primary = index.get(*tools.selection.last()?)?;
    let (_, rotation, pivot) = transforms
        .get(primary)
        .ok()?
        .to_scale_rotation_translation();
    let local = tools.tool == Tool::Scale || tools.space == Space::Local;
    let axes = [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| if local { rotation * axis } else { axis });
    let size = (camera.translation().distance(pivot) * HANDLE_SCALE).max(0.01);
    Some(Frame { pivot, axes, size })
}

/// Points of the handle of one axis, to draw it or to measure the distance
/// of the pointer to it.
fn handle_points(tool: Tool, frame: &Frame, axis: usize) -> Vec<Vec3> {
    match tool {
        Tool::Rotate => {
            let normal = frame.axes[axis];
            let (u, v) = normal.any_orthonormal_pair();
            (0..=48)
                .map(|step| {
                    let angle = step as f32 / 48.0 * std::f32::consts::TAU;
                    frame.pivot + (u * angle.cos() + v * angle.sin()) * frame.size
                })
                .collect()
        }
        _ => vec![frame.pivot, frame.pivot + frame.axes[axis] * frame.size],
    }
}

fn hovered_axis(
    tool: Tool,
    frame: &Frame,
    pointer: Vec2,
    camera: &Camera,
    camera_transform: &GlobalTransform,
) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for axis in 0..3 {
        let points: Vec<Vec2> = handle_points(tool, frame, axis)
            .into_iter()
            .filter_map(|point| camera.world_to_viewport(camera_transform, point).ok())
            .collect();
        for pair in points.windows(2) {
            let distance = distance_to_segment(pointer, pair[0], pair[1]);
            if distance <= HANDLE_REACH && best.is_none_or(|(_, nearest)| distance < nearest) {
                best = Some((axis, distance));
            }
        }
    }
    best.map(|(axis, _)| axis)
}

// MARK: Snapping

/// Step of a snapped move, in meters. Walls half a meter thick line up on it.
pub const MOVE_STEP: f32 = 0.25;
/// Step of a snapped size: scale values, which are meters for the built-in shapes.
pub const SCALE_STEP: f32 = 0.25;
/// Step of a snapped turn, in degrees.
pub const ROTATE_STEP_DEGREES: f32 = 15.0;

fn round_to(value: f32, step: f32) -> f32 {
    (value / step).round() * step
}

/// The distance to move along `axis`, from `start`, close to `distance`.
/// Along an axis of the world the object lands on a multiple of
/// [`MOVE_STEP`]; along any other axis it moves by a whole number of steps.
pub(crate) fn snap_move(start: Vec3, axis: Vec3, distance: f32) -> f32 {
    let index = (0..3).find(|&i| axis[i].abs() > 0.999);
    match index {
        Some(i) => (round_to(start[i] + axis[i] * distance, MOVE_STEP) - start[i]) / axis[i],
        None => round_to(distance, MOVE_STEP),
    }
}

/// A scale value on a multiple of [`SCALE_STEP`], never zero.
pub(crate) fn snap_scale(value: f32) -> f32 {
    let snapped = round_to(value.abs(), SCALE_STEP).max(SCALE_STEP);
    if value < 0.0 { -snapped } else { snapped }
}

/// An angle in radians on a multiple of [`ROTATE_STEP_DEGREES`].
pub(crate) fn snap_angle(radians: f32) -> f32 {
    round_to(radians, ROTATE_STEP_DEGREES.to_radians())
}

// MARK: Systems

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn drive_editor_input(
    mut queue: ResMut<ViewportInputQueue>,
    mut tools: ResMut<EditorTools>,
    index: Res<ObjectIndex>,
    mut cameras: Query<(
        &mut OrbitCamera,
        &mut Transform,
        &mut Projection,
        &Camera,
        &GlobalTransform,
    )>,
    mut objects: Query<(&mut Transform, Option<&ChildOf>), Without<OrbitCamera>>,
    globals: Query<&GlobalTransform>,
    pickable: Query<(Entity, &Aabb, &GlobalTransform, &InheritedVisibility)>,
    parents: Query<&ChildOf>,
    ids: Query<&ObjectId>,
) {
    let events = std::mem::take(&mut queue.0);
    let Ok((mut orbit, mut camera_transform, mut projection, camera, camera_global)) =
        cameras.single_mut()
    else {
        return;
    };
    let tools = &mut *tools;

    let cancelled = std::mem::take(&mut tools.cancel_requested);
    if cancelled || tools.tool != Tool::Wall {
        // Escape, or another tool: no wall is being drawn any more.
        tools.wall_draft = None;
        tools.wall_press = None;
    }
    if cancelled && let Some(drag) = tools.drag.take() {
        for target in &drag.targets {
            if let Ok((mut transform, _)) = objects.get_mut(target.entity) {
                *transform = target.start;
            }
        }
    }

    let mut camera_moved = false;
    for event in events {
        if tools.tool == Tool::Wall && draw_wall(tools, event, camera, camera_global, &mut orbit) {
            continue; // the camera must not move while a wall is drawn
        }
        match event {
            ViewportInput::PointerMoved { x, y } => {
                tools.pointer = Vec2::new(x, y);
                if let Some(press) = &mut tools.press
                    && press.at.distance(tools.pointer) > CLICK_SLOP
                {
                    press.moved = true;
                }
                if let Some(drag) = &tools.drag {
                    if let Ok(ray) = camera.viewport_to_world(camera_global, tools.pointer) {
                        preview(drag, tools.snap, ray, &mut objects);
                    }
                    // The camera still learns where the pointer is.
                    orbit.bypass_change_detection().track_pointer(tools.pointer);
                    continue;
                }
            }
            ViewportInput::PointerButton {
                button: PointerButton::Primary,
                pressed: true,
            } => {
                let handle = frame(tools, &index, &globals, camera_global).and_then(|frame| {
                    hovered_axis(tools.tool, &frame, tools.pointer, camera, camera_global)
                        .map(|axis| (frame, axis))
                });
                if let Some((frame, axis)) = handle
                    && let Ok(ray) = camera.viewport_to_world(camera_global, tools.pointer)
                    && let Some(drag) =
                        begin_drag(tools, frame, axis, ray, &index, &objects, &globals)
                {
                    tools.drag = Some(drag);
                    tools.press = None;
                    continue; // the camera must not orbit
                }
                tools.press = Some(Press {
                    at: tools.pointer,
                    moved: false,
                });
            }
            ViewportInput::PointerButton {
                button: PointerButton::Primary,
                pressed: false,
            } => {
                if let Some(drag) = tools.drag.take() {
                    let changes: Vec<(Uuid, Transform)> = drag
                        .targets
                        .iter()
                        .filter_map(|target| {
                            let (transform, _) = objects.get(target.entity).ok()?;
                            (*transform != target.start).then_some((target.id, *transform))
                        })
                        .collect();
                    if !changes.is_empty() {
                        tools.pending = Some(GizmoCommit {
                            tool: drag.tool,
                            changes,
                        });
                    }
                    continue;
                }
                if let Some(press) = tools.press.take()
                    && !press.moved
                    && let Ok(ray) = camera.viewport_to_world(camera_global, press.at)
                {
                    let hit = pick(ray, &pickable, &parents, &ids);
                    tools.select(hit.into_iter().collect());
                }
            }
            _ => {}
        }
        camera_moved |= orbit.bypass_change_detection().apply(event);
    }
    if camera_moved {
        orbit.set_changed();
        *camera_transform = orbit.transform();
        if orbit.top {
            // Zooming the top view changes how much ground it shows.
            *projection = orbit.projection();
        }
    }

    tools.wall_hover = (tools.tool == Tool::Wall && tools.wall_draft.is_none())
        .then(|| ground_point(tools, tools.pointer, camera, camera_global))
        .flatten();

    tools.hover = if tools.drag.is_some() {
        tools.drag.as_ref().map(|drag| drag.axis_index)
    } else if orbit.is_busy() {
        None
    } else {
        frame(tools, &index, &globals, camera_global).and_then(|frame| {
            hovered_axis(tools.tool, &frame, tools.pointer, camera, camera_global)
        })
    };
}

/// The point of the ground (Y = 0) under `at`, snapped when snapping is on.
fn ground_point(
    tools: &EditorTools,
    at: Vec2,
    camera: &Camera,
    camera_global: &GlobalTransform,
) -> Option<Vec3> {
    let ray = camera.viewport_to_world(camera_global, at).ok()?;
    let hit = ray_plane(ray.origin, *ray.direction, Vec3::ZERO, Vec3::Y)?;
    Some(if tools.snap {
        Vec3::new(round_to(hit.x, MOVE_STEP), 0.0, round_to(hit.z, MOVE_STEP))
    } else {
        Vec3::new(hit.x, 0.0, hit.z)
    })
}

/// The wall tool. Two ways to draw:
/// - press, drag, release: one wall from where the button went down to
///   where it came up;
/// - click, then click again: one wall between the two clicks, and the next
///   one starts at the second click, so that a room is drawn corner after
///   corner. Escape ends the chain.
///
/// Returns true when the event was used.
fn draw_wall(
    tools: &mut EditorTools,
    event: ViewportInput,
    camera: &Camera,
    camera_global: &GlobalTransform,
    orbit: &mut Mut<OrbitCamera>,
) -> bool {
    let ground = |tools: &EditorTools, at: Vec2| ground_point(tools, at, camera, camera_global);
    match event {
        ViewportInput::PointerButton {
            button: PointerButton::Primary,
            pressed: true,
        } => {
            let Some(point) = ground(tools, tools.pointer) else {
                return false;
            };
            if let Some(draft) = tools.wall_draft {
                // The second click of a chain: this wall ends here, the next
                // one starts here. A click on the start itself does nothing.
                let wall = WallSegment {
                    start: draft.start,
                    end: point,
                };
                if wall.transform().is_some() {
                    tools.pending_wall = Some(wall);
                    tools.wall_draft = Some(WallSegment {
                        start: point,
                        end: point,
                    });
                }
                return true;
            }
            tools.wall_draft = Some(WallSegment {
                start: point,
                end: point,
            });
            tools.wall_press = Some(tools.pointer);
            true
        }
        ViewportInput::PointerMoved { x, y } if tools.wall_draft.is_some() => {
            tools.pointer = Vec2::new(x, y);
            if let Some(end) = ground(tools, tools.pointer)
                && let Some(draft) = &mut tools.wall_draft
            {
                draft.end = end;
            }
            orbit.bypass_change_detection().track_pointer(tools.pointer);
            true
        }
        ViewportInput::PointerButton {
            button: PointerButton::Primary,
            pressed: false,
        } => {
            let Some(pressed_at) = tools.wall_press.take() else {
                // The release of a chained click, or of nothing.
                return tools.wall_draft.is_some();
            };
            if pressed_at.distance(tools.pointer) > CLICK_SLOP {
                // A drag: one wall, from the press to here.
                if let Some(draft) = tools.wall_draft.take()
                    && draft.transform().is_some()
                {
                    tools.pending_wall = Some(draft);
                }
            }
            // A click: the wall waits for the second click.
            true
        }
        _ => false,
    }
}

/// The scene object under a ray: the nearest mesh box hit, then up to the
/// object that owns that mesh.
fn pick(
    ray: Ray3d,
    pickable: &Query<(Entity, &Aabb, &GlobalTransform, &InheritedVisibility)>,
    parents: &Query<&ChildOf>,
    ids: &Query<&ObjectId>,
) -> Option<Uuid> {
    let mut best: Option<(Uuid, f32)> = None;
    for (entity, aabb, transform, visibility) in pickable {
        if !visibility.get() {
            continue;
        }
        let inverse = transform.affine().inverse();
        if !inverse.is_finite() {
            continue; // zero scale
        }
        let Some(t) = ray_aabb(
            inverse.transform_point3(ray.origin),
            inverse.transform_vector3(*ray.direction),
            aabb.center.into(),
            aabb.half_extents.into(),
        ) else {
            continue;
        };
        if best.is_some_and(|(_, nearest)| t >= nearest) {
            continue;
        }
        // A model is made of child entities: go up to the scene object.
        let mut owner = entity;
        let id = loop {
            if let Ok(id) = ids.get(owner) {
                break Some(id.0);
            }
            match parents.get(owner) {
                Ok(parent) => owner = parent.parent(),
                Err(_) => break None,
            }
        };
        if let Some(id) = id {
            best = Some((id, t));
        }
    }
    best.map(|(id, _)| id)
}

fn begin_drag(
    tools: &EditorTools,
    frame: Frame,
    axis_index: usize,
    ray: Ray3d,
    index: &ObjectIndex,
    objects: &Query<(&mut Transform, Option<&ChildOf>), Without<OrbitCamera>>,
    globals: &Query<&GlobalTransform>,
) -> Option<Drag> {
    let axis = frame.axes[axis_index];
    let (start_param, start_vector) = match tools.tool {
        Tool::Rotate => {
            let hit = ray_plane(ray.origin, *ray.direction, frame.pivot, axis)?;
            (0.0, (hit - frame.pivot).normalize_or_zero())
        }
        _ => (
            closest_on_axis(ray.origin, *ray.direction, frame.pivot, axis)?,
            Vec3::ZERO,
        ),
    };
    // A selected child of a selected parent moves with its parent.
    let entities: Vec<(Uuid, Entity)> = tools
        .selection
        .iter()
        .filter_map(|id| index.get(*id).map(|entity| (*id, entity)))
        .collect();
    let targets: Vec<Target> = entities
        .iter()
        .filter_map(|&(id, entity)| {
            let (transform, parent) = objects.get(entity).ok()?;
            let mut ancestor = parent.map(ChildOf::parent);
            while let Some(current) = ancestor {
                if entities.iter().any(|&(_, other)| other == current) {
                    return None;
                }
                ancestor = objects
                    .get(current)
                    .ok()
                    .and_then(|(_, parent)| parent.map(ChildOf::parent));
            }
            let global = globals.get(entity).ok()?;
            let (_, start_world_rotation, start_world) = global.to_scale_rotation_translation();
            let parent = parent
                .and_then(|parent| globals.get(parent.parent()).ok())
                .map_or(Affine3A::IDENTITY, GlobalTransform::affine);
            Some(Target {
                id,
                entity,
                start: *transform,
                start_world,
                start_world_rotation,
                parent,
            })
        })
        .collect();
    (!targets.is_empty()).then_some(Drag {
        tool: tools.tool,
        axis_index,
        axis,
        pivot: frame.pivot,
        size: frame.size,
        start_param,
        start_vector,
        targets,
    })
}

/// Moves the entities to where the drag currently puts them.
fn preview(
    drag: &Drag,
    snap: bool,
    ray: Ray3d,
    objects: &mut Query<(&mut Transform, Option<&ChildOf>), Without<OrbitCamera>>,
) {
    match drag.tool {
        Tool::Move => {
            let Some(param) = closest_on_axis(ray.origin, *ray.direction, drag.pivot, drag.axis)
            else {
                return;
            };
            let mut distance = param - drag.start_param;
            if snap && let Some(first) = drag.targets.first() {
                distance = snap_move(first.start_world, drag.axis, distance);
            }
            let delta = drag.axis * distance;
            for target in &drag.targets {
                let local = target
                    .parent
                    .inverse()
                    .transform_point3(target.start_world + delta);
                if let Ok((mut transform, _)) = objects.get_mut(target.entity)
                    && local.is_finite()
                {
                    transform.translation = local;
                }
            }
        }
        Tool::Rotate => {
            let Some(hit) = ray_plane(ray.origin, *ray.direction, drag.pivot, drag.axis) else {
                return;
            };
            let now = (hit - drag.pivot).normalize_or_zero();
            if now == Vec3::ZERO || drag.start_vector == Vec3::ZERO {
                return;
            }
            let mut angle = signed_angle(drag.start_vector, now, drag.axis);
            if snap {
                angle = snap_angle(angle);
            }
            let turn = Quat::from_axis_angle(drag.axis, angle);
            for target in &drag.targets {
                let (_, parent_rotation, _) = target.parent.to_scale_rotation_translation();
                let local = parent_rotation.inverse() * (turn * target.start_world_rotation);
                if let Ok((mut transform, _)) = objects.get_mut(target.entity)
                    && local.is_finite()
                {
                    transform.rotation = local.normalize();
                }
            }
        }
        Tool::Scale => {
            let Some(param) = closest_on_axis(ray.origin, *ray.direction, drag.pivot, drag.axis)
            else {
                return;
            };
            let factor = 1.0 + (param - drag.start_param) / drag.size;
            for target in &drag.targets {
                if let Ok((mut transform, _)) = objects.get_mut(target.entity) {
                    let start = target.start.scale[drag.axis_index];
                    let mut scaled = start * factor;
                    if snap {
                        scaled = snap_scale(scaled);
                    }
                    // Never through zero: the object would turn inside out.
                    transform.scale[drag.axis_index] = if start < 0.0 {
                        scaled.min(-MIN_SCALE)
                    } else {
                        scaled.max(MIN_SCALE)
                    };
                }
            }
        }
        Tool::Select | Tool::Wall => {}
    }
}

const AXIS_COLORS: [Color; 3] = [
    Color::srgb(0.92, 0.26, 0.24),
    Color::srgb(0.36, 0.78, 0.26),
    Color::srgb(0.25, 0.48, 0.96),
];
const ACTIVE_COLOR: Color = Color::srgb(1.0, 0.86, 0.2);
/// macOS's default accent, #007AFF: the selection color until the host
/// sends the accent the user chose.
const DEFAULT_ACCENT: Color = Color::srgb(0.0, 0.478, 1.0);
const GRID_COLOR: Color = Color::srgba(0.5, 0.5, 0.5, 0.35);

/// Where the ground grid is drawn: one-meter cells around the point the
/// camera looks at, on the ground (Y = 0), lined up with the meters of the
/// world. It reaches farther when the camera is farther away.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GridLayout {
    /// Center, in whole meters, on X and Z.
    pub center: IVec2,
    /// Cells from the center to each edge.
    pub half_extent: i32,
}

impl GridLayout {
    const MIN_HALF_EXTENT: i32 = 20;
    const MAX_HALF_EXTENT: i32 = 120;

    pub(crate) fn around(pivot: Vec3, distance: f32) -> Self {
        let half_extent = (distance * 1.5).ceil() as i32;
        Self {
            center: IVec2::new(pivot.x.round() as i32, pivot.z.round() as i32),
            half_extent: half_extent.clamp(Self::MIN_HALF_EXTENT, Self::MAX_HALF_EXTENT),
        }
    }

    /// How visible the line `offset` cells from the center is: full in
    /// the middle, nothing at the edge.
    pub(crate) fn fade(&self, offset: i32) -> f32 {
        let t = offset.unsigned_abs() as f32 / self.half_extent as f32;
        (1.0 - t * t).max(0.0)
    }
}

/// The ground grid, fading out toward its edges so that it has no border.
fn draw_grid(grid: &mut Gizmos, layout: GridLayout) {
    let n = layout.half_extent;
    let (cx, cz) = (layout.center.x as f32, layout.center.y as f32);
    let alpha = GRID_COLOR.alpha();
    let clear = GRID_COLOR.with_alpha(0.0);
    for i in -n..=n {
        let color = GRID_COLOR.with_alpha(alpha * layout.fade(i));
        let along = i as f32;
        // A line along X, then one along Z, each from its middle to its ends.
        let middle = Vec3::new(cx, 0.0, cz + along);
        for end in [cx - n as f32, cx + n as f32] {
            grid.line_gradient(middle, Vec3::new(end, 0.0, cz + along), color, clear);
        }
        let middle = Vec3::new(cx + along, 0.0, cz);
        for end in [cz - n as f32, cz + n as f32] {
            grid.line_gradient(middle, Vec3::new(cx + along, 0.0, end), color, clear);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_editor_overlay(
    mut overlay: Gizmos<OverlayGizmos>,
    mut grid: Gizmos,
    tools: Res<EditorTools>,
    index: Res<ObjectIndex>,
    cameras: Query<&GlobalTransform, With<OrbitCamera>>,
    orbits: Query<&OrbitCamera>,
    globals: Query<&GlobalTransform>,
    boxes: Query<(&Aabb, &GlobalTransform)>,
    children: Query<&Children>,
) {
    if tools.show_grid {
        let layout = orbits
            .single()
            .map_or(GridLayout::around(Vec3::ZERO, 0.0), |orbit| {
                GridLayout::around(orbit.pivot, orbit.distance)
            });
        draw_grid(&mut grid, layout);
    }
    let Ok(camera) = cameras.single() else {
        return;
    };
    let accent = tools.accent.unwrap_or(DEFAULT_ACCENT);
    if let Some(transform) = tools.wall_draft().and_then(|draft| draft.transform()) {
        overlay.cube(transform, accent);
    }
    // Where the next wall would start, on the ground.
    if let Some(point) = tools.wall_hover {
        let lifted = point + Vec3::Y * 0.02;
        overlay.circle(
            Isometry3d::new(lifted, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            0.3,
            accent,
        );
        overlay.line(lifted - Vec3::X * 0.5, lifted + Vec3::X * 0.5, accent);
        overlay.line(lifted - Vec3::Z * 0.5, lifted + Vec3::Z * 0.5, accent);
    }

    let selection_color = tools.accent.unwrap_or(DEFAULT_ACCENT);
    for id in &tools.selection {
        let Some(entity) = index.get(*id) else {
            continue;
        };
        let mut outlined = false;
        for member in std::iter::once(entity).chain(children.iter_descendants(entity)) {
            let Ok((aabb, transform)) = boxes.get(member) else {
                continue;
            };
            let c = corners(aabb, transform);
            for (a, b) in [
                (0, 1),
                (2, 3),
                (4, 5),
                (6, 7), // along X
                (0, 2),
                (1, 3),
                (4, 6),
                (5, 7), // along Y
                (0, 4),
                (1, 5),
                (2, 6),
                (3, 7), // along Z
            ] {
                overlay.line(c[a], c[b], selection_color);
            }
            outlined = true;
        }
        // Cameras, lights and empty objects have no shape: mark their place.
        if !outlined && let Ok(transform) = globals.get(entity) {
            let (_, rotation, position) = transform.to_scale_rotation_translation();
            let size = (camera.translation().distance(position) * 0.04).max(0.01);
            for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
                let arm = rotation * axis * size;
                overlay.line(position - arm, position + arm, selection_color);
            }
        }
    }

    let Some(frame) = frame(&tools, &index, &globals, camera) else {
        return;
    };
    for (axis, axis_color) in AXIS_COLORS.into_iter().enumerate() {
        let color = if tools.hover == Some(axis) {
            ACTIVE_COLOR
        } else {
            axis_color
        };
        let points = handle_points(tools.tool, &frame, axis);
        match tools.tool {
            Tool::Move => {
                overlay.arrow(points[0], points[1], color);
            }
            Tool::Scale => {
                overlay.line(points[0], points[1], color);
                let tip = frame.size * 0.06;
                for direction in frame.axes {
                    let arm = direction * tip;
                    overlay.line(points[1] - arm, points[1] + arm, color);
                }
            }
            Tool::Rotate => overlay.linestrip(points, color),
            Tool::Select | Tool::Wall => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drawn_wall_stands_on_its_segment_and_closes_corners() {
        let wall = WallSegment {
            start: Vec3::new(-6.0, 0.0, 0.0),
            end: Vec3::new(6.0, 0.0, 0.0),
        };
        let transform = wall.transform().unwrap();
        assert_eq!(transform.translation, Vec3::new(0.0, 2.0, 0.0));
        assert_eq!(
            transform.scale,
            Vec3::new(12.5, 4.0, 0.5),
            "half a thickness past each end"
        );
        // Along -Z: its X turns to point there.
        let wall = WallSegment {
            start: Vec3::new(2.0, 0.0, 0.0),
            end: Vec3::new(2.0, 0.0, -8.0),
        };
        let transform = wall.transform().unwrap();
        assert!((transform.rotation * Vec3::X - Vec3::NEG_Z).length() < 1e-5);
        assert_eq!(transform.translation, Vec3::new(2.0, 2.0, -4.0));
        assert_eq!(transform.scale.x, 8.5);
        // A click is not a wall.
        let click = WallSegment {
            start: Vec3::ZERO,
            end: Vec3::new(0.1, 0.0, 0.0),
        };
        assert!(click.transform().is_none());
    }

    #[test]
    fn snapped_moves_land_on_quarter_meters() {
        // Along a world axis the object lands on the grid, from anywhere.
        let start = Vec3::new(-3.6, 2.0, 0.1);
        let moved = snap_move(start, Vec3::X, 1.3);
        assert!(
            (start.x + moved - (-2.25)).abs() < 1e-5,
            "{}",
            start.x + moved
        );
        // Along a negative axis too.
        let moved = snap_move(start, Vec3::NEG_Z, 2.0);
        assert!(
            (start.z - moved - (-2.0)).abs() < 1e-5,
            "{}",
            start.z - moved
        );
        // Along a tilted axis: whole steps from where it was.
        let tilted = Vec3::new(1.0, 0.0, 1.0).normalize();
        assert!((snap_move(start, tilted, 0.6) - 0.5).abs() < 1e-5);
    }

    #[test]
    fn snapped_sizes_and_turns_are_round() {
        assert_eq!(snap_scale(4.38), 4.5);
        assert_eq!(snap_scale(0.05), 0.25, "never zero");
        assert_eq!(snap_scale(-1.1), -1.0, "keeps its side");
        assert!((snap_angle(50f32.to_radians()) - 45f32.to_radians()).abs() < 1e-5);
        assert!((snap_angle(-8f32.to_radians()) - (-15f32).to_radians()).abs() < 1e-5);
    }

    #[test]
    fn the_grid_follows_the_camera_on_whole_meters() {
        let near = GridLayout::around(Vec3::new(3.4, 2.0, -40.6), 10.0);
        assert_eq!(
            near.center,
            IVec2::new(3, -41),
            "under the pivot, on the ground"
        );
        assert_eq!(near.half_extent, 20, "never smaller than 20 m");
        let far = GridLayout::around(Vec3::ZERO, 60.0);
        assert_eq!(far.half_extent, 90, "farther camera, larger grid");
        assert_eq!(
            GridLayout::around(Vec3::ZERO, 500.0).half_extent,
            120,
            "bounded"
        );
        // Full in the middle, gone at the edge.
        assert_eq!(near.fade(0), 1.0);
        assert!(near.fade(10) > 0.5 && near.fade(10) < 1.0);
        assert_eq!(near.fade(20), 0.0);
        assert_eq!(near.fade(-20), 0.0);
    }

    #[test]
    fn ray_hits_the_near_face_of_a_box() {
        let hit = ray_aabb(
            Vec3::new(0.0, 0.0, 5.0),
            Vec3::NEG_Z,
            Vec3::ZERO,
            Vec3::splat(0.5),
        );
        assert_eq!(hit, Some(4.5));
        assert_eq!(
            ray_aabb(
                Vec3::new(2.0, 0.0, 5.0),
                Vec3::NEG_Z,
                Vec3::ZERO,
                Vec3::splat(0.5)
            ),
            None
        );
        // Behind the ray.
        assert_eq!(
            ray_aabb(
                Vec3::new(0.0, 0.0, 5.0),
                Vec3::Z,
                Vec3::ZERO,
                Vec3::splat(0.5)
            ),
            None
        );
        // From inside, the distance is zero.
        assert_eq!(
            ray_aabb(Vec3::ZERO, Vec3::X, Vec3::ZERO, Vec3::ONE),
            Some(0.0)
        );
    }

    #[test]
    fn a_flat_plane_can_be_hit() {
        let hit = ray_aabb(
            Vec3::new(0.2, 3.0, 0.1),
            Vec3::NEG_Y,
            Vec3::ZERO,
            Vec3::new(0.5, 0.0, 0.5),
        );
        assert!(hit.is_some_and(|t| (t - 3.0).abs() < 0.01), "{hit:?}");
    }

    #[test]
    fn closest_point_on_an_axis_follows_the_pointer() {
        // Looking down -Z at the X axis: a ray through x = 3 gives t = 3.
        let t = closest_on_axis(Vec3::new(3.0, 1.0, 10.0), Vec3::NEG_Z, Vec3::ZERO, Vec3::X);
        assert!((t.unwrap() - 3.0).abs() < 1e-5);
        // Looking along the axis itself tells nothing.
        assert_eq!(
            closest_on_axis(Vec3::new(0.0, 1.0, 0.0), Vec3::X, Vec3::ZERO, Vec3::X),
            None
        );
    }

    #[test]
    fn plane_hits_and_grazing_rays() {
        let hit = ray_plane(Vec3::new(1.0, 5.0, 2.0), Vec3::NEG_Y, Vec3::ZERO, Vec3::Y).unwrap();
        assert!(hit.distance(Vec3::new(1.0, 0.0, 2.0)) < 1e-5);
        assert_eq!(
            ray_plane(Vec3::new(0.0, 5.0, 0.0), Vec3::X, Vec3::ZERO, Vec3::Y),
            None
        );
        assert_eq!(
            ray_plane(Vec3::new(0.0, 5.0, 0.0), Vec3::Y, Vec3::ZERO, Vec3::Y),
            None
        );
    }

    #[test]
    fn signed_angle_turns_the_right_way() {
        let quarter = std::f32::consts::FRAC_PI_2;
        assert!((signed_angle(Vec3::X, Vec3::NEG_Z, Vec3::Y) - quarter).abs() < 1e-5);
        assert!((signed_angle(Vec3::X, Vec3::Z, Vec3::Y) + quarter).abs() < 1e-5);
    }

    #[test]
    fn distance_to_a_segment_clamps_at_its_ends() {
        let (a, b) = (Vec2::ZERO, Vec2::new(10.0, 0.0));
        assert_eq!(distance_to_segment(Vec2::new(5.0, 3.0), a, b), 3.0);
        assert_eq!(distance_to_segment(Vec2::new(-4.0, 3.0), a, b), 5.0);
        assert_eq!(
            distance_to_segment(Vec2::new(1.0, 1.0), a, a),
            2.0_f32.sqrt()
        );
    }

    #[test]
    fn selection_revision_only_grows_on_change() {
        let mut tools = EditorTools::default();
        let id = Uuid::from_u128(7);
        assert!(tools.select(vec![id]));
        assert!(!tools.select(vec![id]));
        assert!(tools.select(vec![]));
        assert_eq!(tools.selection_revision, 2);
    }
}
