use std::sync::Arc;

use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    platform::windows::IconExtWindows,
    window::{Icon, Window, WindowId},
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
        };
        // TODO: Add app icon using Icon -> Load an image in then set it
        let window = Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title("weathered-ui")
                        .with_content_protected(true),
                )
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
            _ => {}
        }
    }
}

impl App {
    pub fn run(ui_components: Vec<Box<dyn Component>>) {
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
            component.update();
        }
    }
}
