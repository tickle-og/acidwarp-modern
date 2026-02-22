# acidwarp-modern

Modern clean-room reimplementation of Acid Warp, with a deterministic Rust core, an SDL2 desktop runtime, and a WASM web runtime scaffold.

## Screenshots

Screenshots stored in `docs/images` and rendered directly from the repository.

![Title screen](docs/images/screen1.png)
![Warp effect](docs/images/screen2.png)
![Palette/function variant](docs/images/screen3.png)

## Why this project

- Recreates legacy 320x200 indexed-color behavior with deterministic simulation.
- Keeps parity-focused math/table behavior in a modern Rust codebase.
- Separates core simulation from desktop/web runtime frontends.
- Includes reference dump tooling for frame/palette validation.

## Project status

Implemented:

- Deterministic core engine and indexed framebuffer pipeline.
- Ported image formulas and palette systems.
- Legacy-style command args: `d<n>`, `p<n>`, `f<n>`, `w`, `?`.
- Modern CLI flags (`--seed`, `--scale`, `--fps-cap`, `--parity-mode`).
- Reference dump generation and dump comparison script.
- Portable Windows packaging script.

Known gaps:

- Full long-form legacy help/warper text parity is still in progress.
- DOSBox automated capture + strict parity fixture set is scaffolded, not fully checked in.
- Runtime interaction is minimal (primarily viewing and exit controls).

## Repository layout

- `crates/acidwarp-core`: deterministic simulation, LUT/formulas, palette, render path.
- `crates/acidwarp-runtime-desktop`: SDL2 desktop app (`acidwarp-runtime-desktop`).
- `crates/acidwarp-runtime-web`: WASM-facing wrapper around `acidwarp-core`.
- `crates/acidwarp-reference`: frame/palette dump generator for parity workflows.
- `scripts/`: packaging, table generation, reference helpers, and toolchain setup.
- `docs/`: provenance, conversion notes, and reference-capture workflow docs.
- `dist/`: generated portable build artifacts.

## Build prerequisites

Only needed when building from source.

- Rust toolchain (`cargo`, `rustc`)
- SDL2 dev/runtime support for desktop builds
- `wasm32-unknown-unknown` target + wasm toolchain for web builds

## Quick start (desktop)

```bash
cargo run -p acidwarp-runtime-desktop --features sdl -- --seed 123 --scale 3
```

Exit controls:

- `Esc`
- `Ctrl+Break`

Legacy-style invocation examples:

```bash
cargo run -p acidwarp-runtime-desktop --features sdl -- d20 p3 f7
cargo run -p acidwarp-runtime-desktop --features sdl -- w
cargo run -p acidwarp-runtime-desktop --features sdl -- ?
```

## Portable Windows build

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-portable.ps1
```

Outputs:

- `dist\acidwarp-modern-win64\acidwarp.exe`
- `dist\acidwarp-modern-win64\README.txt`
- `dist\acidwarp-modern-win64\CONVERSION_NOTES.md`
- `dist\acidwarp-modern-win64\LICENSE`

Optional zip:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-portable.ps1 -Zip
```

## Reference parity workflow

Generate modern dumps:

```bash
cargo run -p acidwarp-reference -- --seed 12345 --ticks 1200 --frames 8 --out-dir reference_out
```

Or via script:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\run_reference_dump.ps1
```

Compare two dump directories:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\compare_dumps.ps1 -A reference_out_a -B reference_out_b
```

## Web runtime scaffold

```bash
rustup target add wasm32-unknown-unknown
cargo build -p acidwarp-runtime-web --target wasm32-unknown-unknown
```

## Documentation

- `docs/CLEAN_ROOM_PROVENANCE.md`
- `docs/CONVERSION_NOTES.md`
- `docs/REFERENCE_CAPTURE.md`

## License

MIT for new code in this repository. See `LICENSE`.