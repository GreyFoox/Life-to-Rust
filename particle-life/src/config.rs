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
