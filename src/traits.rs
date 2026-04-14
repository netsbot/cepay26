use nannou::prelude::*;

pub trait Positioned {
    fn pos(&self) -> Point2;
}

pub trait Steerable: Positioned {
    fn vel(&self) -> Vec2;
    fn accel(&self) -> Vec2;
    fn max_speed(&self) -> f32;
    fn max_force(&self) -> f32;
    fn apply_force(&mut self, force: Vec2);
}

pub trait Living {
    fn energy(&self) -> f32;
    fn set_energy(&mut self, energy: f32);
    fn metabolize(&mut self, season_multiplier: f32);
    fn is_dead(&self) -> bool {
        self.energy() <= 0.0
    }
}

pub trait SpatialPartition<T: Positioned + Clone> {
    fn insert(&mut self, entity: T) -> bool;
    fn query(&self, range: Rect, found: &mut Vec<T>);
    fn clear(&mut self);
}
