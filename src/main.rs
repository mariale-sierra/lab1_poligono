mod framebuffer;
mod line;
mod polygon;

use raylib::prelude::*;

use crate::framebuffer::Framebuffer;
use crate::polygon::draw_poligon;

fn main() {
    let image_width = 500;
    let image_height = 500;

    let image = Image::gen_image_color(image_width, image_height, Color::BLACK);
    let mut framebuffer = Framebuffer::new(image);

    let points = [
        Vector2::new(50.0, 50.0),
        Vector2::new(450.0, 80.0),
        Vector2::new(400.0, 400.0),
        Vector2::new(120.0, 450.0),
    ];

    draw_poligon(&mut framebuffer, &points);

    let output_file_name = "my_first_image.png";
    framebuffer.export_image(output_file_name);

    println!("Image saved successfully as '{}'!", output_file_name);
}
