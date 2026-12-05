use minifb::{Key, MouseButton, MouseMode, Window, WindowOptions};

use crate::config::Config;
use crate::model::{Input, World};
use crate::view::draw_world;

pub(crate) struct App {
    window: Window,
    buffer: Vec<u32>,
    world: World,
}

impl App {
    pub(crate) fn new(config: Config) -> Result<Self, minifb::Error> {
        let (width, height) = (config.width, config.height);
        let buffer = vec![0u32; width * height];
        let world = World::new(config);
        println!("particles: {}", world.particles.len());
        let window = Window::new("Particle Life", width, height, WindowOptions::default())?;

        Ok(Self {
            window,
            buffer,
            world,
        })
    }

    pub(crate) fn run(&mut self) {
        self.window.set_target_fps(60);

        while self.window.is_open() && !self.window.is_key_down(Key::Escape) {
            let input = self.read_input();

            self.world = self.world.step(&input);
            draw_world(&mut self.buffer, &self.world, &input);

            self.window
                .update_with_buffer(
                    &self.buffer,
                    self.world.config.width,
                    self.world.config.height,
                )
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
