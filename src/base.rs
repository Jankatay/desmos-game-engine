use macroquad::prelude::*;
use std::ops::Rem;
use std::fmt;

// now just calculating the screen size and camera position is enough to display the full grid
// otherwise I would have to draw HUGE lines when user is zoomed somewhere else.
pub fn draw_grid_2d(center: Vec2, mut area: f32, pixelsize: f32, color: Color) {
    // snap origin to a point such that center-pixelsize*someinteger can equal (0,0)
    area -= area.rem(pixelsize);
    let center = snap(center, pixelsize);
    // draw lines on the x and y axes one by one :3
    // standard macroquad library only has 3d grid-drawing for some reason.
    let mut i = 0.;
    while i < area {
        // draw lines on x and y directions
        // since I start drawing from the center I multiply i by -1.0 to "mirror" it.
        // this is satisfyingly efficient, I convince myself.
        draw_line(center.x+i, center.y-area, center.x+i, center.y+area, 1.0, color);
        draw_line(center.x+i*-1.0, center.y-area, center.x+i*-1., center.y+area, 1.0, color);
        draw_line(center.x-area, center.y+i, center.x+area, center.y+i, 1.0, color);
        draw_line(center.x-area, center.y+i*-1.0, center.x+area, center.y+i*-1., 1.0, color);
        i += pixelsize;
    }
}


// draw an axis similar to grid just with text showing numbered values this time
// same logic tho this one is more messy.
pub fn draw_axis(center: Vec2, area: f32, pixelsize: f32, fontsize: f32, color: Color) {
    // draw the x and y axis
    let center = snap(center, pixelsize);
    draw_line(center.x, center.y-area, center.x, center.y+area, 1.0, color);
    draw_line(center.x-area, center.y, center.x+area, center.y, 1.0, color);
    // I don't actually know why I want this feature but I want origin to be dynamic if needed.
    // Naming these took too much time because y axis is "negative = up, positive = down" and I kept
    // confusing myself.
    let mut x_pos = f32::floor(center.x + pixelsize);
    let mut x_neg = f32::floor(center.x - pixelsize);
    let mut y_neg = f32::floor(-1.0*center.y + pixelsize);
    let mut y_pos = f32::floor(-1.0*center.y - pixelsize);
    // now loop through and type all the numbers
    let fontsize = (pixelsize/4.0) as u16;
    let mut i = pixelsize;
    while i < area {
        // same idea as drawing lines in draw_grid. I can have an illusion of efficinecy this way.
        draw_rotated_text(x_pos, center.x+i, center.y, fontsize);
        draw_rotated_text(x_neg, center.x-i, center.y, fontsize);
        draw_rotated_text(y_pos, center.x, center.y+i, fontsize);
        draw_rotated_text(y_neg, center.x, center.y-i, fontsize);
        i += pixelsize;
    }
}

// Honestly it didn't take much longer to come up with a really cool way of not having the text in
// x/y axes overlap themselves and each other. I will just rotate the strings by PI/6.
fn draw_rotated_text<T: fmt::Display>(text: T, x: f32, y: f32, fontsize: u16) {
    // this will still be a global const it just will be hidden from other functions because I hate
    // global anything ever since I used haskell for a little.
    const ROTATED_TEXT: TextParams = TextParams {
        font: None,
        font_size: 50,
        font_scale: 1.0,
        font_scale_aspect: 1.0,
        rotation: std::f32::consts::PI/6.0,
        color: LIGHTGRAY
    };
    draw_text_ex(format!("{text}").as_str(), x, y, TextParams{font_size: fontsize, ..ROTATED_TEXT});
}


// snap some vector2d to an imaginary grid that could's pixelsize*someinteger away from (0,0)
fn snap(center: Vec2, pixelsize: f32) -> Vec2 {
    return Vec2{
        x: center.x - center.x.rem(pixelsize),
        y: center.y - center.y.rem(pixelsize)
    };

}
