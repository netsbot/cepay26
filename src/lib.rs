mod boid;
pub mod quadtree;

pub use crate::boid::Boid;
pub use crate::quadtree::Quadtree;

pub struct Model {
    pub entities: Vec<Boid>,
}
