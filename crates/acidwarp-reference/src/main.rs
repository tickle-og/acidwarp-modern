use std::fs;
use std::path::PathBuf;

use acidwarp_core::{Engine, EngineConfig, FrameDump, ParityMode, SeedMode};
use anyhow::Result;
use clap::Parser;

#[derive(Debug, Parser)]
#[command(author, version, about = "Reference frame dumper")]
struct Args {
    #[arg(long, default_value_t = 12345)]
    seed: u32,
    #[arg(long, default_value_t = 1200)]
    ticks: u32,
    #[arg(long, default_value_t = 5)]
    frames: u32,
    #[arg(long, default_value = "reference_out")]
    out_dir: PathBuf,
}

fn main() -> Result<()> {
    let args = Args::parse();
    fs::create_dir_all(&args.out_dir)?;

    let cfg = EngineConfig {
        seed_mode: SeedMode::Fixed(args.seed),
        parity_mode: ParityMode::Strict,
        strict_parity: true,
        ..EngineConfig::default()
    };
    let mut engine = Engine::new(cfg);

    for i in 0..args.frames {
        engine.step_ticks(args.ticks);
        let dump = FrameDump::from_engine(&engine);

        let json_path = args.out_dir.join(format!("frame_{i:04}.json"));
        fs::write(&json_path, serde_json::to_vec_pretty(&dump)?)?;

        let mut raw = Vec::with_capacity(768 + 64000 + 4);
        raw.extend_from_slice(&dump.palette);
        raw.extend_from_slice(&dump.pixels);
        raw.extend_from_slice(&dump.crc32.to_le_bytes());
        let bin_path = args.out_dir.join(format!("frame_{i:04}.bin"));
        fs::write(&bin_path, raw)?;
    }

    Ok(())
}