param([switch]$Fetch, [switch]$SkipBuild, [switch]$ReleaseGate)
$ErrorActionPreference = 'Stop'
Push-Location "$PSScriptRoot\.."
try {
    if (!$SkipBuild) { & ./scripts/build.ps1 }
    $options = @()
    if ($Fetch) { $options += '--fetch' }
    if ($ReleaseGate) { $options += '--release' }
    python ./scripts/package_windows.py @options
    if ($LASTEXITCODE -ne 0) { throw 'Windows packaging failed' }
} finally { Pop-Location }
