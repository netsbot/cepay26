use nannou::prelude::*;

#[derive(Debug, Clone, Copy)]
pub struct DNA {
    pub size: f32,
    pub max_speed: f32,
    pub agility: f32,
    pub perception: f32,
    pub food_weight: f32,
    pub fear_weight: f32,
    pub hunt_weight: f32,
}

impl DNA {
    pub fn random() -> Self {
        Self {
            size: random_range(0.6, 1.6),
            max_speed: random_range(1.0, 4.5), // Match task.md
            agility: random_range(0.6, 1.6),   // Match task.md
            perception: random_range(30.0, 140.0),
            food_weight: random_range(0.0, 2.5),
            fear_weight: random_range(0.0, 2.5),
            hunt_weight: random_range(0.0, 2.5),
        }
    }

    pub fn mutate(&self) -> Self {
        let mut child = *self;
        let mutation_chance = 0.1; // 10% chance
        let mutation_amount = 0.1; // 10% shift

        let mutate_gene = |val: &mut f32, min: f32, max: f32| {
            if random_f32() < mutation_chance {
                *val += random_range(-mutation_amount, mutation_amount) * (*val);
                *val = val.clamp(min, max);
            }
        };

        mutate_gene(&mut child.size, 0.6, 1.6);
        mutate_gene(&mut child.max_speed, 1.0, 4.5);
        mutate_gene(&mut child.agility, 0.6, 1.6);
        mutate_gene(&mut child.perception, 30.0, 140.0);
        mutate_gene(&mut child.food_weight, 0.0, 5.0);
        mutate_gene(&mut child.fear_weight, 0.0, 5.0);
        mutate_gene(&mut child.hunt_weight, 0.0, 5.0);

        child
    }

    pub fn mass(&self) -> f32 {
        self.size.powi(3)
    }

    pub fn max_force(&self, base_force: f32) -> f32 {
        let m = self.mass().max(0.3); // Clamped mass for force calculation
        m * base_force * self.agility
    }

    pub fn max_energy(&self) -> f32 {
        80.0 * self.mass()
    }

    pub fn calc_energy_drain(&self, current_speed: f32) -> f32 {
        let m = self.mass();
        // Edrain = (0.0025 * m * speed^2) + (0.0008 * perception) + 0.02
        (0.0025 * m * current_speed.powi(2)) + (0.0008 * self.perception) + 0.02
    }
}
