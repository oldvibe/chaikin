use macroquad::prelude::*;

#[macroquad::main("Chaikin")]
async fn main() {
    let mut points: Vec<(f32, f32)> = Vec::new();
    // let mut first_point: Option<(f32, f32)> = None;
    // let mut second_point: Option<(f32, f32)> = None;
    let mut is_line = false;
    let mut is_Err = false;
    let mut clear = false;

    loop {
        clear_background(BLACK);
        // println!("sm");
        if is_mouse_button_pressed(MouseButton::Left) {
            // println!("i'm in");
            let (mx, my) = mouse_position();
            points.push((mx, my));
        }
        if is_key_pressed(KeyCode::C) {
            //points.clear();
            clear = true;
        }
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        if is_key_pressed(KeyCode::Enter) {
            if points.len() > 2 {
                //Chaikin(points.clone());

            } else if points.len() == 2 {
                is_line = true;
            } else if points.len() < 2 {
                is_Err = true;
            }
        }
        if is_line {
            let x1 = points[0].0;
            let y1 = points[0].1;
            let x2 = points[1].0;
            let y2 = points[1].1;
            draw_line(x1, y1, x2, y2, 2.0, RED);
            is_line = false;
            
        }
        if is_Err {
            let s = "you must draw at least two points!";
            draw_text(
                s,
                screen_width() - (s.len() as f32) * 13.0,
                screen_height() - 10.0,
                30.0,
                RED
            );
           // is_Err = false;
        }
        if clear {
            points.clear();
            clear = false;
           // is_Err = false;
        }
        // if is_mouse_button_pressed(MouseButton::Left)  {
        //     println!("i'm in");
        //     let (x, y) = mouse_position();
        //     let first_point ==
        //     points.push((x, y));
        // }

        for &(x, y) in &points {
           // println!("i'm in");
            draw_circle(x, y, 3.0, GRAY);
            draw_circle(x, y, 1.0, BLACK);
        }

        // if points.len() >= 2 {
        //     for i in 0..points.len() - 1 {
        //         let (x1, y1) = points[i];
        //         let (x2, y2) = points[i + 1];
        //         // draw_line(x1, y1, x2, y2, 2.0, RED);
        //     }
        // }

        // ui.label(None, "Left");
        // if is_mouse_button_down(MouseButton::Right) {
        //     ui.label(None, "Right");
        // }
        // if is_mouse_button_down(MouseButton::Middle) {
        //     ui.label(None, "Middle");
        // }
        // draw_line(200.0, 500.0, 500.0, 200.0, 1.0, BLUE);
        // draw_line(500.0, 200.0, 40.0, 40.0, 1.0, BLUE);

        // draw_rectangle(screen_width() / 2.0 - 60.0, 100.0, 120.0, 60.0, GREEN);
        draw_text("Click Esc to quit.", 20.0, 20.0, 20.0, YELLOW);
        draw_text(
            "Click left mouse to put control points",
            20.0,
            40.0,
            20.0,
            YELLOW,
        );
        draw_text("Click C to reset control points.", 20.0, 60.0, 20.0, YELLOW);
        draw_text(
            "Click Enter to start the animation.",
            20.0,
            80.0,
            20.0,
            YELLOW,
        );
        next_frame().await;
    }
}

// fn Chaikin(vec_points: Vec<points>) {}
