param(
    [ValidateSet("x64", "x86", "arm64")]
    [string]$Arch = "x64",
    [switch]$PrintOnly
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

function Find-VsDevCmd {
    $candidates = @(
        "$env:ProgramFiles(x86)\Microsoft Visual Studio\2022\BuildTools\Common7\Tools\VsDevCmd.bat",
        "$env:ProgramFiles\Microsoft Visual Studio\2022\BuildTools\Common7\Tools\VsDevCmd.bat",
        "$env:ProgramFiles(x86)\Microsoft Visual Studio\2022\Community\Common7\Tools\VsDevCmd.bat",
        "$env:ProgramFiles\Microsoft Visual Studio\2022\Community\Common7\Tools\VsDevCmd.bat",
        "$env:ProgramFiles(x86)\Microsoft Visual Studio\2022\Professional\Common7\Tools\VsDevCmd.bat",
        "$env:ProgramFiles\Microsoft Visual Studio\2022\Professional\Common7\Tools\VsDevCmd.bat",
        "$env:ProgramFiles(x86)\Microsoft Visual Studio\2022\Enterprise\Common7\Tools\VsDevCmd.bat",
        "$env:ProgramFiles\Microsoft Visual Studio\2022\Enterprise\Common7\Tools\VsDevCmd.bat",
        "$env:ProgramFiles(x86)\Microsoft Visual Studio\2019\BuildTools\Common7\Tools\VsDevCmd.bat",
        "$env:ProgramFiles\Microsoft Visual Studio\2019\BuildTools\Common7\Tools\VsDevCmd.bat"
    )

    foreach ($p in $candidates) {
        if ($p -and (Test-Path $p)) {
            return (Resolve-Path $p).Path
        }
    }

    $vswhere = "$env:ProgramFiles(x86)\Microsoft Visual Studio\Installer\vswhere.exe"
    if (Test-Path $vswhere) {
        $path = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null
        if ($LASTEXITCODE -eq 0 -and $path) {
            $probe = Join-Path $path "Common7\Tools\VsDevCmd.bat"
            if (Test-Path $probe) {
                return (Resolve-Path $probe).Path
            }
        }
    }

    return $null
}

$vsDevCmd = Find-VsDevCmd
if (-not $vsDevCmd) {
    Write-Error @"
Could not find VsDevCmd.bat.
Install Visual Studio Build Tools with C++ workload, for example:
winget install --id Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --add Microsoft.VisualStudio.Component.Windows11SDK.22621"
"@
    exit 1
}

$launch = "\"$vsDevCmd\" -no_logo -arch=$Arch"
$cmdLine = "cmd.exe /k $launch"

if ($PrintOnly) {
    Write-Output $cmdLine
    exit 0
}

Write-Host "Using: $vsDevCmd"
Write-Host "Opening Developer Command Prompt (arch=$Arch)..."
Start-Process -FilePath "cmd.exe" -ArgumentList "/k", "\"$vsDevCmd\" -no_logo -arch=$Arch"