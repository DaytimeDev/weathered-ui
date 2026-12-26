use crate::components::{primitives::primitive::Primitive, properties::property::Property};

pub struct Interface {
    components: Vec<Box<dyn Primitive>>,
    properties: Vec<Property<f32>>, // owned data, not references
}

impl Interface {
    pub fn new() -> Self {
        Self {
            components: Vec::new(),
            properties: Vec::new(),
        }
    }

    pub fn add(&mut self, component: Box<dyn Primitive>) {
        self.components.push(component);
    }
}
