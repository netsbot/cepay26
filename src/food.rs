use nannou::prelude::*;
use crate::traits::Positioned;

#[derive(Clone, Copy)]
pub struct Food {
    pub pos: Point2,
    pub energy: f32,
}

impl Positioned for Food {
    fn pos(&self) -> Point2 {
        self.pos
    }
}

impl Food {
    pub fn new(pos: Point2) -> Self {
        Self {
            pos,
            energy: 25.0,
        }
    }

    pub fn display(&self, draw: &Draw) {
        draw.ellipse()
            .xy(self.pos)
            .radius(3.0)
            .color(GREEN);
    }
}
