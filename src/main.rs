use nannou::prelude::*;
use rayon::prelude::*;
use wa1::Boid;
use wa1::{Model, Quadtree};

fn main() {
    nannou::app(model).update(update).simple_window(view).run();
}

fn model(app: &App) -> Model {
    let rect = app.window_rect();
    let mut entities = Vec::new();

    // for _ in 0..20 {
    //     entities.push(Entity::Food(Food {
    //         pos: vec2(
    //             random_range(rect.left(), rect.right()),
    //             random_range(rect.bottom(), rect.top()),
    //         ),
    //         energy: 10,
    //     }));
    // }

    for _ in 0..30000 {
        entities.push(Boid {
            pos: vec2(
                random_range(rect.left(), rect.right()),
                random_range(rect.bottom(), rect.top()),
            ),
            vel: vec2(random_f32() - 0.5, random_f32() - 0.5).normalize() * 2.0,
            accel: vec2(0.0, 0.0),
            max_speed: 2.0,
            max_force: 0.1,
        });
    }

    Model { entities }
}

fn update(app: &App, model: &mut Model, _update: Update) {
    let rect = app.window_rect();

    // 1. Rebuild Quadtree from current state
    let mut qt = Quadtree::new(rect, 4);
    for entity in &model.entities {
        qt.insert(*entity);
    }

    model.entities.par_iter_mut().for_each(|entity| {
        let mut neighbors = Vec::new();
        let query_rect = Rect::from_x_y_w_h(entity.pos.x, entity.pos.y, 50.0, 50.0);
        qt.query(query_rect, &mut neighbors);

        entity.update(&neighbors);
        entity.borders(rect);
    });
}

fn view(app: &App, model: &Model, frame: Frame) {
    let draw = app.draw();
    draw.background().color(WHITE);

    for entity in &model.entities {
        entity.display(&draw)
    }

    draw.to_frame(app, &frame).unwrap();
}
