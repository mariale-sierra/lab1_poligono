use raylib::prelude::*;

use crate::framebuffer::Framebuffer;
use crate::line::line;

pub fn draw_poligon(framebuffer: &mut Framebuffer, points: &[Vector2]) {
    if points.len() < 2 {
        return;
    }

    for pair in points.windows(2) {
        line(framebuffer, pair[0], pair[1]);
    }

    line(framebuffer, points[points.len() - 1], points[0]);
}