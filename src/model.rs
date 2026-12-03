use crate::config::Config;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

#[derive(Clone)]
pub(crate) struct Particle {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) vx: f32,
    pub(crate) vy: f32,
    pub(crate) kind: usize,
}

#[derive(Default)]
pub(crate) struct Input {
    pub(crate) mouse: Option<(f32, f32)>,
    pub(crate) left: bool,
    pub(crate) right: bool,
}

#[derive(Clone)]
pub(crate) struct World {
    pub(crate) particles: Vec<Particle>,
    pub(crate) config: Config,
}

fn wrap_delta(mut diff: f32, lap: f32) -> f32 {
    diff = diff.rem_euclid(lap);
    if diff > lap / 2.0 { diff - lap } else { diff }
}

impl World {
    pub(crate) fn new(config: Config) -> Self {
        let mut rng = StdRng::seed_from_u64(config.seed);
        let mut particles = Vec::new();

        for i in 0..config.count {
            particles.push(Particle {
                x: rng.random_range(0.0..config.width as f32),
                y: rng.random_range(0.0..config.height as f32),
                vx: rng.random_range(-1.0..1.0),
                vy: rng.random_range(-1.0..1.0),
                kind: i % config.colors.len(),
            });
        }

        Self { particles, config }
    }

    pub(crate) fn step(&self, input: &Input) -> Self {
        let mut next = self.clone();

        let width = next.config.width;
        let height = next.config.height;
        let r_max = next.config.r_max;
        let force = next.config.force;
        let friction = next.config.friction;
        let rules = next.config.rules;
        let mouse_radius = next.config.mouse_radius;
        let mouse_force = next.config.mouse_force;

        let len = next.particles.len();
        for i in 0..len {
            for j in 0..len {
                if i != j {
                    let dx = wrap_delta(next.particles[j].x - next.particles[i].x, width as f32);
                    let dy = wrap_delta(next.particles[j].y - next.particles[i].y, height as f32);
                    let square_r = dx * dx + dy * dy;
                    if square_r > 0.0 && square_r < r_max * r_max {
                        let r = square_r.sqrt().max(1.0);
                        let f = rules[next.particles[i].kind][next.particles[j].kind]
                            * (1.0 - r / r_max)
                            / r;
                        next.particles[i].vx += dx * f * force;
                        next.particles[i].vy += dy * f * force;
                    }
                }
            }
        }

        for p in &mut next.particles {
            p.vx *= friction;
            p.vy *= friction;
            p.x = (p.x + p.vx).rem_euclid(width as f32);
            p.y = (p.y + p.vy).rem_euclid(height as f32);
        }

        if let Some((mx, my)) = input.mouse {
            let sign = if input.left {
                1.0
            } else if input.right {
                -1.0
            } else {
                0.0
            };

            if sign != 0.0 {
                for p in &mut next.particles {
                    let dx = mx - p.x;
                    let dy = my - p.y;
                    let square_r = dx * dx + dy * dy;

                    if square_r > 0.0 && square_r <= mouse_radius * mouse_radius {
                        let r = square_r.sqrt().max(1.0);
                        let f = (1.0 - r / mouse_radius) / r * mouse_force;
                        p.vx += dx * f * sign;
                        p.vy += dy * f * sign;
                    }
                }
            }
        }

        next
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_and_keeps_old_state() {
        let cfg = Config {
            count: 1,
            width: 100,
            height: 100,
            ..Config::default()
        };

        let mut world = World::new(cfg);
        world.particles[0].x = 99.0;
        world.particles[0].vx = 10.0;

        let next = world.step(&Input::default());

        assert!((0.0..100.0).contains(&next.particles[0].x));
        assert_eq!(world.particles[0].x, 99.0);
    }
}
