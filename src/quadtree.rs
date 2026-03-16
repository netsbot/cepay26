use nannou::prelude::*;

use crate::Boid;

#[derive(Clone)]
pub struct Quadtree {
    boundary: Rect,
    capacity: usize,
    entities: Vec<Boid>,
    divided: bool,
    northwest: Option<Box<Quadtree>>,
    northeast: Option<Box<Quadtree>>,
    southwest: Option<Box<Quadtree>>,
    southeast: Option<Box<Quadtree>>,
}

impl Quadtree {
    pub fn new(boundary: Rect, capacity: usize) -> Self {
        Self {
            boundary,
            capacity,
            entities: Vec::with_capacity(capacity),
            divided: false,
            northwest: None,
            northeast: None,
            southwest: None,
            southeast: None,
        }
    }

    pub fn insert(&mut self, entity: Boid) -> bool {
        if !self.boundary.contains(entity.pos) {
            return false;
        }

        if self.entities.len() < self.capacity && !self.divided {
            self.entities.push(entity);
            return true;
        }

        if !self.divided {
            self.subdivide();
        }

        self.northwest.as_mut().unwrap().insert(entity)
            || self.northeast.as_mut().unwrap().insert(entity)
            || self.southwest.as_mut().unwrap().insert(entity)
            || self.southeast.as_mut().unwrap().insert(entity)
    }

    fn subdivide(&mut self) {
        let x = self.boundary.x();
        let y = self.boundary.y();
        let w = self.boundary.w() / 2.0;
        let h = self.boundary.h() / 2.0;

        self.northwest = Some(Box::new(Quadtree::new(
            Rect::from_x_y_w_h(x - w / 2.0, y + h / 2.0, w, h),
            self.capacity,
        )));
        self.northeast = Some(Box::new(Quadtree::new(
            Rect::from_x_y_w_h(x + w / 2.0, y + h / 2.0, w, h),
            self.capacity,
        )));
        self.southwest = Some(Box::new(Quadtree::new(
            Rect::from_x_y_w_h(x - w / 2.0, y - h / 2.0, w, h),
            self.capacity,
        )));
        self.southeast = Some(Box::new(Quadtree::new(
            Rect::from_x_y_w_h(x + w / 2.0, y - h / 2.0, w, h),
            self.capacity,
        )));

        self.divided = true;

        // Move existing entities to children
        for e in self.entities.drain(..) {
            let _ = self.northwest.as_mut().unwrap().insert(e)
                || self.northeast.as_mut().unwrap().insert(e)
                || self.southwest.as_mut().unwrap().insert(e)
                || self.southeast.as_mut().unwrap().insert(e);
        }
    }

    pub fn query(&self, range: Rect, found: &mut Vec<Boid>) {
        if !self.boundary.overlap(range).is_some() {
            return;
        }

        for entity in &self.entities {
            if range.contains(entity.pos) {
                found.push(*entity);
            }
        }

        if self.divided {
            self.northwest.as_ref().unwrap().query(range, found);
            self.northeast.as_ref().unwrap().query(range, found);
            self.southwest.as_ref().unwrap().query(range, found);
            self.southeast.as_ref().unwrap().query(range, found);
        }
    }
}
