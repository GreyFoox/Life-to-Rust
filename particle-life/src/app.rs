use minifb::{Key, MouseButton, MouseMode, Window, WindowOptions};

use crate::config::{Config, Param, sliders};
use crate::model::{Input, World};
use crate::view::draw_world;

pub(crate) struct App {
    window: Window,
    buffer: Vec<u32>,
    world: World,
    config: Config,
    dragging: Option<Param>,
}

impl App {
    pub(crate) fn new(config: Config) -> Result<Self, minifb::Error> {
        let (width, height) = (config.width, config.height);
        let buffer = vec![0u32; width * height];
        let world = World::new(&config);
        println!("particles: {}", world.particles.len());
        let window = Window::new("Particle Life", width, height, WindowOptions::default())?;

        Ok(Self {
            window,
            buffer,
            world,
            config,
            dragging: None,
        })
    }

    pub(crate) fn run(&mut self) {
        self.window.set_target_fps(60);

        while self.window.is_open() && !self.window.is_key_down(Key::Escape) {
            let mut input = self.read_input();

            let bars = sliders(&self.config);
            if let Some((mx, my)) = input.mouse {
                let hit = bars.iter().find(|b| {
                    mx >= b.x as f32
                        && mx < (b.x + b.w) as f32
                        && my >= b.y as f32
                        && my < (b.y + b.h) as f32
                });

                if input.left && self.dragging.is_none() {
                    if let Some(bar) = hit {
                        self.dragging = Some(bar.param);
                        let t = ((mx - bar.x as f32) / (bar.w as f32 - 1.0)).clamp(0.0, 1.0);
                        bar.param.set(&mut self.config, t);
                    }
                }

                if input.left && self.dragging.is_some() {
                    if let Some(param) = self.dragging {
                        if let Some(bar) = bars.iter().find(|b| b.param == param) {
                            let t = ((mx - bar.x as f32) / (bar.w as f32 - 1.0)).clamp(0.0, 1.0);
                            bar.param.set(&mut self.config, t);
                        }
                    }
                }
            }

            if !input.left {
                self.dragging = None;
            }

            if self.dragging.is_some() {
                input.left = false;
            }

            self.world = self.world.step(&input, &self.config);
            draw_world(&mut self.buffer, &self.world, &input, &self.config);

            self.window
                .update_with_buffer(&self.buffer, self.config.width, self.config.height)
                .expect("failed to update window");
        }
    }

    fn read_input(&self) -> Input {
        Input {
            mouse: self.window.get_mouse_pos(MouseMode::Clamp),
            left: self.window.get_mouse_down(MouseButton::Left),
            right: self.window.get_mouse_down(MouseButton::Right),
        }
    }
}
