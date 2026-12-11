//! Drive the shared application event handlers from the browser's winit event loop.

use crate::Error;
use crate::event::{
    DeviceEvent, DeviceId, ElementState, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent,
};
use crate::keyboard::{Key, Modifiers, PhysicalKey};
use crate::window::WindowId;
use winit::event as web;
use winit::platform::web::EventLoopExtWebSys;

pub trait ApplicationHandler {
    fn resumed(&mut self, el: &ActiveEventLoop);
    fn new_events(&mut self, _el: &ActiveEventLoop) {}
    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, event: WindowEvent);
    fn device_event(&mut self, _el: &ActiveEventLoop, _id: DeviceId, _event: DeviceEvent) {}
    fn exiting(&mut self, _el: &ActiveEventLoop) {}
}

#[derive(Debug, Clone, Copy, Default)]
pub struct EventLoopOptions {
    pub background: bool,
}

pub struct EventLoop(winit::event_loop::EventLoop<()>);

pub use winit::event_loop::ActiveEventLoop;

impl EventLoop {
    pub fn new(_opts: EventLoopOptions) -> Result<Self, Error> {
        let el = winit::event_loop::EventLoop::new().map_err(|error| Error(error.to_string()))?;
        el.set_control_flow(winit::event_loop::ControlFlow::Wait);
        Ok(Self(el))
    }

    pub fn spawn_app(self, app: impl ApplicationHandler + 'static) {
        self.0.spawn_app(Handler {
            app,
            modifiers: Modifiers::default(),
        });
    }
}

struct Handler<A> {
    app: A,
    modifiers: Modifiers,
}

impl<A: ApplicationHandler> winit::application::ApplicationHandler for Handler<A> {
    fn new_events(&mut self, el: &winit::event_loop::ActiveEventLoop, _: web::StartCause) {
        self.app.new_events(el);
    }

    fn resumed(&mut self, el: &winit::event_loop::ActiveEventLoop) {
        self.app.resumed(el);
    }

    fn exiting(&mut self, el: &winit::event_loop::ActiveEventLoop) {
        self.app.exiting(el);
    }

    fn device_event(
        &mut self,
        el: &winit::event_loop::ActiveEventLoop,
        _: web::DeviceId,
        event: web::DeviceEvent,
    ) {
        if let web::DeviceEvent::MouseMotion { delta } = event {
            self.app
                .device_event(el, DeviceId(0), DeviceEvent::MouseMotion { delta });
        }
    }

    fn window_event(
        &mut self,
        el: &winit::event_loop::ActiveEventLoop,
        id: WindowId,
        event: web::WindowEvent,
    ) {
        let event = match event {
            web::WindowEvent::CloseRequested => WindowEvent::CloseRequested,
            web::WindowEvent::Resized(size) => WindowEvent::Resized(size),
            web::WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                WindowEvent::ScaleFactorChanged { scale_factor }
            }
            web::WindowEvent::Focused(focused) => {
                if !focused {
                    self.modifiers = Modifiers::default();
                }
                WindowEvent::Focused(focused)
            }
            web::WindowEvent::Occluded(hidden) => WindowEvent::Occluded(hidden),
            web::WindowEvent::ModifiersChanged(modifiers) => {
                let state = modifiers.state();
                self.modifiers = Modifiers {
                    shift: state.shift_key(),
                    ctrl: state.control_key(),
                    alt: state.alt_key(),
                    gui: state.super_key(),
                };
                return;
            }
            web::WindowEvent::KeyboardInput { event, .. } => WindowEvent::KeyboardInput {
                event: KeyEvent {
                    physical_key: match event.physical_key {
                        winit::keyboard::PhysicalKey::Code(code) => PhysicalKey::Code(code),
                        _ => PhysicalKey::Unidentified,
                    },
                    logical_key: match event.logical_key {
                        winit::keyboard::Key::Named(key) => Key::Named(key),
                        winit::keyboard::Key::Character(text) => Key::Character(text.to_string()),
                        _ => Key::Unidentified,
                    },
                    text: event.text.map(|text| text.to_string()),
                    state: element_state(event.state),
                    repeat: event.repeat,
                    modifiers: self.modifiers,
                },
            },
            web::WindowEvent::MouseInput { state, button, .. } => WindowEvent::MouseInput {
                state: element_state(state),
                button: match button {
                    web::MouseButton::Left => MouseButton::Left,
                    web::MouseButton::Right => MouseButton::Right,
                    web::MouseButton::Middle => MouseButton::Middle,
                    web::MouseButton::Back => MouseButton::Back,
                    web::MouseButton::Forward => MouseButton::Forward,
                    web::MouseButton::Other(button) => MouseButton::Other(button),
                },
            },
            web::WindowEvent::MouseWheel { delta, .. } => WindowEvent::MouseWheel {
                delta: match delta {
                    web::MouseScrollDelta::LineDelta(x, y) => MouseScrollDelta::LineDelta(x, y),
                    web::MouseScrollDelta::PixelDelta(position) => {
                        MouseScrollDelta::PixelDelta(position)
                    }
                },
            },
            web::WindowEvent::CursorMoved { position, .. } => WindowEvent::CursorMoved { position },
            web::WindowEvent::CursorEntered { .. } => WindowEvent::CursorEntered {},
            web::WindowEvent::CursorLeft { .. } => WindowEvent::CursorLeft {},
            web::WindowEvent::Touch(touch) => WindowEvent::Touch(touch),
            web::WindowEvent::RedrawRequested => WindowEvent::RedrawRequested,
            _ => return,
        };
        self.app.window_event(el, id, event);
    }
}

fn element_state(state: web::ElementState) -> ElementState {
    match state {
        web::ElementState::Pressed => ElementState::Pressed,
        web::ElementState::Released => ElementState::Released,
    }
}
