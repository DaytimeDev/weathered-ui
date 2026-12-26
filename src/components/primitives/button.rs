use crate::{
    components::{
        primitives::{
            color::Color,
            primitive::{Primitive, PrimitiveEvent},
        },
        properties::property::Property,
    },
    sdf,
};

pub struct Button {
    label: String,
    position: [Property<f32>; 3],
    size: [Property<f32>; 2],
    color: Property<Color>, // To be abstracted into Property<Color>
    event_callback: Option<Box<dyn FnMut(&PrimitiveEvent)>>,
}

impl Button {
    pub fn new() -> Self {
        Button {
            label: "".into(),
            position: [0.0.into(), 0.0.into(), 0.0.into()],
            size: [0.25.into(), 0.25.into()],
            color: Color::rgb(0.5, 0.5, 0.5).into(),
            event_callback: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn position(
        mut self,
        x: impl Into<Property<f32>>,
        y: impl Into<Property<f32>>,
        z: impl Into<Property<f32>>,
    ) -> Self {
        self.position = [x.into(), y.into(), z.into()];
        self
    }

    pub fn size(mut self, w: impl Into<Property<f32>>, h: impl Into<Property<f32>>) -> Self {
        self.size = [w.into(), h.into()];
        self
    }

    pub fn color(mut self, color: impl Into<Property<Color>>) -> Self {
        self.color = color.into();
        self
    }

    pub fn on_event(mut self, f: impl FnMut(&PrimitiveEvent) + 'static) -> Self {
        self.event_callback = Some(Box::new(f));
        self
    }
}

impl Primitive for Button {
    fn render(&self, renderer: &mut crate::renderer::renderer::Renderer) {
        renderer.draw_rect(
            *self.position[0].get_value(),
            *self.position[1].get_value(),
            *self.size[0].get_value(),
            *self.size[1].get_value(),
            *self.color.get_value(),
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
            mouse_pos[0] - self.position[0].get_value(),
            mouse_pos[1] - self.position[0].get_value(),
        ];
        // Use half-size for SDF
        let half_size = [
            self.size[0].get_value() / 2.0,
            self.size[1].get_value() / 2.0,
        ];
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
