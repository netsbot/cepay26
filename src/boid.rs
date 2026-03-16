use nannou::Draw;
use nannou::color::RED;
use nannou::geom::Vec2;
use nannou::math::Vec2Angle;
use nannou::prelude::{Point2, Rect, vec2};

#[derive(Copy, Clone)]
pub struct Boid {
    pub pos: Point2,
    pub vel: Vec2,
    pub accel: Vec2,
    pub max_speed: f32,
    pub max_force: f32,
}

impl Boid {
    pub fn display(&self, draw: &Draw) {
        draw.tri()
            .xy(self.pos)
            .color(RED)
            .rotate(self.vel.angle())
            .w_h(15.0, 10.0);
    }

    pub fn update(&mut self, others: &[Boid]) {
        let mut sep_steer = vec2(0.0, 0.0);
        let mut ali_sum = vec2(0.0, 0.0);
        let mut coh_sum = vec2(0.0, 0.0);

        let mut sep_count = 0;
        let mut ali_count = 0;
        let mut coh_count = 0;

        let sep_dist_sq = 25.0 * 25.0;
        let neigh_dist_sq = 50.0 * 50.0;

        for entity in others {
            let d_sq = self.pos.distance_squared(entity.pos);
            if d_sq > 0.0 {
                if d_sq < sep_dist_sq {
                    let diff = (self.pos - entity.pos).normalize() / d_sq.sqrt();
                    sep_steer += diff;
                    sep_count += 1;
                }
                if d_sq < neigh_dist_sq {
                    ali_sum += entity.vel;
                    coh_sum += entity.pos;
                    ali_count += 1;
                    coh_count += 1;
                }
            }
        }

        if sep_count > 0 {
            sep_steer /= sep_count as f32;
            if sep_steer.length() > 0.0 {
                sep_steer = (sep_steer.normalize() * self.max_speed) - self.vel;
                sep_steer = sep_steer.clamp_length_max(self.max_force);
            }
        }

        let mut ali_steer = vec2(0.0, 0.0);
        if ali_count > 0 {
            ali_sum /= ali_count as f32;
            ali_steer = (ali_sum.normalize() * self.max_speed) - self.vel;
            ali_steer = ali_steer.clamp_length_max(self.max_force);
        }

        let mut coh_steer = vec2(0.0, 0.0);
        if coh_count > 0 {
            coh_sum /= coh_count as f32;
            coh_steer = self.seek(coh_sum);
        }

        // Apply all forces with weights
        self.apply_force(sep_steer * 1.5);
        self.apply_force(ali_steer * 1.0);
        self.apply_force(coh_steer * 1.0);

        // Physics Step
        self.vel += self.accel;
        self.vel = self.vel.clamp_length_max(self.max_speed);
        self.pos += self.vel;
        self.accel *= 0.0;
    }

    pub fn apply_force(&mut self, force: Vec2) {
        self.accel += force;
    }

    fn seek(&self, target: Point2) -> Vec2 {
        let desired = (target - self.pos).normalize() * self.max_speed;
        let steer = desired - self.vel;
        steer.clamp_length_max(self.max_force)
    }

    pub fn borders(&mut self, rect: Rect) {
        if self.pos.x < rect.left() {
            self.pos.x = rect.right();
        }
        if self.pos.y < rect.bottom() {
            self.pos.y = rect.top();
        }
        if self.pos.x > rect.right() {
            self.pos.x = rect.left();
        }
        if self.pos.y > rect.top() {
            self.pos.y = rect.bottom();
        }
    }
}
