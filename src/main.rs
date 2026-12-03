use minifb::{Key, Window, WindowOptions};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

const COUNT: usize = 2000;
const WIDTH: usize = 900;
const HEIGHT: usize = 600;
const PARTICLE_SIZE: usize = 4;
const SEED: u64 = 0x1234_5678;
const RMAX: f32 = 80.0;
const FORCE: f32 = 0.08;
const FRICTION: f32 = 0.98;
const MOUSE_RADIUS: f32 = 150.0;
const MOUSE_FORCE: f32 = 5.5;

const COLORS: [u32; 6] = [
    0xF87171, // red
    0xFBBF24, // amber
    0x34D399, // emerald
    0x38BDF8, // sky
    0xA78BFA, // violet
    0xF472B6, // pink
];

const RULES: [[f32; 6]; 6] = [
    [0.8, 0.8, 0.5, 0.5, -0.3, -0.3],
    [0.8, 0.8, 0.5, 0.5, -0.3, -0.3],
    [-0.3, -0.3, 0.8, 0.8, 0.5, 0.5],
    [-0.3, -0.3, 0.8, 0.8, 0.5, 0.5],
    [0.5, 0.5, -0.3, -0.3, 0.8, 0.8],
    [0.5, 0.5, -0.3, -0.3, 0.8, 0.8],
];

struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    kind: usize,
}

fn add_pixel(buffer: &mut [u32], x: i32, y: i32, color: u32) {
    let dst = buffer[(y as usize) * WIDTH + (x as usize)];
    let src = color;

    let r = (((dst >> 16) & 0xFF) + ((src >> 16) & 0xFF)).min(255);
    let g = (((dst >> 8) & 0xFF) + ((src >> 8) & 0xFF)).min(255);
    let b = ((dst & 0xFF) + (src & 0xFF)).min(255);
    buffer[(y as usize) * WIDTH + (x as usize)] = (r << 16) | (g << 8) | b;
}

fn draw_glow(buffer: &mut [u32], p: &Particle) {
    let cx = p.x as i32;
    let cy = p.y as i32;
    for dy in -3..=3 {
        for dx in -3..=3 {
            let x = cx + dx;
            let y = cy + dy;
            if x >= 0 && y >= 0 {
                if (x as usize) < WIDTH && (y as usize) < HEIGHT {
                    let color = COLORS[p.kind];
                    let r = ((color >> 16) & 0xFF) / 4;
                    let g = ((color >> 8) & 0xFF) / 4;
                    let b = (color & 0xFF) / 4;
                    let new_color = (r << 16) | (g << 8) | b;
                    add_pixel(buffer, x, y, new_color);
                }
            }
        }
    }
}

fn draw_particle(buffer: &mut [u32], p: &Particle) {
    let px = p.x as usize;
    let py = p.y as usize;

    for dy in 0..PARTICLE_SIZE {
        for dx in 0..PARTICLE_SIZE {
            let x = px + dx;
            let y = py + dy;
            if x < WIDTH && y < HEIGHT {
                add_pixel(buffer, x as i32, y as i32, COLORS[p.kind]);
            }
        }
    }
}

fn wrap_delta(mut diff: f32, lap: f32) -> f32 {
    diff = diff.rem_euclid(lap);
    if diff > lap / 2.0 { diff - lap } else { diff }
}

fn main() {
    let mut rng = StdRng::seed_from_u64(SEED);
    let mut particles = Vec::new();

    for i in 0..COUNT {
        particles.push(Particle {
            x: rng.random_range(0.0..WIDTH as f32),
            y: rng.random_range(0.0..HEIGHT as f32),
            vx: rng.random_range(-1.0..1.0),
            vy: rng.random_range(-1.0..1.0),
            kind: i % COLORS.len(),
        });
    }

    println!("particles: {}", particles.len());

    let mut window = match Window::new("Particle Life", WIDTH, HEIGHT, WindowOptions::default()) {
        Ok(win) => win,
        Err(err) => {
            println!("{}", err);
            return;
        }
    };

    window.set_target_fps(60);
    let mut buffer = vec![0u32; WIDTH * HEIGHT];

    while window.is_open() && !window.is_key_down(Key::Escape) {
        //buffer.fill(0x101018);
        for b in &mut buffer {
            *b = (*b >> 1) & 0x7F7F7F;
        }
        let len = particles.len();
        for i in 0..len {
            for j in 0..len {
                if i != j {
                    let dx = wrap_delta(particles[j].x - particles[i].x, WIDTH as f32);
                    let dy = wrap_delta(particles[j].y - particles[i].y, HEIGHT as f32);
                    let square_r = dx * dx + dy * dy;
                    if square_r > 0.0 && square_r < RMAX * RMAX {
                        let r = square_r.sqrt().max(1.0);
                        let f = RULES[particles[i].kind][particles[j].kind] * (1.0 - r / RMAX) / r;
                        particles[i].vx += dx * f * FORCE;
                        particles[i].vy += dy * f * FORCE;
                    }
                }
            }
        }

        for p in &mut particles {
            p.vx *= FRICTION;
            p.vy *= FRICTION;
            p.x = (p.x + p.vx).rem_euclid(WIDTH as f32);
            p.y = (p.y + p.vy).rem_euclid(HEIGHT as f32);
        }

        for p in &particles {
            draw_glow(&mut buffer, p);
            draw_particle(&mut buffer, p);
        }

        let mouse = window.get_mouse_pos(minifb::MouseMode::Clamp);

        if let Some((mouse_x, mouse_y)) = mouse {
            let (mx, my) = (mouse_x as usize, mouse_y as usize);

            for dy in 0..3 {
                for dx in 0..3 {
                    let x = mx + dx;
                    let y = my + dy;
                    if x < WIDTH && y < HEIGHT {
                        buffer[y * WIDTH + x] = 0xFFFFFF;
                    }
                }
            }
        }

        let left = window.get_mouse_down(minifb::MouseButton::Left);
        let right = window.get_mouse_down(minifb::MouseButton::Right);

        if let Some((mx, my)) = mouse {
            let sign = if left {
                1.0
            } else if right {
                -1.0
            } else {
                0.0
            };

            if sign != 0.0 {
                for p in &mut particles {
                    let dx = mx - p.x;
                    let dy = my - p.y;
                    let square_r = dx * dx + dy * dy;

                    if square_r > 0.0 && square_r <= MOUSE_RADIUS * MOUSE_RADIUS {
                        let r = square_r.sqrt().max(1.0);
                        let f = (1.0 - r / MOUSE_RADIUS) / r * MOUSE_FORCE;
                        p.vx += dx * f * sign;
                        p.vy += dy * f * sign;
                    }
                }
            }
        }

        window
            .update_with_buffer(&buffer, WIDTH, HEIGHT)
            .expect("failed to update window");
    }
}
