use crate::config::{Config, Param, Slider, sliders};
use crate::model::{Input, Particle, World};

pub(crate) fn draw_world(buffer: &mut [u32], world: &World, input: &Input, config: &Config) {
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

    let bars = sliders(config);
    draw_panel(buffer, config, &bars);
}

pub(crate) fn draw_panel(buffer: &mut [u32], config: &Config, bars: &[Slider]) {
    fill_rect(
        buffer,
        config.width - 150,
        0,
        150,
        config.height,
        0x181820,
        config.width,
    );

    for bar in bars {
        let (min, max) = bar.param.range();
        let t = (bar.param.get(config) - min) / (max - min);

        fill_rect(buffer, bar.x, bar.y, bar.w, bar.h, 0x303040, config.width);

        let w = (t * bar.w as f32) as usize;
        fill_rect(buffer, bar.x, bar.y, w, bar.h, 0x7C9CFF, config.width);

        let hx = bar.x + w.saturating_sub(2);
        fill_rect(buffer, hx, bar.y, 4, bar.h, 0xFFFFFF, config.width);

        let label = match bar.param {
            Param::Force => "FORCE",
            Param::Friction => "FRICTION",
            Param::RMax => "R_MAX",
            Param::MouseForce => "MOUSE",
        };
        let text = format!("{} {:.2}", label, bar.param.get(config));
        draw_text(buffer, bar.x, bar.y - 12, &text, 0xFFFFFF, config);
    }
}

const DIGITS: [[u8; 5]; 10] = [
    [0b111, 0b101, 0b101, 0b101, 0b111],
    [0b010, 0b110, 0b010, 0b010, 0b111],
    [0b111, 0b001, 0b111, 0b100, 0b111],
    [0b111, 0b001, 0b111, 0b001, 0b111],
    [0b101, 0b101, 0b111, 0b001, 0b001],
    [0b111, 0b100, 0b111, 0b001, 0b111],
    [0b111, 0b100, 0b111, 0b101, 0b111],
    [0b111, 0b001, 0b010, 0b010, 0b010],
    [0b111, 0b101, 0b111, 0b101, 0b111],
    [0b111, 0b101, 0b111, 0b001, 0b111],
];

fn glyph(ch: char) -> Option<[u8; 5]> {
    let g = match ch {
        '0'..='9' => return Some(DIGITS[(ch as u8 - b'0') as usize]),
        '.' => [0b000, 0b000, 0b000, 0b000, 0b010],
        '_' => [0b000, 0b000, 0b000, 0b000, 0b111],
        ' ' => [0b000; 5],
        'A' => [0b111, 0b101, 0b111, 0b101, 0b101],
        'C' => [0b111, 0b100, 0b100, 0b100, 0b111],
        'E' => [0b111, 0b100, 0b111, 0b100, 0b111],
        'F' => [0b111, 0b100, 0b111, 0b100, 0b100],
        'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        'M' => [0b101, 0b111, 0b111, 0b101, 0b101],
        'N' => [0b101, 0b111, 0b101, 0b101, 0b101],
        'O' => [0b111, 0b101, 0b101, 0b101, 0b111],
        'R' => [0b111, 0b101, 0b111, 0b110, 0b101],
        'S' => [0b111, 0b100, 0b111, 0b001, 0b111],
        'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
        'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
        'X' => [0b101, 0b101, 0b010, 0b101, 0b101],
        _ => return None,
    };
    Some(g)
}

fn draw_text(buffer: &mut [u32], x: usize, y: usize, text: &str, color: u32, config: &Config) {
    let mut cx = x;
    for ch in text.chars() {
        if let Some(rows) = glyph(ch) {
            for (ry, bits) in rows.iter().enumerate() {
                for col in 0..3 {
                    if bits & (1 << (2 - col)) == 0 {
                        continue;
                    }
                    for dy in 0..2 {
                        for dx in 0..2 {
                            let px = cx + col * 2 + dx;
                            let py = y + ry * 2 + dy;
                            if px < config.width && py < config.height {
                                set_pixel(buffer, px, py, color, config.width);
                            }
                        }
                    }
                }
            }
        }
        cx += 8;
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

fn set_pixel(buffer: &mut [u32], x: usize, y: usize, color: u32, width: usize) {
    let i = y * width + x;
    buffer[i] = color;
}

fn fill_rect(buffer: &mut [u32], x: usize, y: usize, w: usize, h: usize, color: u32, width: usize) {
    let x1 = (x + w).min(width);
    let height = buffer.len() / width;
    let y1 = (y + h).min(height);
    for y in y..y1 {
        for x in x..x1 {
            set_pixel(buffer, x, y, color, width);
        }
    }
}
