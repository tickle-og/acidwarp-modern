mod bitmap;
mod compat_rng;
mod engine;
mod formulas;
mod lut;
mod palette;
mod text;

pub use engine::{BackgroundProcess, Engine, EngineConfig, ParityMode, SeedMode, StepReport};
pub use text::{command_summary_text, help_text, warper_text};

pub const WIDTH: usize = 320;
pub const HEIGHT: usize = 200;
pub const FRAME_PIXELS: usize = WIDTH * HEIGHT;
pub const PALETTE_SIZE: usize = 256 * 3;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FrameDump {
    pub frame_index: u64,
    pub palette: Vec<u8>,
    pub pixels: Vec<u8>,
    pub crc32: u32,
}

impl FrameDump {
    pub fn from_engine(engine: &Engine) -> Self {
        let mut hasher = crc32fast::Hasher::new();
        hasher.update(engine.palette_rgb6());
        hasher.update(engine.render_indexed_frame());
        let crc32 = hasher.finalize();

        Self {
            frame_index: engine.frame_index(),
            palette: engine.palette_rgb6().to_vec(),
            pixels: engine.render_indexed_frame().to_vec(),
            crc32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lut::{lut_angle, lut_dist, lut_sin};

    #[test]
    fn lut_basics_are_stable() {
        assert_eq!(lut_sin(0), 0);
        assert_eq!(lut_sin(64), 511);
        assert_eq!(lut_dist(3, 4), 5);
        assert_eq!(lut_angle(1, 0), 0);
    }

    #[test]
    fn deterministic_fixed_seed_output() {
        let mut a = Engine::new(EngineConfig {
            seed_mode: SeedMode::Fixed(123),
            ..EngineConfig::default()
        });
        let mut b = Engine::new(EngineConfig {
            seed_mode: SeedMode::Fixed(123),
            ..EngineConfig::default()
        });
        a.step_ticks(400);
        b.step_ticks(400);
        assert_eq!(a.render_indexed_frame(), b.render_indexed_frame());
        assert_eq!(a.palette_rgb6(), b.palette_rgb6());
    }
}
