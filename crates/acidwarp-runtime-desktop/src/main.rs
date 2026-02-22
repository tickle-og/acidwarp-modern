#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(feature = "sdl")]
use std::time::{Duration, Instant};

use acidwarp_core::{command_summary_text, help_text, warper_text, EngineConfig, ParityMode, SeedMode};
use anyhow::{anyhow, Result};
use clap::Parser;
#[cfg(feature = "sdl")]
use acidwarp_core::{Engine, HEIGHT, WIDTH};
#[cfg(feature = "sdl")]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(all(feature = "sdl", target_os = "windows"))]
use windows_sys::Win32::System::Console::{
    SetConsoleCtrlHandler, CTRL_BREAK_EVENT, CTRL_C_EVENT, CTRL_CLOSE_EVENT,
};
#[cfg(all(feature = "sdl", target_os = "windows"))]
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CANCEL, VK_PAUSE};

#[cfg(feature = "sdl")]
static TERMINATE_REQUESTED: AtomicBool = AtomicBool::new(false);

#[cfg(all(feature = "sdl", target_os = "windows"))]
unsafe extern "system" fn console_ctrl_handler(ctrl_type: u32) -> i32 {
    match ctrl_type {
        CTRL_C_EVENT | CTRL_BREAK_EVENT | CTRL_CLOSE_EVENT => {
            TERMINATE_REQUESTED.store(true, Ordering::SeqCst);
            1
        }
        _ => 0,
    }
}

#[cfg(feature = "sdl")]
fn install_termination_handlers() {
    #[cfg(target_os = "windows")]
    unsafe {
        let _ = SetConsoleCtrlHandler(Some(console_ctrl_handler), 1);
    }

    let _ = ctrlc::set_handler(move || {
        TERMINATE_REQUESTED.store(true, Ordering::SeqCst);
    });
}

#[cfg(all(feature = "sdl", target_os = "windows"))]
fn windows_break_or_pause_pressed() -> bool {
    unsafe {
        // VK_CANCEL maps to Ctrl+Break, VK_PAUSE maps to Pause/Break key.
        let cancel_down = (GetAsyncKeyState(VK_CANCEL as i32) as u16 & 0x8000) != 0;
        let pause_down = (GetAsyncKeyState(VK_PAUSE as i32) as u16 & 0x8000) != 0;
        cancel_down || pause_down
    }
}

#[cfg(not(all(feature = "sdl", target_os = "windows")))]
fn windows_break_or_pause_pressed() -> bool {
    false
}

#[derive(Debug, Parser)]
#[command(author, version, about = "Acid Warp modern desktop runtime")]
struct Args {
    #[arg(long)]
    seed: Option<u32>,
    #[arg(long, default_value_t = 3)]
    scale: u32,
    #[arg(long, default_value_t = 60)]
    fps_cap: u32,
    #[arg(long, default_value = "strict")]
    parity_mode: String,
    #[arg(trailing_var_arg = true)]
    legacy: Vec<String>,
}

#[derive(Debug, Default)]
struct LegacyOptions {
    delay_seconds: i32,
    palette_override: Option<i32>,
    function_override: Option<i32>,
    print_help: bool,
    print_warper: bool,
}

fn parse_legacy_args(items: &[String]) -> LegacyOptions {
    let mut out = LegacyOptions {
        delay_seconds: 20,
        ..Default::default()
    };

    for s in items {
        if s == "?" {
            out.print_help = true;
            continue;
        }
        let Some(first) = s.chars().next() else {
            continue;
        };
        let rest = &s[1..];
        match first.to_ascii_lowercase() {
            'd' => {
                out.delay_seconds = rest.parse::<i32>().unwrap_or(20).abs();
            }
            'p' => {
                let p = rest.parse::<i32>().unwrap_or(-1);
                if (0..=8).contains(&p) {
                    out.palette_override = Some(p);
                }
            }
            'f' => {
                out.function_override = rest.parse::<i32>().ok();
            }
            'w' => {
                out.print_warper = true;
            }
            _ => {
                out.print_help = true;
            }
        }
    }

    out
}

