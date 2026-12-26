use std::ops::{Mul, Sub};

pub struct Property<T> {
    value: T,
    animated_target: T,
    animated_velocity: f32,
}

impl<T: Copy> Property<T> {
    pub fn new(start_value: T) -> Self {
        Self {
            value: start_value,
            animated_target: start_value,
            animated_velocity: 0.0,
        }
    }
    pub fn get_value(&self) -> &T {
        return &self.value;
    }
}

// Update only available for f32 properties
impl Property<f32> {
    /// Returns true while still moving, so the caller knows to keep redrawing.
    pub fn update(&mut self, dt: f32) -> bool {
        // Close enough: snap to the target so it genuinely settles.
        if (self.animated_target - self.value).abs() < 0.001 {
            self.value = self.animated_target;
            return false;
        }

        // 15.0 = speed (higher = faster transition).
        // `1.0 - (-speed * dt).exp()` keeps the speed identical at any FPS.
        self.value += (self.animated_target - self.value) * (1.0 - (-15.0 * dt).exp());
        true
    }
}

impl<T: Copy + PartialEq> From<T> for Property<T> {
    fn from(v: T) -> Self {
        Property::new(v)
    }
}
