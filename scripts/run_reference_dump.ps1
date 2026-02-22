param(
    [int]$Seed = 12345,
    [int]$Ticks = 1200,
    [int]$Frames = 8,
    [string]$OutDir = "reference_out"
)

cargo run -p acidwarp-reference -- --seed $Seed --ticks $Ticks --frames $Frames --out-dir $OutDir