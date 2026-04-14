use nannou::prelude::*;
use rayon::prelude::*;
use wa1::dna::DNA;
use wa1::environment::Season;
use wa1::food::Food;
use wa1::herbivore::Herbivore;
use wa1::predator::Predator;
use wa1::quadtree::Quadtree;
use wa1::traits::{Living, Positioned, SpatialPartition};
use wa1::{Entity, Model};

fn main() {
    nannou::app(model)
        .update(update)
        .simple_window(view)
        .size(1800, 1000)
        .run();
}

fn model(app: &App) -> Model {
    let rect = app.window_rect();
    let mut entities: Vec<Entity> = Vec::new();

    // Initial population
    for _ in 0..300 {
        let mut pos = vec2(
            random_range(rect.left(), rect.right()),
            random_range(rect.bottom(), rect.top()),
        );
        for _ in 0..10 {
            if !entities.iter().any(|e| e.pos().distance(pos) < 20.0) {
                break;
            }
            pos = vec2(
                random_range(rect.left(), rect.right()),
                random_range(rect.bottom(), rect.top()),
            );
        }
        let dna = DNA::random();
        entities.push(Entity::Herbivore(Herbivore::new(pos, dna, 0.5 * dna.max_energy())));
    }

    for _ in 0..100 {
        let mut pos = vec2(
            random_range(rect.left(), rect.right()),
            random_range(rect.bottom(), rect.top()),
        );
        for _ in 0..10 {
            if !entities.iter().any(|e| e.pos().distance(pos) < 25.0) {
                break;
            }
            pos = vec2(
                random_range(rect.left(), rect.right()),
                random_range(rect.bottom(), rect.top()),
            );
        }
        let mut dna = DNA::random();
        dna.size = random_range(1.0, 2.0); // Shift predators to be larger
        entities.push(Entity::Predator(Predator::new(pos, dna, 0.8 * dna.max_energy())));
    }

    for _ in 0..800 {
        entities.push(Entity::Food(Food::new(vec2(
            random_range(rect.left(), rect.right()),
            random_range(rect.bottom(), rect.top()),
        ))));
    }

    Model {
        entities,
        season: Season::Spring,
        is_optimized: true,
        show_vis: false,
        prev_keys: std::collections::HashSet::new(),
    }
}

