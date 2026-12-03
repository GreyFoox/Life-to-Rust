use crate::config::Config;
use crate::model::{Input, Particle, World};

pub(crate) fn draw_world(buffer: &mut [u32], world: &World, input: &Input) {
    let config = &world.config;

    for px in buffer.iter_mut() {
        *px = (*px >> 1) & 0x7F7F7F;
    }

    for p in &world.particles {
        draw_glow(buffer, p, config);
        draw_particle(buffer, p, config);
    }

    if let Some((mx, my)) = input.mouse {
        draw_cursor(buffer, mx, my, config);
    }
}

fn draw_glow(buffer: &mut [u32], p: &Particle, config: &Config) {
    let (cx, cy) = (p.x as i32, p.y as i32);
    let (w, h) = (config.width as i32, config.height as i32);

    let x0 = (cx - 3).clamp(0, w - 1) as usize;
    let x1 = (cx + 3).clamp(0, w - 1) as usize;
    let y0 = (cy - 3).clamp(0, h - 1) as usize;
    let y1 = (cy + 3).clamp(0, h - 1) as usize;

    let color = config.colors[p.kind];
    let r = ((color >> 16) & 0xFF) / 4;
    let g = ((color >> 8) & 0xFF) / 4;
    let b = (color & 0xFF) / 4;
    let glow = (r << 16) | (g << 8) | b;

    for y in y0..=y1 {
        for x in x0..=x1 {
            add_pixel(buffer, x, y, glow, config.width);
        }
    }
}

fn draw_particle(buffer: &mut [u32], p: &Particle, config: &Config) {
    let (cx, cy) = (p.x as i32, p.y as i32);
    let (w, h) = (config.width as i32, config.height as i32);
    let size = config.particle_size as i32;

    let x0 = cx.clamp(0, w - 1) as usize;
    let x1 = (cx + size - 1).clamp(0, w - 1) as usize;
    let y0 = cy.clamp(0, h - 1) as usize;
    let y1 = (cy + size - 1).clamp(0, h - 1) as usize;

    let color = config.colors[p.kind];

    for y in y0..=y1 {
        for x in x0..=x1 {
            add_pixel(buffer, x, y, color, config.width);
        }
    }
}

fn draw_cursor(buffer: &mut [u32], mx: f32, my: f32, config: &Config) {
    let (cx, cy) = (mx as i32, my as i32);
    let (w, h) = (config.width as i32, config.height as i32);

    let x0 = cx.clamp(0, w - 1) as usize;
    let x1 = (cx + 2).clamp(0, w - 1) as usize;
    let y0 = cy.clamp(0, h - 1) as usize;
    let y1 = (cy + 2).clamp(0, h - 1) as usize;

    for y in y0..=y1 {
        for x in x0..=x1 {
            add_pixel(buffer, x, y, 0xFFFFFF, config.width);
        }
    }
}

fn add_pixel(buffer: &mut [u32], x: usize, y: usize, color: u32, width: usize) {
    let i = y * width + x;
    let dst = buffer[i];
    let src = color;

    let r = (((dst >> 16) & 0xFF) + ((src >> 16) & 0xFF)).min(255);
    let g = (((dst >> 8) & 0xFF) + ((src >> 8) & 0xFF)).min(255);
    let b = ((dst & 0xFF) + (src & 0xFF)).min(255);
    buffer[i] = (r << 16) | (g << 8) | b;
}
