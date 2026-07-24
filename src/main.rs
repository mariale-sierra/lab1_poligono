mod framebuffer;
mod line;
mod polygon;

use raylib::prelude::*;

use crate::framebuffer::Framebuffer;
use crate::polygon::draw_poligon;
use crate::polygon::fill_polygon;

fn main() {
    // Canvas sized to fit given polygons
    let image_width = 800;
    let image_height = 600;

    let image = Image::gen_image_color(image_width, image_height, Color::BLACK);
    let mut framebuffer = Framebuffer::new(image);

    // Polygons provided in the assignment
    let poly1 = [
        Vector2::new(165.0, 380.0), Vector2::new(185.0, 360.0), Vector2::new(180.0, 330.0),
        Vector2::new(207.0, 345.0), Vector2::new(233.0, 330.0), Vector2::new(230.0, 360.0),
        Vector2::new(250.0, 380.0), Vector2::new(220.0, 385.0), Vector2::new(205.0, 410.0),
        Vector2::new(193.0, 383.0),
    ];

    let poly2 = [
        Vector2::new(321.0, 335.0), Vector2::new(288.0, 286.0), Vector2::new(339.0, 251.0),
        Vector2::new(374.0, 302.0),
    ];

    let poly3 = [
        Vector2::new(377.0, 249.0), Vector2::new(411.0, 197.0), Vector2::new(436.0, 249.0),
    ];

    let poly4 = [
        Vector2::new(413.0, 177.0), Vector2::new(448.0, 159.0), Vector2::new(502.0, 88.0),
        Vector2::new(553.0, 53.0), Vector2::new(535.0, 36.0), Vector2::new(676.0, 37.0),
        Vector2::new(660.0, 52.0), Vector2::new(750.0, 145.0), Vector2::new(761.0, 179.0),
        Vector2::new(672.0, 192.0), Vector2::new(659.0, 214.0), Vector2::new(615.0, 214.0),
        Vector2::new(632.0, 230.0), Vector2::new(580.0, 230.0), Vector2::new(597.0, 215.0),
        Vector2::new(552.0, 214.0), Vector2::new(517.0, 144.0), Vector2::new(466.0, 180.0),
    ];

    // Hole inside poly4
    let poly5 = [
        Vector2::new(682.0, 175.0), Vector2::new(708.0, 120.0), Vector2::new(735.0, 148.0),
        Vector2::new(739.0, 170.0),
    ];

    // Fill colors
    let red = Color::new(200, 30, 30, 255);
    let green = Color::new(30, 200, 30, 255);
    let blue = Color::new(30, 120, 200, 255);
    let yellow = Color::new(220, 200, 30, 255);

    // Draw filled polygons (notice poly5 is a hole inside poly4)
    fill_polygon(&mut framebuffer, &poly4, yellow);
    // punch hole by filling it with background color
    fill_polygon(&mut framebuffer, &poly5, Color::BLACK);

    fill_polygon(&mut framebuffer, &poly1, red);
    fill_polygon(&mut framebuffer, &poly2, green);
    fill_polygon(&mut framebuffer, &poly3, blue);

    // Draw outlines
    draw_poligon(&mut framebuffer, &poly1);
    draw_poligon(&mut framebuffer, &poly2);
    draw_poligon(&mut framebuffer, &poly3);
    draw_poligon(&mut framebuffer, &poly4);
    draw_poligon(&mut framebuffer, &poly5);

    let output_file_name = "out.png";
    framebuffer.export_image(output_file_name);

    println!("Image saved successfully as '{}'!", output_file_name);
}
