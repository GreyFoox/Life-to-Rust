use minifb::{Window, WindowOptions};

const WIDTH: usize = 900;
const HEIGHT: usize = 600;
const PARTICLE_SIZE: usize = 4;

fn draw_practicle(buffer: &mut [u32], par: &Particle) {
    let px = par.x as usize;
    let py = par.y as usize;

    for dx in 0..PARTICLE_SIZE {
        for dy in 0..PARTICLE_SIZE {
            let x = px + dx;
            let y = py + dy;
            if x < WIDTH && y < HEIGHT {
                buffer[y * WIDTH + x] = 0x7DF9FF;
            }
        }
    }
}
struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

fn main() {
    let mut window = match Window::new("Particle Life", WIDTH, HEIGHT, WindowOptions::default()) {
        Ok(win) => win,
        Err(err) => {
            println!("{}", err);
            return;
        }
    };

    window.set_target_fps(60);

    let mut buffer = vec![0u32; WIDTH * HEIGHT];
    let mut position = Particle {
        x: 450.0,
        y: 300.0,
        vx: 2.0,
        vy: 1.2,
    };
    while window.is_open() && !window.is_key_down(minifb::Key::Escape) {
        buffer.fill(0x101018);
        position.x = (position.x + position.vx).rem_euclid(WIDTH as f32);
        position.y = (position.y + position.vy).rem_euclid(HEIGHT as f32);
        draw_practicle(&mut buffer, &position);
        window
            .update_with_buffer(&buffer, WIDTH, HEIGHT)
            .expect("mot well");
    }

    println!("particle at {} {}", position.x, position.y);
    println!("{}", buffer.len());
}
