use winit::event::WindowEvent;

use crate::renderer::renderer::Renderer;

pub trait Component {
    fn render(&self, renderer: &mut Renderer);
    fn handle_event(&mut self, event: &WindowEvent);
    fn update(&mut self);
}