fn main() -> Result<()> {
    #[cfg(not(feature = "sdl"))]
    {
        eprintln!("acidwarp-runtime-desktop built without `sdl` feature.");
        eprintln!("Run with: cargo run -p acidwarp-runtime-desktop --features sdl -- --seed 123 --scale 3");
        return Ok(());
    }

    #[cfg(feature = "sdl")]
    {
    let args = Args::parse();
    let legacy = parse_legacy_args(&args.legacy);

    if legacy.print_help {
        print!("{}", help_text());
        print!("{}", command_summary_text());
        return Ok(());
    }

    if legacy.print_warper {
        print!("{}", warper_text());
        return Ok(());
    }

    let parity_mode = match args.parity_mode.to_ascii_lowercase().as_str() {
        "visual" => ParityMode::Visual,
        _ => ParityMode::Strict,
    };

    let cfg = EngineConfig {
        delay_seconds: legacy.delay_seconds,
        palette_override: legacy.palette_override,
        function_override: legacy.function_override,
        seed_mode: args.seed.map(SeedMode::Fixed).unwrap_or(SeedMode::TimeSeed),
        strict_parity: matches!(parity_mode, ParityMode::Strict),
        parity_mode,
    };

    let mut engine = Engine::new(cfg);
    install_termination_handlers();

    let sdl = sdl2::init().map_err(|e| anyhow!(e))?;
    let video = sdl.video().map_err(|e| anyhow!(e))?;

    let window = video
        .window("acidwarp-modern", (WIDTH as u32) * args.scale, (HEIGHT as u32) * args.scale)
        .position_centered()
        .opengl()
        .build()?;

    let mut canvas = window.into_canvas().accelerated().present_vsync().build()?;
    let creator = canvas.texture_creator();
    let mut texture = creator.create_texture_streaming(
        sdl2::pixels::PixelFormatEnum::RGBA8888,
        WIDTH as u32,
        HEIGHT as u32,
    )?;

    let mut event_pump = sdl.event_pump().map_err(|e| anyhow!(e))?;
    let mut rgba = vec![0u8; WIDTH * HEIGHT * 4];

    let tick_dt = Duration::from_secs_f64(1.0 / 18.0);
    let mut acc = Duration::ZERO;
    let mut last = Instant::now();

    let frame_cap = Duration::from_secs_f64(1.0 / (args.fps_cap.max(1) as f64));
    let mut last_present = Instant::now();

    'mainloop: loop {
        if TERMINATE_REQUESTED.load(Ordering::SeqCst) || windows_break_or_pause_pressed() {
            break 'mainloop;
        }

        for ev in event_pump.poll_iter() {
            match ev {
                sdl2::event::Event::Quit { .. } => break 'mainloop,
                sdl2::event::Event::KeyDown {
                    keycode: Some(sdl2::keyboard::Keycode::Escape),
                    ..
                } => break 'mainloop,
                sdl2::event::Event::KeyDown {
                    keycode: Some(sdl2::keyboard::Keycode::Pause),
                    keymod,
                    ..
                } if keymod.intersects(
                    sdl2::keyboard::Mod::LCTRLMOD | sdl2::keyboard::Mod::RCTRLMOD,
                ) || keymod == sdl2::keyboard::Mod::NOMOD =>
                {
                    break 'mainloop
                }
                _ => {}
            }
        }

        let now = Instant::now();
        let dt = now.saturating_duration_since(last);
        last = now;
        acc += dt;

        while acc >= tick_dt {
            engine.step_ticks(1);
            acc -= tick_dt;
        }

        if now.saturating_duration_since(last_present) >= frame_cap {
            last_present = now;
            engine.render_rgba8888(&mut rgba);
            texture.update(None, &rgba, WIDTH * 4)?;
            canvas.clear();
            canvas.copy(&texture, None, None).map_err(|e| anyhow!(e))?;
            canvas.present();
        }
    }

    Ok(())
    }
}
