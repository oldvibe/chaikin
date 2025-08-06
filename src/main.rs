use macroquad::prelude::*;

#[derive(Clone, Copy, Debug)]
struct Point {
    x: f32,
    y: f32,
}

impl Point {
    pub fn new(x: f32, y: f32) -> Point {
        Point { x, y }
    }
}

#[macroquad::main("chaikin")]
async fn main() {
    let mut points: Vec<Point> = Vec::new();
    let mut etaps: Vec<Vec<Point>> = Vec::new();
    let mut is_line= false;
    let mut animate = false;
    let mut is_pressed = false;
    let mut index = 0;
    let mut err = false;
    let mut steps = 0;

    loop {
        
        if steps == 210 {
            steps = 0;
        }

        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        if is_key_pressed(KeyCode::C) {
            points.clear();
            is_line= false;
            animate = false;
            err = false;
            steps = 0;
        }

        if is_key_pressed(KeyCode::Enter) {
            if points.len() > 2 {
                etaps = chaikin(points.clone());
                animate = true;
            } else if points.len() == 2 {
                is_line= true;
            } else if points.len() < 2 {
                err = true;
            }
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            let coords = mouse_position();
            println!("{:?}", coords);
            if !animate && !is_line{
                let coords = mouse_position();
                points.push(Point::new(coords.0, coords.1));
                err = false;
            }
        }
        if is_mouse_button_down(MouseButton::Left) {
            if is_line|| animate {
                for p in points.clone() {
                    if
                        mouse_position().0 >= p.x - 10.0 &&
                        mouse_position().0 <= p.x + 10.0 &&
                        mouse_position().1 >= p.y - 10.0 &&
                        mouse_position().1 <= p.y + 10.0
                    {
                        is_pressed = true;
                    }
                    if is_pressed {
                        if index < points.len() {
                            points[index] = Point::new(mouse_position().0, mouse_position().1);
                        }
                        etaps = chaikin(points.clone());
                    } else {
                        index += 1;
                    }
                }
            }
        } else if is_mouse_button_released(MouseButton::Left) {
            is_pressed = false;
            index = 0;
        }

        if is_line{
            let x1 = points[0].x;
            let y1 = points[0].y;
            let x2 = points[1].x;
            let y2 = points[1].y;
            draw_line(x1, y1, x2, y2, 2.0, BLUE);
        }
        draw_text(&format!("Steps: {:?}", steps / 30 + 1), 3.0, 596.0, 30.0, RED);
        if animate {
            let points = etaps[steps / 30].clone();

            for i in 0..points.len() - 1 {
                let x1 = points[i].x;
                let y1 = points[i].y;
                let x2 = points[i + 1].x;
                let y2 = points[i + 1].y;
                draw_line(x1, y1, x2, y2, 2.0, WHITE);
            }

            steps += 1;
        }

        for point in &points {
            draw_circle(point.x, point.y, 3.0, WHITE);
            draw_circle(point.x, point.y, 2.0, BLACK);
        }

        if err {
            let s = "you must draw at least two points!";
            draw_text(
                s,
                screen_width() - (s.len() as f32) * 13.0,
                screen_height() - 10.0,
                30.0,
                RED
            );
        }

        draw_text("Click Esc to quit.", 20.0, 20.0, 20.0, YELLOW);
        draw_text("Click left mouse to put control points", 20.0, 40.0, 20.0, YELLOW);
        draw_text("Click C to reset control points.", 20.0, 60.0, 20.0, YELLOW);
        draw_text("Click Enter to start the animation.", 20.0, 80.0, 20.0, YELLOW);

        next_frame().await;
    }
}

fn chaikin(default_points: Vec<Point>) -> Vec<Vec<Point>> {
    let mut etaps: Vec<Vec<Point>> = vec![];
    etaps.push(default_points.clone());

    let mut prev_points: Vec<Point> = default_points;

    for _ in 1..=6 {
        prev_points = sub_chaikin(prev_points);
        etaps.push(prev_points.clone());
    }

    etaps
}

fn sub_chaikin(chaikin_points: Vec<Point>) -> Vec<Point> {
    let length = chaikin_points.len();
    let start_point = chaikin_points[0];
    let end_point = chaikin_points[length - 1];

    let mut new_points = vec![start_point];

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

    new_points.push(end_point);

    new_points
}
