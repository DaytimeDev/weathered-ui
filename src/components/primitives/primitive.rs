use crate::renderer::renderer::Renderer;

#[derive(Debug)]
pub enum PrimitiveEvent {
    Clicked,
    Hovered,
    Drag, // TODO
}

pub trait Primitive {
    fn render(&self, renderer: &mut Renderer);
    fn handle_event(&mut self, event: &PrimitiveEvent);
    fn update(&mut self, mouse_pos: [f32; 2], mouse_down: bool, mouse_on_screen: bool);
}
