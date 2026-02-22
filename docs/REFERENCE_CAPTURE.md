# Reference Capture Workflow

## DOS reference

1. Run legacy executable in DOSBox with fixed seed behavior.
2. Capture frame/palette dumps.
3. Compare CRC streams against `acidwarp-reference` output.

## Modern dump

```bash
cargo run -p acidwarp-reference -- --seed 12345 --ticks 1200 --frames 8 --out-dir reference_out
```

## Compare

Use a custom comparator script to diff `*.bin` sequences and report first mismatch.