fn update(app: &App, model: &mut Model, update: Update) {
    let rect = app.window_rect();
    let time_scale = 0.5;
    let dt = update.since_last.as_secs_f32() * time_scale;

    // 1. Season Cycle (every 10 seconds)
    if (update.since_start.as_secs_f32() as usize % 40) / 10 != (model.season as usize) {
        // Simple cycler: Spring -> Summer -> Autumn -> Winter
        // Actually, let's just use the time to derive season
        let season_idx = (update.since_start.as_secs_f32() as usize / 10) % 4;
        model.season = match season_idx {
            0 => Season::Spring,
            1 => Season::Summer,
            2 => Season::Autumn,
            _ => Season::Winter,
        };
    }

    // 2. Food Growth
    let growth_modifier = model.season.food_growth_rate();
    let food_count = model
        .entities
        .iter()
        .filter(|e| matches!(e, Entity::Food(_)))
        .count();

    if food_count < 2500 && random_f32() < 0.3 * growth_modifier {
        model.entities.push(Entity::Food(Food::new(vec2(
            random_range(rect.left(), rect.right()),
            random_range(rect.bottom(), rect.top()),
        ))));
    }



    // 4. Update Entities
    // We need a snapshot for neighbor sensing
    let entities_snapshot = model.entities.clone();

    // Build Spatial Partition if optimized
    let qt: Option<Quadtree<Entity>> = if model.is_optimized {
        let mut q = Quadtree::new(rect, 4, 0);
        for e in &entities_snapshot {
            q.insert(e.clone());
        }
        Some(q)
    } else {
        None
    };

    let season_multiplier = model.season.metabolic_multiplier();

    let mut new_entities = Vec::new();
    let current_entities = std::mem::take(&mut model.entities);

    // Parallel Update
    let results: Vec<(Option<Entity>, Option<Entity>)> = {
        current_entities
            .par_iter()
            .map(|entity| {
                let mut neighbors = Vec::new();
                if let Some(ref q) = qt {
                    let query_rect =
                        Rect::from_x_y_w_h(entity.pos().x, entity.pos().y, 400.0, 400.0);
                    q.query(query_rect, &mut neighbors);
                } else {
                    neighbors = entities_snapshot.clone(); // Naive O(N^2)
                }

                match entity {
                    Entity::Herbivore(h) => {
                        let mut h_clone = h.clone();
                        h_clone.update(&neighbors, dt, rect);
                        h_clone.metabolize(season_multiplier);

                        // Eat Food check
                        for n in &neighbors {
                            if let Entity::Food(f) = n {
                                if h_clone.pos.distance(f.pos) < 6.0 * h_clone.dna.size {
                                    h_clone.energy += 25.0;
                                    break;
                                }
                            }
                        }

                        // Predation check (being eaten)
                        let mut eaten_by_predator = false;
                        for n in &neighbors {
                            if let Entity::Predator(p) = n {
                                if p.pos.distance(h_clone.pos) < 7.0 * p.dna.size {
                                    if p.dna.size >= h_clone.dna.size * 0.85 {
                                        eaten_by_predator = true;
                                        break;
                                    }
                                }
                            }
                        }

                        if h_clone.energy <= 0.0 || eaten_by_predator {
                            (None, None)
                        } else {
                            // Reproduction check
                            let mut child = None;
                            let e_max = h_clone.dna.max_energy();
                            if h_clone.energy > 0.7 * e_max
                                && h_clone.reproduction_cooldown <= 0.0
                            {
                                if random_f32() < 0.08 * dt {
                                    let cost = 0.35 * e_max;
                                    h_clone.energy -= cost;
                                    child = Some(Entity::Herbivore(Herbivore::new(
                                        h_clone.pos,
                                        h_clone.dna.mutate(),
                                        cost,
                                    )));
                                    h_clone.reproduction_cooldown = 5.0;
                                }
                            }
                            (Some(Entity::Herbivore(h_clone)), child)
                        }
                    }
                    Entity::Predator(p) => {
                        let mut p_clone = p.clone();
                        p_clone.update(&neighbors, dt, rect);
                        p_clone.metabolize(season_multiplier);

                        // Predation gain check
                        for n in &neighbors {
                            if let Entity::Herbivore(h) = n {
                                if p_clone.pos.distance(h.pos) < 7.0 * p_clone.dna.size {
                                    if p_clone.dna.size >= h.dna.size * 0.85 {
                                        p_clone.energy += 70.0 + 30.0 * h.dna.mass();
                                        break; 
                                    }
                                }
                            }
                        }

                        if p_clone.energy <= 0.0 {
                            (None, None)
                        } else {
                            let mut child = None;
                            let e_max = p_clone.dna.max_energy();
                            if p_clone.energy > 0.7 * e_max
                                && p_clone.reproduction_cooldown <= 0.0
                            {
                                if random_f32() < 0.08 * dt {
                                    let cost = 0.35 * e_max;
                                    p_clone.energy -= cost;
                                    child = Some(Entity::Predator(Predator::new(
                                        p_clone.pos,
                                        p_clone.dna.mutate(),
                                        cost,
                                    )));
                                    p_clone.reproduction_cooldown = 5.0;
                                }
                            }
                            (Some(Entity::Predator(p_clone)), child)
                        }
                    }
                    Entity::Food(f) => {
                        // Check if eaten
                        let mut eaten = false;
                        for n in &neighbors {
                            if let Entity::Herbivore(h) = n {
                                if f.pos.distance(h.pos) < 6.0 * h.dna.size {
                                    eaten = true;
                                    break;
                                }
                            }
                        }
                        if eaten {
                            (None, None)
                        } else {
                            (Some(Entity::Food(*f)), None)
                        }
                    }
                }
            })
            .collect()
    };

    for (e, child) in results {
        if let Some(entity) = e {
            new_entities.push(entity);
        }
        if let Some(c) = child {
            new_entities.push(c);
        }
    }

    model.entities = new_entities;

    // 5. Minimum Seed Logic (Rebound)
    let herb_count = model
        .entities
        .iter()
        .filter(|e| matches!(e, Entity::Herbivore(_)))
        .count();
    let pred_count = model
        .entities
        .iter()
        .filter(|e| matches!(e, Entity::Predator(_)))
        .count();

    if herb_count < 5 {
        for _ in 0..5 {
            let mut pos = vec2(
                random_range(rect.left(), rect.right()),
                random_range(rect.bottom(), rect.top()),
            );
            for _ in 0..10 {
                if !model.entities.iter().any(|e| e.pos().distance(pos) < 20.0) {
                    break;
                }
                pos = vec2(
                    random_range(rect.left(), rect.right()),
                    random_range(rect.bottom(), rect.top()),
                );
            }
            let dna = DNA::random();
            model.entities.push(Entity::Herbivore(Herbivore::new(pos, dna, 0.5 * dna.max_energy())));
        }
    }

    if pred_count < 5 && herb_count > 20 {
        for _ in 0..5 {
            let mut pos = vec2(
                random_range(rect.left(), rect.right()),
                random_range(rect.bottom(), rect.top()),
            );
            for _ in 0..10 {
                if !model.entities.iter().any(|e| e.pos().distance(pos) < 25.0) {
                    break;
                }
                pos = vec2(
                    random_range(rect.left(), rect.right()),
                    random_range(rect.bottom(), rect.top()),
                );
            }
            let dna = DNA::random();
            model.entities.push(Entity::Predator(Predator::new(pos, dna, 0.8 * dna.max_energy())));
        }
    }

    // 6. Handle Input (Debounced)
    if app.keys.down.contains(&Key::M) && !model.prev_keys.contains(&Key::M) {
        model.is_optimized = !model.is_optimized;
    }
    if app.keys.down.contains(&Key::V) && !model.prev_keys.contains(&Key::V) {
        model.show_vis = !model.show_vis;
    }
    model.prev_keys = app.keys.down.iter().cloned().collect();
}

