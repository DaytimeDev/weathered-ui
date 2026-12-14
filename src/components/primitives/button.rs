use crate::{
    components::primitives::primitive::{Primitive, PrimitiveEvent},
    sdf,
};

pub struct Button {
    pub label: String,
    pub position: [f32; 3],
    pub size: [f32; 2],
    pub color: [f32; 3],
    pub event_callback: Option<Box<dyn FnMut(&PrimitiveEvent)>>,
}

impl Primitive for Button {
    fn render(&self, renderer: &mut crate::renderer::renderer::Renderer) {
        renderer.draw_rect(
            self.position[0],
            self.position[1],
            self.size[0],
            self.size[1],
            self.color,
        );
    }
    fn handle_event(&mut self, event: &PrimitiveEvent) {
        // Call the callback
        if let Some(callback) = self.event_callback.as_mut() {
            callback(event)
        }
    }

    fn update(&mut self, mouse_pos: [f32; 2], mouse_down: bool, mouse_on_screen: bool) {
        // Compute offset from button center
        let offset = [
            mouse_pos[0] - self.position[0],
            mouse_pos[1] - self.position[1],
        ];
        // Use half-size for SDF
        let half_size = [self.size[0] / 2.0, self.size[1] / 2.0];
        let dist = sdf::rectangle_sdf(offset, half_size);

        let hovered = dist <= 0.0;
        // Check if mouse is on screen, if not the position is 0, 0 which is the centre -> anything in centre would be hovered
        if hovered && mouse_on_screen {
            if mouse_down {
                self.handle_event(&PrimitiveEvent::Clicked);
                // Trigger your button action here
            } else {
                self.handle_event(&PrimitiveEvent::Hovered);
            }
        }
    }
}
