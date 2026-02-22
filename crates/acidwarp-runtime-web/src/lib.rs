use acidwarp_core::{Engine, EngineConfig, ParityMode, SeedMode, HEIGHT, WIDTH};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct WebEngine {
    inner: Engine,
    rgba: Vec<u8>,
}

#[wasm_bindgen]
impl WebEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(seed: Option<u32>) -> Self {
        let cfg = EngineConfig {
            seed_mode: seed.map(SeedMode::Fixed).unwrap_or(SeedMode::TimeSeed),
            parity_mode: ParityMode::Strict,
            strict_parity: true,
            ..EngineConfig::default()
        };

        Self {
            inner: Engine::new(cfg),
            rgba: vec![0; WIDTH * HEIGHT * 4],
        }
    }

    pub fn step_ticks(&mut self, ticks: u32) {
        self.inner.step_ticks(ticks);
    }

    pub fn render_rgba(&mut self) -> js_sys::Uint8Array {
        self.inner.render_rgba8888(&mut self.rgba);
        js_sys::Uint8Array::from(self.rgba.as_slice())
    }

    pub fn width(&self) -> u32 {
        WIDTH as u32
    }

    pub fn height(&self) -> u32 {
        HEIGHT as u32
    }
}