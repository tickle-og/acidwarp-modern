# Acid Warp Conversion Notes

This modern build is a clean-room reimplementation of the legacy DOS Acid Warp codebase.

## What was converted

- DOS video mode rendering (`320x200`, indexed colors) is emulated in software.
- Legacy lookup-table math (`lut_sin`, `lut_angle`, `lut_dist`) was preserved for behavior parity.
- Image generation formulas were ported to Rust integer logic.
- Palette initialization, rolling, and fade transitions were ported.
- Legacy command style (`d<n>`, `p<n>`, `f<n>`, `w`, `?`) is supported in the desktop runtime.
- Exit support includes `Esc` and `Ctrl+Break`.

## Modern runtime choices

- Core engine: Rust (`acidwarp-core`) for deterministic logic.
- Desktop runtime: SDL2 (`acidwarp-runtime-desktop`).
- Web runtime scaffold: WASM wrapper (`acidwarp-runtime-web`).
- Reference tooling scaffold for frame/palette dumps (`acidwarp-reference`).

## Compatibility notes

- Target parity is logical frame/palette behavior, not hardware CRT artifacts.
- Timing is simulated with fixed ticks rather than DOS interrupts.
- Some text content from original help/warper docs is currently summarized.

## Packaging

- Portable Windows builds are produced as self-contained executables for end users.
- End users do not need Rust or build tools to run the distributed executable.
