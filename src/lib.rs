pub mod traits;
pub mod dna;
pub mod quadtree;
pub mod grid;
pub mod herbivore;
pub mod predator;
pub mod food;
pub mod environment;

use nannou::prelude::*;
use crate::traits::Positioned;
use crate::herbivore::Herbivore;
use crate::predator::Predator;
use crate::food::Food;
use crate::environment::Season;

#[derive(Clone)]
pub enum Entity {
    Herbivore(Herbivore),
    Predator(Predator),
    Food(Food),
}

impl Positioned for Entity {
    fn pos(&self) -> Point2 {
        match self {
            Entity::Herbivore(h) => h.pos,
            Entity::Predator(p) => p.pos,
            Entity::Food(f) => f.pos,
        }
    }
}

pub struct Model {
    pub entities: Vec<Entity>,
    pub season: Season,
    pub is_optimized: bool,
    pub show_vis: bool,
    pub prev_keys: std::collections::HashSet<Key>,
}
