use crate::bitmap::write_title_bitmap;
use crate::compat_rng::{shuffled_list, MsvcRand};
use crate::formulas::generate_image;
use crate::palette::{
    fade_to_black, fade_to_target, fade_to_white, init_palette, maybe_invert_roll_direction,
    roll_rgb_palette, NUM_PALETTE_TYPES, RGBW_LIGHTNING_PAL,
};
use crate::{FRAME_PIXELS, HEIGHT, PALETTE_SIZE, WIDTH};

const NUM_IMAGE_FUNCTIONS: i32 = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParityMode {
    Strict,
    Visual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedMode {
    TimeSeed,
    Fixed(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackgroundProcess {
    None,
    Roll,
    RollAndFadeWhite,
    RollAndFadeBlack,
    RollAndFadeToTarget,
    RollAndFadeToRandomTarget,
}

#[derive(Debug, Clone, Copy)]
pub struct EngineConfig {
    pub delay_seconds: i32,
    pub palette_override: Option<i32>,
    pub function_override: Option<i32>,
    pub seed_mode: SeedMode,
    pub strict_parity: bool,
    pub parity_mode: ParityMode,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            delay_seconds: 20,
            palette_override: None,
            function_override: None,
            seed_mode: SeedMode::TimeSeed,
            strict_parity: true,
            parity_mode: ParityMode::Strict,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct StepReport {
    pub frame_advanced: bool,
    pub fade_completed: bool,
    pub tick_count: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    TitleDelay,
    FadeOut,
    FadeToTarget,
    Delay,
}

pub struct Engine {
    cfg: EngineConfig,
    rng: MsvcRand,
    framebuf: [u8; FRAME_PIXELS],
    staged: [u8; FRAME_PIXELS],
    main_palette: [u8; PALETTE_SIZE],
    target_palette: [u8; PALETTE_SIZE],
    process: BackgroundProcess,
    phase: Phase,
    fade_complete: bool,
    first_time: bool,
    delay_ticks: i32,
    frame_index: u64,
    red_back: bool,
    green_back: bool,
    blue_back: bool,
    image_func_list: Vec<i32>,
    image_func_list_index: usize,
}

impl Engine {
    pub fn new(config: EngineConfig) -> Self {
        let seed = match config.seed_mode {
            SeedMode::Fixed(s) => s,
            SeedMode::TimeSeed => {
                let t = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default();
                t.as_secs() as u32
            }
        };

        let mut rng = MsvcRand::new(seed);
        let mut framebuf = [0u8; FRAME_PIXELS];
        let mut main_palette = [0u8; PALETTE_SIZE];
        let mut target_palette = [0u8; PALETTE_SIZE];

        write_title_bitmap(&mut framebuf, WIDTH, HEIGHT, &mut rng);
        init_palette(&mut main_palette, RGBW_LIGHTNING_PAL);
        init_palette(&mut target_palette, RGBW_LIGHTNING_PAL);

        Self {
            cfg: config,
            rng,
            framebuf,
            staged: [0u8; FRAME_PIXELS],
            main_palette,
            target_palette,
            process: BackgroundProcess::Roll,
            phase: Phase::TitleDelay,
            fade_complete: false,
            first_time: true,
            delay_ticks: 10 * 18,
            frame_index: 0,
            red_back: false,
            green_back: false,
            blue_back: false,
            image_func_list: shuffled_list(&mut MsvcRand::new(seed.wrapping_add(1)), NUM_IMAGE_FUNCTIONS as usize),
            image_func_list_index: NUM_IMAGE_FUNCTIONS as usize,
        }
    }

    pub fn frame_index(&self) -> u64 {
        self.frame_index
    }

    pub fn step_ticks(&mut self, ticks: u32) -> StepReport {
        let mut report = StepReport {
            tick_count: ticks,
            ..Default::default()
        };

        for _ in 0..ticks {
            self.run_background_process();

            if self.delay_ticks > 0 {
                self.delay_ticks -= 1;
            }

            match self.phase {
                Phase::TitleDelay | Phase::Delay if self.delay_ticks <= 0 => {
                    self.prepare_next_image();
                    self.phase = Phase::FadeOut;
                }
                Phase::FadeOut if self.fade_complete => {
                    self.apply_staged_image();
                    report.fade_completed = true;

                    let palette_type = self
                        .cfg
                        .palette_override
                        .unwrap_or_else(|| self.rng.random_mod(NUM_PALETTE_TYPES + 1));

                    if palette_type == NUM_PALETTE_TYPES {
                        self.process = BackgroundProcess::RollAndFadeToRandomTarget;
                        self.phase = Phase::Delay;
                        self.delay_ticks = self.cfg.delay_seconds * 18;
                    } else {
                        init_palette(&mut self.target_palette, palette_type);
                        self.fade_complete = false;
                        self.process = BackgroundProcess::RollAndFadeToTarget;
                        self.phase = Phase::FadeToTarget;
                    }
                }
                Phase::FadeToTarget if self.fade_complete => {
                    self.process = BackgroundProcess::Roll;
                    self.phase = Phase::Delay;
                    self.delay_ticks = self.cfg.delay_seconds * 18;
                }
                _ => {}
            }
        }

        report.frame_advanced = self.phase == Phase::Delay;
        report
    }

    pub fn render_indexed_frame(&self) -> &[u8; FRAME_PIXELS] {
        &self.framebuf
    }

    pub fn palette_rgb6(&self) -> &[u8; PALETTE_SIZE] {
        &self.main_palette
    }

    pub fn render_rgba8888(&self, out: &mut [u8]) {
        for (i, p) in self.framebuf.iter().enumerate() {
            let pi = (*p as usize) * 3;
            let oi = i * 4;
            out[oi] = self.main_palette[pi].saturating_mul(4);
            out[oi + 1] = self.main_palette[pi + 1].saturating_mul(4);
            out[oi + 2] = self.main_palette[pi + 2].saturating_mul(4);
            out[oi + 3] = 255;
        }
    }

    fn prepare_next_image(&mut self) {
        let image_func = self
            .cfg
            .function_override
            .unwrap_or_else(|| self.next_image_func_from_shuffle());

        self.staged = [0u8; FRAME_PIXELS];
        generate_image(image_func, &mut self.staged, WIDTH, HEIGHT, 256, &mut self.rng);

        self.fade_complete = false;
        self.process = if self.first_time {
            BackgroundProcess::RollAndFadeBlack
        } else if self.rng.random_mod(2) == 0 {
            BackgroundProcess::RollAndFadeBlack
        } else {
            BackgroundProcess::RollAndFadeWhite
        };

        self.first_time = false;
    }

    fn apply_staged_image(&mut self) {
        self.framebuf.copy_from_slice(&self.staged);
        self.frame_index = self.frame_index.saturating_add(1);
    }

    fn next_image_func_from_shuffle(&mut self) -> i32 {
        self.image_func_list_index += 1;
        if self.image_func_list_index >= NUM_IMAGE_FUNCTIONS as usize {
            self.image_func_list_index = 0;
            self.image_func_list = shuffled_list(&mut self.rng, NUM_IMAGE_FUNCTIONS as usize);
        }
        self.image_func_list[self.image_func_list_index]
    }

    fn roll_main_palette(&mut self) {
        maybe_invert_roll_direction(
            &mut self.rng,
            &mut self.red_back,
            &mut self.green_back,
            &mut self.blue_back,
        );
        roll_rgb_palette(
            &mut self.main_palette,
            self.red_back,
            self.green_back,
            self.blue_back,
        );
    }

    fn run_background_process(&mut self) {
        match self.process {
            BackgroundProcess::None => {}
            BackgroundProcess::Roll => {
                self.roll_main_palette();
            }
            BackgroundProcess::RollAndFadeWhite => {
                if !self.fade_complete {
                    if fade_to_white(&mut self.main_palette) {
                        self.fade_complete = true;
                    }
                    self.roll_main_palette();
                }
            }
            BackgroundProcess::RollAndFadeBlack => {
                if !self.fade_complete {
                    if fade_to_black(&mut self.main_palette) {
                        self.fade_complete = true;
                    }
                    self.roll_main_palette();
                }
            }
            BackgroundProcess::RollAndFadeToTarget => {
                if !self.fade_complete {
                    if fade_to_target(&mut self.main_palette, &self.target_palette) {
                        self.fade_complete = true;
                    }
                    maybe_invert_roll_direction(
                        &mut self.rng,
                        &mut self.red_back,
                        &mut self.green_back,
                        &mut self.blue_back,
                    );
                    roll_rgb_palette(
                        &mut self.main_palette,
                        self.red_back,
                        self.green_back,
                        self.blue_back,
                    );
                    roll_rgb_palette(
                        &mut self.target_palette,
                        self.red_back,
                        self.green_back,
                        self.blue_back,
                    );
                } else {
                    self.roll_main_palette();
                }
            }
            BackgroundProcess::RollAndFadeToRandomTarget => {
                if fade_to_target(&mut self.main_palette, &self.target_palette) {
                    let n = self.rng.random_mod(NUM_PALETTE_TYPES);
                    init_palette(&mut self.target_palette, n);
                }
                maybe_invert_roll_direction(
                    &mut self.rng,
                    &mut self.red_back,
                    &mut self.green_back,
                    &mut self.blue_back,
                );
                roll_rgb_palette(
                    &mut self.main_palette,
                    self.red_back,
                    self.green_back,
                    self.blue_back,
                );
                roll_rgb_palette(
                    &mut self.target_palette,
                    self.red_back,
                    self.green_back,
                    self.blue_back,
                );
            }
        }
    }
}