use nannou::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    pub fn next(&self) -> Self {
        match self {
            Season::Spring => Season::Summer,
            Season::Summer => Season::Autumn,
            Season::Autumn => Season::Winter,
            Season::Winter => Season::Spring,
        }
    }

    pub fn food_growth_rate(&self) -> f32 {
        match self {
            Season::Spring => 2.0,
            Season::Summer => 1.5,
            Season::Autumn => 0.5,
            Season::Winter => 0.0,
        }
    }

    pub fn metabolic_multiplier(&self) -> f32 {
        match self {
            Season::Winter => 1.2, // 20% increased drain
            _ => 1.0,
        }
    }

    pub fn background_color(&self) -> Rgb8 {
        match self {
            Season::Spring => rgb8(220, 255, 220),
            Season::Summer => rgb8(255, 255, 200),
            Season::Autumn => rgb8(255, 220, 180),
            Season::Winter => rgb8(220, 230, 255),
        }
    }
}