fn view(app: &App, model: &Model, frame: Frame) {
    let draw = app.draw();
    draw.background().color(model.season.background_color());

    for entity in &model.entities {
        match entity {
            Entity::Herbivore(h) => h.display(&draw, model.show_vis),
            Entity::Predator(p) => p.display(&draw, model.show_vis),
            Entity::Food(f) => f.display(&draw),
        }
    }

    // Dashboard
    let fps = app.fps();

    // Calculate Averages
    let (avg_size, avg_speed) = {
        let mut total_size = 0.0;
        let mut total_speed = 0.0;
        let count = model
            .entities
            .iter()
            .filter(|e| matches!(e, Entity::Herbivore(_)))
            .count();
        if count > 0 {
            for e in &model.entities {
                if let Entity::Herbivore(h) = e {
                    total_size += h.dna.size;
                    total_speed += h.vel.length();
                }
            }
            (total_size / count as f32, total_speed / count as f32)
        } else {
            (0.0, 0.0)
        }
    };

    let herb_count = model
        .entities
        .iter()
        .filter(|e| matches!(e, Entity::Herbivore(_)))
        .count();
    let pred_count = model
        .entities
        .iter()
        .filter(|e| matches!(e, Entity::Predator(_)))
        .count();
    let food_count = model
        .entities
        .iter()
        .filter(|e| matches!(e, Entity::Food(_)))
        .count();

    let text = format!(
        "FPS: {:.1}\nMode: {}\nSeason: {:?}\nHerbs: {}\nPreds: {}\nFood: {}\nAvg Size: {:.2}\nAvg Speed: {:.2}\n'M' Toggle Optimization | 'V' Toggle Vis",
        fps,
        if model.is_optimized {
            "Optimized"
        } else {
            "Naive"
        },
        model.season,
        herb_count,
        pred_count,
        food_count,
        avg_size,
        avg_speed
    );

    draw.text(&text)
        .xy(app.window_rect().top_left() + vec2(150.0, -100.0))
        .color(BLACK)
        .font_size(16);

    draw.to_frame(app, &frame).unwrap();
}
