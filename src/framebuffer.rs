use raylib::prelude::*;

pub struct Framebuffer {
    pub image: Image,
}

impl Framebuffer {
    pub fn new(image: Image) -> Self {
        Self { image }
    }

    pub fn set_pixel(&mut self, x: i32, y: i32, color: Color) {
        self.image.draw_pixel(x, y, color);
    }

    pub fn export_image(&self, path: &str) {
        self.image.export_image(path);
    }
}