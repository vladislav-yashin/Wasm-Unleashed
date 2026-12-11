//! Browser canvas backed by winit. The shell controls fullscreen and display scaling.

use crate::Error;
use winit::platform::web::{WindowAttributesExtWebSys, WindowExtWebSys};

pub use winit::window::{Icon, WindowAttributes, WindowId};

#[derive(Debug)]
pub struct Window(winit::window::Window);

impl Window {
    pub fn default_attributes() -> WindowAttributes {
        winit::window::Window::default_attributes().with_append(true)
    }

    pub fn create(
        el: &winit::event_loop::ActiveEventLoop,
        attrs: WindowAttributes,
    ) -> Result<Self, Error> {
        el.create_window(attrs)
            .map(Self)
            .map_err(|error| Error(error.to_string()))
    }

    pub fn canvas(&self) -> Option<web_sys::HtmlCanvasElement> {
        self.0.canvas()
    }

    pub fn pixel_density(&self) -> f64 {
        self.0.scale_factor()
    }

    pub fn is_fullscreen(&self) -> bool {
        self.0.fullscreen().is_some()
    }

    pub fn fullscreen_state(&self) -> String {
        if self.is_fullscreen() {
            "fullscreen"
        } else {
            "windowed"
        }
        .into()
    }

    pub fn set_fullscreen(&self, on: bool) -> bool {
        self.0
            .set_fullscreen(on.then(|| winit::window::Fullscreen::Borderless(None)));
        true
    }
}

impl std::ops::Deref for Window {
    type Target = winit::window::Window;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
