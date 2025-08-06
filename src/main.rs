use macroquad::prelude::*;

#[derive(Debug, Clone, Copy)]
struct Point {
    x: f32,
    y: f32,
}

impl Point {
    fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[macroquad::main("Chaikin")]
async fn main() {
    let mut raw_points: Vec<(f32, f32)> = Vec::new();
    let mut is_line = false;
    let mut is_err = false;
    let mut clear = false;
    let mut begindraw = false;

    let mut steps = 0;
    let mut etaps: Vec<Vec<Point>> = Vec::new();

    loop {
        clear_background(BLACK);

        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            raw_points.push((mx, my));
        }

        if is_key_pressed(KeyCode::C) {
            clear = true;
            is_line = false;
            begindraw = false;
            is_err = false;
            
        }

        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        if is_key_pressed(KeyCode::Enter) {
            if raw_points.len() > 2{
                let converted_points: Vec<Point> = raw_points
                    .iter()
                    .map(|&(x, y)| Point::new(x, y))
                    .collect();

                etaps.clear();
                etaps.push(converted_points.clone());

                let mut current = converted_points;
                for _ in 0..4 {
                    current = chaikin(current);
                    etaps.push(current.clone());
                }
                steps = 0;
                begindraw = true;
                is_line = false;
            } else if raw_points.len() == 2 {
                is_line = true;
            } else {
                is_err = true;
            }
        }

        if is_line {
            let (x1, y1) = raw_points[0];
            let (x2, y2) = raw_points[1];
            draw_line(x1, y1, x2, y2, 2.0, BLUE);
           // is_line = false;
        }

        if is_err {
            let s = "You must draw at least two points!";
            draw_text(
                s,
                screen_width() - (s.len() as f32) * 13.0,
                screen_height() - 10.0,
                30.0,
                RED
            );
        }

        if clear {
            raw_points.clear();
            is_err = false;
            clear = false;
            begindraw = false;
            etaps.clear();
            steps = 0;
        }

        if begindraw && !etaps.is_empty() {
            let index = steps / 40;
            let index = index.min(etaps.len() - 1);
            let points = &etaps[index];

            for i in 0..points.len() - 1 {
                let p1 = points[i];
                let p2 = points[i + 1];
                draw_line(p1.x, p1.y, p2.x, p2.y, 2.0, BLUE);
            }

            steps += 1;
        }

        for &(x, y) in &raw_points {
            draw_circle(x, y, 3.0, GRAY);
            draw_circle(x, y, 1.0, BLACK);
        }

        draw_text("Click Esc to quit.", 20.0, 20.0, 20.0, YELLOW);
        draw_text("Click left mouse to put control points", 20.0, 40.0, 20.0, YELLOW);
        draw_text("Click C to reset control points.", 20.0, 60.0, 20.0, YELLOW);
        draw_text("Click Enter to start the animation.", 20.0, 80.0, 20.0, YELLOW);

        next_frame().await;
    }
}

fn chaikin(chaikin_points: Vec<Point>) -> Vec<Point> {
    let length = chaikin_points.len();
    if length < 2 {
        return chaikin_points;
    }

    let mut new_points = vec![chaikin_points[0]];

    for i in 0..length - 1 {
        let current = chaikin_points[i];
        let next = chaikin_points[i + 1];
        let dx = next.x - current.x;
        let dy = next.y - current.y;

        let new_1 = Point::new(current.x + dx * 0.25, current.y + dy * 0.25);
        let new_2 = Point::new(current.x + dx * 0.75, current.y + dy * 0.75);

        new_points.push(new_1);
        new_points.push(new_2);
    }

    new_points.push(chaikin_points[length - 1]);
    new_points
}
