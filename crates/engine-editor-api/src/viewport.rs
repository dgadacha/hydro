//! Native viewport handle and the input the host forwards to it.

use std::ffi::c_void;
use std::ptr::NonNull;

use bevy::prelude::*;
use raw_window_handle::{
    AppKitDisplayHandle, AppKitWindowHandle, DisplayHandle, HandleError, HasDisplayHandle,
    HasWindowHandle, RawDisplayHandle, RawWindowHandle, WindowHandle,
};

/// Size of the drawable in physical pixels plus the backing scale (2.0 on Retina).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportSize {
    pub width_px: u32,
    pub height_px: u32,
    pub scale: f32,
}

impl ViewportSize {
    pub fn validate(self) -> Result<Self, String> {
        if self.width_px == 0 || self.height_px == 0 {
            return Err("viewport size must be at least 1 x 1 pixel".into());
        }
        if !(self.scale.is_finite() && self.scale > 0.0) {
            return Err("viewport scale must be greater than 0".into());
        }
        Ok(self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerButton {
    Primary,
    Secondary,
    Middle,
}

/// Input forwarded by the host, in view points with the origin at the top left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ViewportInput {
    PointerMoved {
        x: f32,
        y: f32,
    },
    PointerButton {
        button: PointerButton,
        pressed: bool,
    },
    /// Scroll or pinch amount; positive `dy` zooms in.
    Scroll {
        dx: f32,
        dy: f32,
    },
}

/// Input received since the last tick, drained by the systems that consume it.
#[derive(Resource, Debug, Default)]
pub struct ViewportInputQueue(pub Vec<ViewportInput>);

/// An `NSView` owned by the host. The host keeps it alive until
/// `detach_viewport` has returned.
pub(crate) struct HostView(NonNull<c_void>);

// SAFETY: the pointer is only dereferenced by wgpu when it creates the Metal
// surface, which Bevy schedules on the main thread on macOS. The session
// itself is main-thread only.
unsafe impl Send for HostView {}
unsafe impl Sync for HostView {}

impl HostView {
    pub(crate) fn new(ns_view: NonNull<c_void>) -> Self {
        Self(ns_view)
    }
}

impl HasWindowHandle for HostView {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let raw = RawWindowHandle::AppKit(AppKitWindowHandle::new(self.0));
        // SAFETY: the host guarantees the view outlives the attachment.
        Ok(unsafe { WindowHandle::borrow_raw(raw) })
    }
}

impl HasDisplayHandle for HostView {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        let raw = RawDisplayHandle::AppKit(AppKitDisplayHandle::new());
        // SAFETY: the AppKit display handle carries no pointer.
        Ok(unsafe { DisplayHandle::borrow_raw(raw) })
    }
}
