param(
    [string]$Target = "x86_64-pc-windows-msvc",
    [string]$OutDir = "dist\\acidwarp-modern-win64",
    [switch]$Zip
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

Write-Host "Building release binary..."
cargo build -p acidwarp-runtime-desktop --features sdl --release --target $Target

$exe = Join-Path $root "target\\$Target\\release\\acidwarp-runtime-desktop.exe"
if (!(Test-Path $exe)) {
    throw "Build succeeded but executable not found: $exe"
}

$dest = Join-Path $root $OutDir
New-Item -ItemType Directory -Force -Path $dest | Out-Null

# Keep output package minimal and predictable.
Get-ChildItem $dest -File -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue

Copy-Item $exe (Join-Path $dest "acidwarp.exe") -Force
Copy-Item (Join-Path $root "LICENSE") (Join-Path $dest "LICENSE") -Force
Copy-Item (Join-Path $root "docs\\CONVERSION_NOTES.md") (Join-Path $dest "CONVERSION_NOTES.md") -Force

$portableReadme = @"
Acid Warp Modern (Portable Windows Build)
=========================================

This package is self-contained for end users.
No Rust toolchain is required to run it.

Run:
  acidwarp.exe

Controls:
  Esc            Exit
  Ctrl+Break     Exit
"@
Set-Content -Path (Join-Path $dest "README.txt") -Value $portableReadme -NoNewline

Write-Host "Portable package created at: $dest"
Write-Host "Run: $dest\\acidwarp.exe"

if ($Zip) {
    $zipPath = Join-Path $root "dist\\acidwarp-modern-win64.zip"
    if (Test-Path $zipPath) {
        Remove-Item $zipPath -Force
    }
    Compress-Archive -Path (Join-Path $dest "*") -DestinationPath $zipPath -CompressionLevel Optimal
    Write-Host "ZIP created at: $zipPath"
}
