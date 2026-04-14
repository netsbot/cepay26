use crate::Entity;
use crate::dna::DNA;
use crate::traits::{Living, Positioned, Steerable};
use nannou::prelude::*;

#[derive(Clone)]
pub struct Predator {
    pub pos: Point2,
    pub vel: Vec2,
    pub accel: Vec2,
    pub dna: DNA,
    pub energy: f32,
    pub reproduction_cooldown: f32,
    pub wander_theta: f32,
}

impl Positioned for Predator {
    fn pos(&self) -> Point2 { self.pos }
}

impl Steerable for Predator {
    fn vel(&self) -> Vec2 { self.vel }
    fn accel(&self) -> Vec2 { self.accel }
    fn max_speed(&self) -> f32 { self.dna.max_speed }
    fn max_force(&self) -> f32 {
        self.dna.max_force(0.08)
    }
    fn apply_force(&mut self, force: Vec2) {
        self.accel += force;
    }
}

impl Living for Predator {
    fn energy(&self) -> f32 { self.energy }
    fn set_energy(&mut self, energy: f32) {
        self.energy = energy;
    }
    fn metabolize(&mut self, season_multiplier: f32) {
        let drain = self.dna.calc_energy_drain(self.vel.length());
        self.energy -= drain * season_multiplier;
    }
}

impl Predator {
    pub fn new(pos: Point2, dna: DNA, energy: f32) -> Self {
        Self {
            pos,
            vel: vec2(random_f32() - 0.5, random_f32() - 0.5).normalize() * 1.2,
            accel: vec2(0.0, 0.0),
            dna,
            energy,
            reproduction_cooldown: 5.0,
            wander_theta: random_f32() * std::f32::consts::TAU,
        }
    }

    pub fn update(&mut self, neighbors: &[Entity], dt: f32, rect: Rect) {
        self.reproduction_cooldown = (self.reproduction_cooldown - dt).max(0.0);

        let mut preys = Vec::new();
        for n in neighbors {
            if let Entity::Herbivore(h) = n {
                if self.pos.distance(h.pos) < self.dna.perception {
                    if self.dna.size >= h.dna.size * 0.85 {
                        preys.push(h);
                    }
                }
            }
        }

        if !preys.is_empty() {
            if let Some(closest) = preys.iter().min_by(|a, b| {
                self.pos.distance_squared(a.pos).partial_cmp(&self.pos.distance_squared(b.pos)).unwrap()
            }) {
                let seek_force = self.seek(closest.pos);
                self.apply_force(seek_force * self.dna.hunt_weight);
            }
        } else {
            let wander_force = self.wander();
            self.apply_force(wander_force);
        }

        // Physics Step
        self.vel += self.accel * dt * 60.0;
        self.vel = self.vel.clamp_length_max(self.max_speed());
        self.pos += self.vel * dt * 60.0;
        self.accel *= 0.0;
        self.vel *= 0.98; // Damping

        self.borders(rect);
    }

    fn seek(&self, target: Point2) -> Vec2 {
        let to_target = target - self.pos;
        let dist = to_target.length();
        if dist < 2.0 { return vec2(0.0, 0.0); }

        let desired = to_target.normalize() * self.max_speed();
        let steer = desired - self.vel;
        steer.clamp_length_max(self.max_force())
    }

    fn wander(&mut self) -> Vec2 {
        let wander_radius = 25.0;
        let wander_distance = 60.0;
        let change = 0.05;
        self.wander_theta += random_range(-change, change);
        
        let wander_center = self.vel.normalize_or_zero() * wander_distance;
        let wander_offset = vec2(self.wander_theta.cos(), self.wander_theta.sin()) * wander_radius;
        let target = wander_center + wander_offset;
        target.clamp_length_max(self.max_force())
    }

    fn borders(&mut self, rect: Rect) {
        if self.pos.x < rect.left() { self.pos.x = rect.right(); }
        if self.pos.y < rect.bottom() { self.pos.y = rect.top(); }
        if self.pos.x > rect.right() { self.pos.x = rect.left(); }
        if self.pos.y > rect.top() { self.pos.y = rect.bottom(); }
    }

    pub fn display(&self, draw: &Draw, show_vis: bool) {
        if show_vis {
            draw.ellipse()
                .xy(self.pos)
                .radius(self.dna.perception)
                .no_fill()
                .stroke(rgba(1.0, 0.0, 0.0, 0.3))
                .stroke_weight(2.0);
        }

        draw.tri()
            .xy(self.pos)
            .color(RED)
            .stroke(BLACK)
            .stroke_weight(1.0)
            .rotate(self.vel.angle())
            .w_h(15.0 * self.dna.size, 10.0 * self.dna.size);
    }
}
