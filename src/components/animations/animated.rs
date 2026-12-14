pub struct Animated<T> {
    value: T,
    target: T,
    velocity: f32,
}

impl<T: Copy> Animated<T> {
    pub fn new(start_value: T) -> Self {
        Self {
            value: start_value,
            target: start_value,
            velocity: 0.0,
        }
    }
    pub fn get_value(&self) -> &T {
        return &self.value;
    }
}
