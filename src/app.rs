use std::sync::Arc;

use winit::{
    application::ApplicationHandler,
    event::{ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

use crate::{components::primitives::primitive::Primitive, renderer::renderer::Renderer};

#[derive(Default)]
pub struct App {
    renderer: Option<Renderer>,
    ui_components: Vec<Box<dyn Primitive>>,

    // UI Uses
    mouse_position: [f32; 2],
    mouse_down: bool,
    mouse_on_screen: bool,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.renderer.is_some() {
            return;
        };
        // TODO: Add app icon using Icon -> Load an image in then set it
        let window = Arc::new(
            event_loop
                .create_window(Window::default_attributes().with_title("weathered-ui"))
                .expect("failed to create window"),
        );

        let state = Renderer::new(window);
        state.window.request_redraw();
        self.renderer = Some(state);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(app_state) = self.renderer.as_mut() else {
            return;
        };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                self.update();
                self.render();
            }
            WindowEvent::Resized(new_size) => {
                let (width, height) = (new_size.width, new_size.height);
                app_state.resize(width, height);
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(renderer) = &self.renderer {
                    let (width, height) = {
                        let size = renderer.window.inner_size();
                        (size.width as f64, size.height as f64)
                    };
                    // Map to NDC: [-1, 1] range
                    let x = 2.0 * (position.x / width) - 1.0;
                    let y = 1.0 - 2.0 * (position.y / height); // Flip Y for NDC
                    self.mouse_position = [x as f32, y as f32];
                }
            }
            WindowEvent::MouseInput {
                device_id: _,
                state,
                button,
            } => {
                if button == MouseButton::Left {
                    self.mouse_down = match state {
                        ElementState::Pressed => true,
                        _ => false,
                    };
                }
            }
            WindowEvent::CursorEntered { device_id: _ } => self.mouse_on_screen = true,
            WindowEvent::CursorLeft { device_id: _ } => self.mouse_on_screen = false,
            _ => {}
        }
    }
}

impl App {
    pub fn run(ui_components: Vec<Box<dyn Primitive>>) {
        let event_loop = EventLoop::new().unwrap();
        event_loop.set_control_flow(ControlFlow::Poll);
        let mut my_app = App::default();

        my_app.ui_components = ui_components;

        event_loop.run_app(&mut my_app).unwrap();
    }

    pub fn render(&mut self) {
        if let Some(renderer) = &mut self.renderer {
            for comp in &self.ui_components {
                comp.render(renderer);
            }
            renderer.render();
        }
    }

    pub fn update(&mut self) {
        for component in &mut self.ui_components {
            component.update(self.mouse_position, self.mouse_down, self.mouse_on_screen);
        }
    }
}
