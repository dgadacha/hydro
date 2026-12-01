//! Editor camera: orbit, pan and zoom around a pivot.

use bevy::prelude::*;

use crate::viewport::{PointerButton, ViewportInput};

const ORBIT_RADIANS_PER_POINT: f32 = 0.006;
const ZOOM_PER_SCROLL_POINT: f32 = 0.0025;
const MIN_DISTANCE: f32 = 0.2;
const MAX_DISTANCE: f32 = 500.0;
const MAX_PITCH: f32 = 1.54; // just under 90 degrees, keeps the up vector stable
/// Height of the eye in the top view: above anything a level is made of.
/// The view has no perspective, so the height does not change the picture.
const TOP_VIEW_HEIGHT: f32 = 500.0;

/// State of the editor camera. Primary drag orbits, secondary or middle drag
/// pans, scroll zooms.
///
/// In the top view the camera looks straight down without perspective, like
/// a map: north (-Z) is up on the screen, `distance` is the height of the
/// ground seen, in meters, and every drag pans.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct OrbitCamera {
    pub pivot: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    /// Looking straight down, without perspective.
    pub top: bool,
    last_pointer: Option<Vec2>,
    orbiting: bool,
    panning: bool,
}

impl OrbitCamera {
    pub fn looking_at(pivot: Vec3, eye: Vec3) -> Self {
        let offset = eye - pivot;
        let distance = offset.length().clamp(MIN_DISTANCE, MAX_DISTANCE);
        Self {
            pivot,
            yaw: offset.x.atan2(offset.z),
            pitch: (offset.y / distance).clamp(-1.0, 1.0).asin(),
            distance,
            top: false,
            last_pointer: None,
            orbiting: false,
            panning: false,
        }
    }

    pub fn transform(&self) -> Transform {
        if self.top {
            let down = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
            let eye = Vec3::new(self.pivot.x, self.pivot.y + TOP_VIEW_HEIGHT, self.pivot.z);
            return Transform::from_translation(eye).with_rotation(down);
        }
        let rotation = Quat::from_euler(EulerRot::YXZ, self.yaw, -self.pitch, 0.0);
        let eye = self.pivot + rotation * Vec3::new(0.0, 0.0, self.distance);
        Transform::from_translation(eye).with_rotation(rotation)
    }

    /// True while a button holds the camera in an orbit or a pan.
    pub fn is_busy(&self) -> bool {
        self.orbiting || self.panning
    }

    /// Records the pointer position without moving the camera, so that the
    /// next orbit does not jump after a tool used the pointer.
    pub fn track_pointer(&mut self, position: Vec2) {
        self.last_pointer = Some(position);
    }

    /// Turns the camera to look at a point from a given distance.
    pub fn focus(&mut self, pivot: Vec3, distance: f32) {
        self.pivot = pivot;
        self.distance = distance.clamp(MIN_DISTANCE, MAX_DISTANCE);
    }

    /// The projection the camera draws with: a perspective, or in the top
    /// view an orthographic projection showing `distance` meters from the
    /// top of the viewport to the bottom.
    pub fn projection(&self) -> Projection {
        if self.top {
            Projection::Orthographic(OrthographicProjection {
                scaling_mode: bevy::camera::ScalingMode::FixedVertical {
                    viewport_height: self.distance,
                },
                near: 0.0,
                far: TOP_VIEW_HEIGHT * 2.0,
                ..OrthographicProjection::default_3d()
            })
        } else {
            Projection::Perspective(PerspectiveProjection::default())
        }
    }

    /// Applies one input event. Returns true when the camera moved.
    pub fn apply(&mut self, input: ViewportInput) -> bool {
        match input {
            ViewportInput::PointerButton { button, pressed } => {
                match button {
                    // A map does not turn: in the top view every drag pans.
                    PointerButton::Primary if self.top => self.panning = pressed,
                    PointerButton::Primary => self.orbiting = pressed,
                    PointerButton::Secondary | PointerButton::Middle => self.panning = pressed,
                }
                false
            }
            ViewportInput::PointerMoved { x, y } => {
                let now = Vec2::new(x, y);
                let delta = self.last_pointer.map_or(Vec2::ZERO, |last| now - last);
                self.last_pointer = Some(now);
                if delta == Vec2::ZERO {
                    return false;
                }
                if self.orbiting {
                    self.yaw -= delta.x * ORBIT_RADIANS_PER_POINT;
                    self.pitch = (self.pitch + delta.y * ORBIT_RADIANS_PER_POINT)
                        .clamp(-MAX_PITCH, MAX_PITCH);
                    true
                } else if self.panning {
                    // Keep the point under the cursor roughly under the cursor.
                    let rotation = self.transform().rotation;
                    let points_to_meters = self.distance * 0.0015;
                    if self.top {
                        // Pan on the ground only: the eye keeps its height.
                        let offset = rotation * Vec3::new(-delta.x, delta.y, 0.0);
                        self.pivot += Vec3::new(offset.x, 0.0, offset.z) * points_to_meters;
                        return true;
                    }
                    self.pivot += rotation * Vec3::new(-delta.x, delta.y, 0.0) * points_to_meters;
                    true
                } else {
                    false
                }
            }
            ViewportInput::Scroll { dy, .. } => {
                if dy == 0.0 || !dy.is_finite() {
                    return false;
                }
                self.distance = (self.distance * (-dy * ZOOM_PER_SCROLL_POINT).exp())
                    .clamp(MIN_DISTANCE, MAX_DISTANCE);
                true
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera() -> OrbitCamera {
        OrbitCamera::looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 1.0, 10.0))
    }

    #[test]
    fn starts_where_asked_and_looks_at_the_pivot() {
        let camera = OrbitCamera::looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::new(4.0, 4.0, 7.0));
        let transform = camera.transform();
        assert!(transform.translation.distance(Vec3::new(4.0, 4.0, 7.0)) < 1e-4);
        let to_pivot = (camera.pivot - transform.translation).normalize();
        assert!(transform.forward().dot(to_pivot) > 0.9999);
    }

