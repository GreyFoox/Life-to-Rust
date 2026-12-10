#[derive(Clone)]
pub(crate) struct Config {
    pub(crate) count: usize,
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) particle_size: usize,
    pub(crate) seed: u64,
    pub(crate) r_max: f32,
    pub(crate) force: f32,
    pub(crate) friction: f32,
    pub(crate) mouse_radius: f32,
    pub(crate) mouse_force: f32,
    pub(crate) colors: [u32; 6],
    pub(crate) rules: [[f32; 6]; 6],
}

impl Default for Config {
    fn default() -> Self {
        Self {
            count: 2000,
            width: 900,
            height: 600,
            particle_size: 4,
            seed: 0x1234_5678,
            r_max: 80.0,
            force: 0.08,
            friction: 0.98,
            mouse_radius: 150.0,
            mouse_force: 5.5,

            colors: [
                0xF87171, // red
                0xFBBF24, // amber
                0x34D399, // emerald
                0x38BDF8, // sky
                0xA78BFA, // violet
                0xF472B6, // pink
            ],

            rules: [
                [0.8, 0.8, 0.5, 0.5, -0.3, -0.3],
                [0.8, 0.8, 0.5, 0.5, -0.3, -0.3],
                [-0.3, -0.3, 0.8, 0.8, 0.5, 0.5],
                [-0.3, -0.3, 0.8, 0.8, 0.5, 0.5],
                [0.5, 0.5, -0.3, -0.3, 0.8, 0.8],
                [0.5, 0.5, -0.3, -0.3, 0.8, 0.8],
            ],
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Param {
    Force,
    Friction,
    RMax,
    MouseForce,
}

impl Param {
    pub(crate) fn range(&self) -> (f32, f32) {
        match self {
            Self::Force => (0.0, 0.3),
            Self::Friction => (0.8, 1.0),
            Self::RMax => (20.0, 200.0),
            Self::MouseForce => (0.0, 20.0),
        }
    }

    pub(crate) fn get(&self, config: &Config) -> f32 {
        match self {
            Self::Force => config.force,
            Self::Friction => config.friction,
            Self::RMax => config.r_max,
            Param::MouseForce => config.mouse_force,
        }
    }

    pub(crate) fn set(&self, config: &mut Config, t: f32) {
        let (min, max) = self.range();
        let v = min + t * (max - min);
        match self {
            Self::Force => config.force = v,
            Self::Friction => config.friction = v,
            Self::RMax => config.r_max = v,
            Self::MouseForce => config.mouse_force = v,
        }
    }
}

pub(crate) struct Slider {
    pub(crate) param: Param,
    pub(crate) x: usize,
    pub(crate) y: usize,
    pub(crate) w: usize,
    pub(crate) h: usize,
}

pub(crate) fn sliders(config: &Config) -> Vec<Slider> {
    let x0 = config.width - 150 + 8;

    let params = vec![
        Param::Force,
        Param::Friction,
        Param::RMax,
        Param::MouseForce,
    ];

    let mut res = Vec::new();
    for (i, param) in params.into_iter().enumerate() {
        res.push(Slider {
            param,
            x: x0,
            y: 40 + i * 70,
            w: 134,
            h: 16,
        });
    }
    res
}
