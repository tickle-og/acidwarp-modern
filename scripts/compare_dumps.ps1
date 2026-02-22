param(
    [string]$A = "reference_out_a",
    [string]$B = "reference_out_b"
)

$aFiles = Get-ChildItem $A -Filter *.bin | Sort-Object Name
$bFiles = Get-ChildItem $B -Filter *.bin | Sort-Object Name

if ($aFiles.Count -ne $bFiles.Count) {
    Write-Error "Different number of bin files: $($aFiles.Count) vs $($bFiles.Count)"
    exit 1
}

for ($i = 0; $i -lt $aFiles.Count; $i++) {
    $ab = [IO.File]::ReadAllBytes($aFiles[$i].FullName)
    $bb = [IO.File]::ReadAllBytes($bFiles[$i].FullName)

    if ($ab.Length -ne $bb.Length) {
        Write-Error "Length mismatch at $($aFiles[$i].Name)"
        exit 1
    }

    for ($j = 0; $j -lt $ab.Length; $j++) {
        if ($ab[$j] -ne $bb[$j]) {
            Write-Error "Mismatch at file $($aFiles[$i].Name), byte $j"
            exit 1
        }
    }
}

Write-Host "All frame dumps are byte-identical."