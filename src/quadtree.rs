use crate::traits::{Positioned, SpatialPartition};
use nannou::prelude::*;


#[derive(Clone)]
pub struct Quadtree<T: Positioned + Clone> {
    boundary: Rect,
    capacity: usize,
    depth: usize,
    entities: Vec<T>,
    divided: bool,
    northwest: Option<Box<Quadtree<T>>>,
    northeast: Option<Box<Quadtree<T>>>,
    southwest: Option<Box<Quadtree<T>>>,
    southeast: Option<Box<Quadtree<T>>>,
}

impl<T: Positioned + Clone> Quadtree<T> {
    pub const MAX_DEPTH: usize = 12;

    pub fn new(boundary: Rect, capacity: usize, depth: usize) -> Self {
        Self {
            boundary,
            capacity,
            depth,
            entities: Vec::with_capacity(capacity),
            divided: false,
            northwest: None,
            northeast: None,
            southwest: None,
            southeast: None,
        }
    }

    fn subdivide(&mut self) {
        let x = self.boundary.x();
        let y = self.boundary.y();
        let w = self.boundary.w() / 2.0;
        let h = self.boundary.h() / 2.0;

        self.northwest = Some(Box::new(Quadtree::new(
            Rect::from_x_y_w_h(x - w / 2.0, y + h / 2.0, w, h),
            self.capacity,
            self.depth + 1,
        )));
        self.northeast = Some(Box::new(Quadtree::new(
            Rect::from_x_y_w_h(x + w / 2.0, y + h / 2.0, w, h),
            self.capacity,
            self.depth + 1,
        )));
        self.southwest = Some(Box::new(Quadtree::new(
            Rect::from_x_y_w_h(x - w / 2.0, y - h / 2.0, w, h),
            self.capacity,
            self.depth + 1,
        )));
        self.southeast = Some(Box::new(Quadtree::new(
            Rect::from_x_y_w_h(x + w / 2.0, y - h / 2.0, w, h),
            self.capacity,
            self.depth + 1,
        )));

        self.divided = true;

        let items: Vec<T> = self.entities.drain(..).collect();
        for e in items {
            self.insert_to_children(e);
        }
    }

    fn insert_to_children(&mut self, entity: T) -> bool {
        self.northwest.as_mut().unwrap().insert(entity.clone())
            || self.northeast.as_mut().unwrap().insert(entity.clone())
            || self.southwest.as_mut().unwrap().insert(entity.clone())
            || self.southeast.as_mut().unwrap().insert(entity)
    }
}

impl<T: Positioned + Clone> SpatialPartition<T> for Quadtree<T> {
    fn insert(&mut self, entity: T) -> bool {
        if !self.boundary.contains(entity.pos()) {
            return false;
        }

        // If already divided, pass to children
        if self.divided {
            return self.insert_to_children(entity);
        }

        // If not divided and has space, keep here
        if self.entities.len() < self.capacity {
            self.entities.push(entity);
            return true;
        }

        // Full but not divided: subdivide if possible
        if self.depth < Self::MAX_DEPTH {
            self.subdivide();
            self.insert_to_children(entity)
        } else {
            // At max depth, just overflow this leaf
            self.entities.push(entity);
            return true;
        }
    }


    fn query(&self, range: Rect, found: &mut Vec<T>) {
        if !self.boundary.overlap(range).is_some() {
            return;
        }

        for entity in &self.entities {
            if range.contains(entity.pos()) {
                found.push(entity.clone());
            }
        }

        if self.divided {
            self.northwest.as_ref().unwrap().query(range, found);
            self.northeast.as_ref().unwrap().query(range, found);
            self.southwest.as_ref().unwrap().query(range, found);
            self.southeast.as_ref().unwrap().query(range, found);
        }
    }

    fn clear(&mut self) {
        self.entities.clear();
        self.divided = false;
        self.northwest = None;
        self.northeast = None;
        self.southwest = None;
        self.southeast = None;
    }
}
