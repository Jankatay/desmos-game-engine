mod base;

use macroquad::prelude::*;
use crate::base::*;

#[macroquad::main("desmos-game-engine")]
async fn main() {
    let (mut x,mut y) = (0.0, 0.0);
    loop {
        if is_key_pressed(KeyCode::Right) {
            x += 50.0;
        } else if is_key_pressed(KeyCode::Left) {
            x -= 50.0;
        }
        if is_key_pressed(KeyCode::Up) {
            y -= 50.0;
        } else if is_key_pressed(KeyCode::Down) {
            y += 50.0;
        }
        clear_background(WHITE);
        draw_grid_2d(vec2(400.+x, 400.+y), 200., 100.0, BLACK);
        draw_axis(vec2(400.+x, 400.+y), 200., 100., 1.0, RED);
        next_frame().await;
    }
}
