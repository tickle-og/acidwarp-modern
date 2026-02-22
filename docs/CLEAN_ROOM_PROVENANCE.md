# Clean-room Provenance

This project is implemented as a clean-room reimplementation of legacy behavior.

## Rules

1. Legacy code in the parent folder is used as behavioral reference only.
2. New source in `acidwarp-modern/` is original implementation and structure.
3. No direct copy/paste of legacy source comments or program text into runtime logic.
4. Public licensing for this project is MIT (new code only).
5. Any legal ambiguity from legacy headers should be reviewed before public release.

## Behavioral compatibility target

- Logical frame/palette output compatibility at 320x200 indexed mode.
- Deterministic behavior under fixed seeds.