use macroquad::prelude::*;

pub async fn draw_loading() {
    clear_background(BLACK);
    let text = "Loading...";
    let dim = measure_text(text, None, 200, 1.0);
    draw_text(text, screen_width()/2.0 - dim.width/2.0, screen_height()/2.0, 200.0, VIOLET);
    next_frame().await;
}

pub fn rect_hit(x1: f32, y1: f32, w1: f32, h1: f32, x2: f32, y2: f32, w2: f32, h2: f32) -> bool {
    x1 < x2 + w2 && x2 < x1 + w1 && y1 < y2 + h2 && y2 < y1 + h1
}