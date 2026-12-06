use winit::dpi::Position;

use crate::components::component::Component;

pub struct Button {
    pub label: String,
    pub position: [f32; 3],
    pub size: [f32; 2],
    pub color: [f32; 3],
}

impl Component for Button {
    fn render(&self, renderer: &mut crate::renderer::renderer::Renderer) {
        renderer.draw_rect(
            self.position[0],
            self.position[1],
            self.size[0],
            self.size[1],
            self.color,
        );
    }
    fn handle_event(&mut self, event: &winit::event::WindowEvent) {
        println!("EVENT CALLED FOR BUTTON")
    }
}
