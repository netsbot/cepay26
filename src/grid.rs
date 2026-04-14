use nannou::prelude::*;
use crate::traits::{Positioned, SpatialPartition};

#[derive(Clone)]
pub struct UniformGrid<T: Positioned + Clone> {
    boundary: Rect,
    cols: usize,
    rows: usize,
    cells: Vec<Vec<T>>,
    _cell_w: f32,
    _cell_h: f32,
}

impl<T: Positioned + Clone> UniformGrid<T> {
    pub fn new(boundary: Rect, cols: usize, rows: usize) -> Self {
        let cell_w = boundary.w() / cols as f32;
        let cell_h = boundary.h() / rows as f32;
        let mut cells = Vec::with_capacity(cols * rows);
        for _ in 0..(cols * rows) {
            cells.push(Vec::new());
        }
        Self {
            boundary,
            cols,
            rows,
            cells,
            _cell_w: cell_w,
            _cell_h: cell_h,
        }
    }

    fn get_cell_index(&self, pos: Point2) -> Option<usize> {
        if !self.boundary.contains(pos) {
            return None;
        }
        let x_norm = (pos.x - self.boundary.left()) / self.boundary.w();
        let y_norm = (pos.y - self.boundary.bottom()) / self.boundary.h();
        
        let col = (x_norm * self.cols as f32).floor() as usize;
        let row = (y_norm * self.rows as f32).floor() as usize;
        
        // Clamp to handle edge cases
        let col = col.min(self.cols - 1);
        let row = row.min(self.rows - 1);
        
        Some(row * self.cols + col)
    }
}

impl<T: Positioned + Clone> SpatialPartition<T> for UniformGrid<T> {
    fn insert(&mut self, entity: T) -> bool {
        if let Some(idx) = self.get_cell_index(entity.pos()) {
            self.cells[idx].push(entity);
            true
        } else {
            false
        }
    }

    fn query(&self, range: Rect, found: &mut Vec<T>) {
        if !self.boundary.overlap(range).is_some() {
            return;
        }

        // Determine min/max cell indices to check
        let x_min_norm = ((range.left() - self.boundary.left()) / self.boundary.w()).clamp(0.0, 0.999);
        let x_max_norm = ((range.right() - self.boundary.left()) / self.boundary.w()).clamp(0.0, 0.999);
        let y_min_norm = ((range.bottom() - self.boundary.bottom()) / self.boundary.h()).clamp(0.0, 0.999);
        let y_max_norm = ((range.top() - self.boundary.bottom()) / self.boundary.h()).clamp(0.0, 0.999);

        let col_min = (x_min_norm * self.cols as f32).floor() as usize;
        let col_max = (x_max_norm * self.cols as f32).floor() as usize;
        let row_min = (y_min_norm * self.rows as f32).floor() as usize;
        let row_max = (y_max_norm * self.rows as f32).floor() as usize;

        for r in row_min..=row_max {
            for c in col_min..=col_max {
                let idx = r * self.cols + c;
                for entity in &self.cells[idx] {
                    if range.contains(entity.pos()) {
                        found.push(entity.clone());
                    }
                }
            }
        }
    }

    fn clear(&mut self) {
        for cell in &mut self.cells {
            cell.clear();
        }
    }
}
