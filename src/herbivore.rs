use crate::Entity;
use crate::dna::DNA;
use crate::traits::{Living, Positioned, Steerable};
use nannou::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum HerbivoreState {
    Wandering,
    Grazing,
    Evading,
}

#[derive(Clone)]
pub struct Herbivore {
    pub pos: Point2,
    pub vel: Vec2,
    pub accel: Vec2,
    pub dna: DNA,
    pub energy: f32,
    pub reproduction_cooldown: f32,
    pub state: HerbivoreState,
    pub wander_theta: f32,
}

impl Positioned for Herbivore {
    fn pos(&self) -> Point2 {
        self.pos
    }
}

impl Steerable for Herbivore {
    fn vel(&self) -> Vec2 {
        self.vel
    }
    fn accel(&self) -> Vec2 {
        self.accel
    }
    fn max_speed(&self) -> f32 {
        self.dna.max_speed
    }
    fn max_force(&self) -> f32 {
        self.dna.max_force(0.05)
    }
    fn apply_force(&mut self, force: Vec2) {
        self.accel += force;
    }
}

impl Living for Herbivore {
    fn energy(&self) -> f32 {
        self.energy
    }
    fn set_energy(&mut self, energy: f32) {
        self.energy = energy;
    }
    fn metabolize(&mut self, season_multiplier: f32) {
        let drain = self.dna.calc_energy_drain(self.vel.length());
        self.energy -= drain * season_multiplier;
    }
}

impl Herbivore {
    pub fn new(pos: Point2, dna: DNA, energy: f32) -> Self {
        Self {
            pos,
            vel: vec2(random_f32() - 0.5, random_f32() - 0.5).normalize() * 1.0,
            accel: vec2(0.0, 0.0),
            dna,
            energy,
            reproduction_cooldown: 5.0,
            state: HerbivoreState::Wandering,
            wander_theta: random_f32() * std::f32::consts::TAU,
        }
    }

    pub fn update(&mut self, neighbors: &[Entity], dt: f32, rect: Rect) {
        self.reproduction_cooldown = (self.reproduction_cooldown - dt).max(0.0);

        // 1. Determine State (State Machine)
        let mut predators = Vec::new();
        let mut foods = Vec::new();

        for n in neighbors {
            match n {
                Entity::Predator(p) => {
                    if self.pos.distance(p.pos) < self.dna.perception {
                        predators.push(p);
                    }
                }
                Entity::Food(f) => {
                    if self.pos.distance(f.pos) < self.dna.perception {
                        foods.push(f);
                    }
                }
                _ => {}
            }
        }

        if !predators.is_empty() {
            self.state = HerbivoreState::Evading;
        } else if !foods.is_empty() {
            self.state = HerbivoreState::Grazing;
        } else {
            self.state = HerbivoreState::Wandering;
        }

        // 2. Steering (Weighted Blend within state)
        match self.state {
            HerbivoreState::Evading => {
                let mut flee_force = vec2(0.0, 0.0);
                for p in predators {
                    flee_force += self.flee(p.pos);
                }
                self.apply_force(flee_force * self.dna.fear_weight);
            }
            HerbivoreState::Grazing => {
                // Find closest food
                if let Some(closest) = foods.iter().min_by(|a, b| {
                    self.pos
                        .distance_squared(a.pos)
                        .partial_cmp(&self.pos.distance_squared(b.pos))
                        .unwrap()
                }) {
                    let seek_force = self.seek(closest.pos);
                    self.apply_force(seek_force * self.dna.food_weight);
                }
            }
            HerbivoreState::Wandering => {
                let wander_force = self.wander();
                self.apply_force(wander_force);
            }
        }

        // Physics Step
        self.vel += self.accel * dt * 60.0;
        self.vel = self.vel.clamp_length_max(self.max_speed());
        self.pos += self.vel * dt * 60.0;
        self.accel *= 0.0;
        self.vel *= 0.98; // Damping for smoothness

        self.borders(rect);
    }

    fn seek(&self, target: Point2) -> Vec2 {
        let to_target = target - self.pos;
        let dist = to_target.length();
        if dist < 2.0 {
            return vec2(0.0, 0.0);
        }

        let slowdown_radius = 50.0;
        let speed = if dist < slowdown_radius {
            self.max_speed() * (dist / slowdown_radius)
        } else {
            self.max_speed()
        };

        let desired = to_target.normalize() * speed;
        let steer = desired - self.vel;
        steer.clamp_length_max(self.max_force())
    }

    fn flee(&self, target: Point2) -> Vec2 {
        let desired = (self.pos - target).normalize() * self.max_speed();
        let steer = desired - self.vel;
        steer.clamp_length_max(self.max_force())
    }

    fn wander(&mut self) -> Vec2 {
        let wander_radius = 20.0;
        let wander_distance = 50.0;
        let change = 0.05;
        self.wander_theta += random_range(-change, change);

        let wander_center = self.vel.normalize_or_zero() * wander_distance;
        let wander_offset = vec2(self.wander_theta.cos(), self.wander_theta.sin()) * wander_radius;
        let target = wander_center + wander_offset;
        target.clamp_length_max(self.max_force())
    }

    fn borders(&mut self, rect: Rect) {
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

    pub fn display(&self, draw: &Draw, show_vis: bool) {
        let color = match self.state {
            HerbivoreState::Wandering => WHITE,
            HerbivoreState::Grazing => GREEN,
            HerbivoreState::Evading => YELLOW,
        };

        if show_vis {
            draw.ellipse()
                .xy(self.pos)
                .radius(self.dna.perception)
                .no_fill()
                .stroke(rgba(1.0, 1.0, 1.0, 0.3))
                .stroke_weight(2.0);
        }

        draw.tri()
            .xy(self.pos)
            .color(color)
            .stroke(BLACK)
            .stroke_weight(1.0)
            .rotate(self.vel.angle())
            .w_h(10.0 * self.dna.size, 7.0 * self.dna.size);
    }
}