    #[test]
    fn moving_without_a_button_does_nothing() {
        let mut camera = camera();
        let before = camera.transform();
        assert!(!camera.apply(ViewportInput::PointerMoved { x: 10.0, y: 10.0 }));
        assert!(!camera.apply(ViewportInput::PointerMoved { x: 90.0, y: 40.0 }));
        assert_eq!(camera.transform(), before);
    }

    #[test]
    fn primary_drag_orbits_at_constant_distance() {
        let mut camera = camera();
        camera.apply(ViewportInput::PointerMoved { x: 100.0, y: 100.0 });
        camera.apply(ViewportInput::PointerButton {
            button: PointerButton::Primary,
            pressed: true,
        });
        assert!(camera.apply(ViewportInput::PointerMoved { x: 200.0, y: 60.0 }));
        let transform = camera.transform();
        assert!((transform.translation.distance(camera.pivot) - 10.0).abs() < 1e-4);
        assert!(
            transform.translation.x < 0.0,
            "dragging right moves the eye left"
        );
        camera.apply(ViewportInput::PointerButton {
            button: PointerButton::Primary,
            pressed: false,
        });
        assert!(!camera.apply(ViewportInput::PointerMoved { x: 300.0, y: 60.0 }));
    }

    #[test]
    fn pitch_and_zoom_stay_in_range() {
        let mut camera = camera();
        camera.apply(ViewportInput::PointerMoved { x: 0.0, y: 0.0 });
        camera.apply(ViewportInput::PointerButton {
            button: PointerButton::Primary,
            pressed: true,
        });
        camera.apply(ViewportInput::PointerMoved {
            x: 0.0,
            y: 100_000.0,
        });
        assert!(camera.pitch <= MAX_PITCH);
        assert!(camera.transform().is_finite());

        for _ in 0..200 {
            camera.apply(ViewportInput::Scroll { dx: 0.0, dy: 500.0 });
        }
        assert_eq!(camera.distance, MIN_DISTANCE);
        for _ in 0..200 {
            camera.apply(ViewportInput::Scroll {
                dx: 0.0,
                dy: -500.0,
            });
        }
        assert_eq!(camera.distance, MAX_DISTANCE);
        assert!(!camera.apply(ViewportInput::Scroll {
            dx: 0.0,
            dy: f32::NAN
        }));
    }

    #[test]
    fn secondary_drag_pans_the_pivot() {
        let mut camera = camera();
        camera.apply(ViewportInput::PointerMoved { x: 0.0, y: 0.0 });
        camera.apply(ViewportInput::PointerButton {
            button: PointerButton::Secondary,
            pressed: true,
        });
        assert!(camera.apply(ViewportInput::PointerMoved { x: 50.0, y: 0.0 }));
        assert!(camera.pivot.x < 0.0, "dragging right moves the scene right");
        assert_eq!(camera.distance, 10.0);
    }

    #[test]
    fn the_top_view_looks_straight_down_and_every_drag_pans() {
        let mut camera = camera();
        camera.top = true;
        let transform = camera.transform();
        assert!(
            transform.forward().dot(Vec3::NEG_Y) > 0.999,
            "straight down"
        );
        assert!(
            transform.up().dot(Vec3::NEG_Z) > 0.999,
            "north is up on the screen"
        );
        assert!(matches!(camera.projection(), Projection::Orthographic(_)));
        let (pivot, yaw, pitch) = (camera.pivot, camera.yaw, camera.pitch);
        camera.apply(ViewportInput::PointerMoved { x: 100.0, y: 100.0 });
        camera.apply(ViewportInput::PointerButton {
            button: PointerButton::Primary,
            pressed: true,
        });
        assert!(camera.apply(ViewportInput::PointerMoved { x: 200.0, y: 100.0 }));
        assert_eq!(camera.pivot.y, pivot.y, "stays on the ground plane");
        assert!(
            camera.pivot.x < pivot.x,
            "the map follows the pointer to the right"
        );
        assert_eq!(
            (camera.yaw, camera.pitch),
            (yaw, pitch),
            "a map does not turn"
        );
        camera.top = false;
        assert!(matches!(camera.projection(), Projection::Perspective(_)));
    }
}
