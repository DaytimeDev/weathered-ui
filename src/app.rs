use std::sync::Arc;

use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

use crate::{
    components::{self, button::Button, component::Component},
    renderer::{renderer::Renderer, vertex::Vertex},
};

#[derive(Default)]
pub struct App {
    _window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    ui_components: Vec<Box<dyn Component>>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.renderer.is_some() {
            return;
        }
        let window = Arc::new(
            event_loop
                .create_window(Window::default_attributes().with_title("wgpu 2D"))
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
                self.render();
            }
            WindowEvent::Resized(new_size) => {
                let (width, height) = (new_size.width, new_size.height);
                app_state.resize(width, height);
            }
            _ => {}
        }
    }
}

impl App {
    pub fn run() {
        let event_loop = EventLoop::new().unwrap();
        event_loop.set_control_flow(ControlFlow::Poll);
        let mut my_app = App::default();

        let my_button = Box::new(Button {
            position: [0.0, 0.0, 0.0],
            color: [0.5, 1.0, 0.5],
            label: "None".into(),
            size: [0.25, 0.25],
        });

        my_app.ui_components.push(my_button);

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
}
