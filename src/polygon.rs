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

pub fn fill_polygon(framebuffer: &mut Framebuffer, points: &[Vector2], color: Color) {
    if points.len() < 3 {
        return;
    }

    // Convert to integer coordinates
    let verts: Vec<(i32, i32)> = points
        .iter()
        .map(|p| (p.x.round() as i32, p.y.round() as i32))
        .collect();

    let min_y = verts.iter().map(|(_, y)| *y).min().unwrap();
    let max_y = verts.iter().map(|(_, y)| *y).max().unwrap();

    for y in min_y..=max_y {
        let mut intersections: Vec<f32> = Vec::new();

        for i in 0..verts.len() {
            let (x0, y0) = verts[i];
            let (x1, y1) = verts[(i + 1) % verts.len()];

            if y0 == y1 {
                // horizontal edge - skip
                continue;
            }

            // Check if scanline intersects the edge (inclusive of lower endpoint, exclusive of upper)
            let (y_min, y_max) = if y0 < y1 { (y0, y1) } else { (y1, y0) };
            if y < y_min || y >= y_max {
                continue;
            }

            // compute intersection x coordinate
            let x = x0 as f32 + (y as f32 - y0 as f32) * (x1 as f32 - x0 as f32) / (y1 as f32 - y0 as f32);
            intersections.push(x);
        }

        intersections.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let mut i = 0;
        while i + 1 < intersections.len() {
            let x_start = intersections[i].ceil() as i32;
            let x_end = intersections[i + 1].floor() as i32;

            for x in x_start..=x_end {
                framebuffer.set_pixel(x, y, color);
            }

            i += 2;
        }
    }
}