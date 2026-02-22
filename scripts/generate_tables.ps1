param(
    [string]$Root = ".."
)

$repoRoot = Resolve-Path (Join-Path $PSScriptRoot $Root)
$legacyLut = Join-Path $repoRoot "LUT.C"
$legacyBitmap = Join-Path $repoRoot "BIT_MAP.C"
$outDir = Join-Path $repoRoot "acidwarp-modern\crates\acidwarp-core\src"

if (!(Test-Path $legacyLut)) { throw "Missing LUT.C" }
if (!(Test-Path $legacyBitmap)) { throw "Missing BIT_MAP.C" }
if (!(Test-Path $outDir)) { throw "Missing output dir $outDir" }

function Remove-CComments {
    param([string]$Text)
    $t = [regex]::Replace($Text, "/\*.*?\*/", "", [System.Text.RegularExpressions.RegexOptions]::Singleline)
    $t = [regex]::Replace($t, "//.*?$", "", [System.Text.RegularExpressions.RegexOptions]::Multiline)
    return $t
}

function Extract-Array {
    param(
        [string]$Text,
        [string]$Name
    )

    $pattern = [regex]::Escape($Name) + "\s*\[[^\]]+\]\s*=\s*\{(?<body>.*?)\};"
    $m = [regex]::Match($Text, $pattern, [System.Text.RegularExpressions.RegexOptions]::Singleline)
    if (!$m.Success) { throw "Could not find array $Name" }
    $body = Remove-CComments -Text $m.Groups["body"].Value
    $nums = [regex]::Matches($body, "-?\d+") | ForEach-Object { $_.Value }
    return ,$nums
}

$lutText = Get-Content -Raw $legacyLut
$sin = Extract-Array -Text $lutText -Name "Sin_Table"
$angle = Extract-Array -Text $lutText -Name "Frame_Edge_Angle"
$dist = Extract-Array -Text $lutText -Name "Frame_Edge_Distance"

$lutOut = @()
$lutOut += "// Generated from legacy LUT.C by scripts/generate_tables.ps1"
$lutOut += "pub const SIN_TABLE: [i32; $($sin.Count)] = ["
$lutOut += ($sin -join ",")
$lutOut += "];"
$lutOut += ""
$lutOut += "pub const FRAME_EDGE_ANGLE: [i32; $($angle.Count)] = ["
$lutOut += ($angle -join ",")
$lutOut += "];"
$lutOut += ""
$lutOut += "pub const FRAME_EDGE_DISTANCE: [i32; $($dist.Count)] = ["
$lutOut += ($dist -join ",")
$lutOut += "];"

Set-Content -Path (Join-Path $outDir "generated_lut.rs") -Value ($lutOut -join "`n")

$bmpText = Get-Content -Raw $legacyBitmap
$title = Extract-Array -Text $bmpText -Name "TITLE_DATA"

$bmpOut = @()
$bmpOut += "// Generated from legacy BIT_MAP.C by scripts/generate_tables.ps1"
$bmpOut += "pub const TITLE_DATA: [u8; $($title.Count)] = ["
$bmpOut += ($title -join ",")
$bmpOut += "];"
Set-Content -Path (Join-Path $outDir "generated_title.rs") -Value ($bmpOut -join "`n")

Write-Host "Generated LUT and title tables into $outDir"