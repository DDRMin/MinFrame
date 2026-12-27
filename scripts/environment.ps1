$ErrorActionPreference = 'Stop'
$target = 'x86_64-pc-windows-msvc'
foreach ($tool in 'rustc','cargo','rustfmt','cargo-clippy') {
    & $tool --version
    if ($LASTEXITCODE -ne 0) { throw "$tool unavailable" }
}
$locator = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$vs = & $locator -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (!$vs) { throw 'MSVC x64 Build Tools missing' }
Write-Host "MSVC $vs"
$dir = New-Item -ItemType Directory -Force -Path "$PSScriptRoot\..\target\environment"
$probe = Join-Path $dir.FullName 'probe'
'fn main() { assert_eq!(usize::BITS, 64); }' | Set-Content "$probe.rs" -Encoding ascii
& rustc --target $target "$probe.rs" -o "$probe.exe"
if ($LASTEXITCODE -ne 0) { throw 'Rust/MSVC link probe failed' }
& "$PSScriptRoot\check-x64.ps1" "$probe.exe"
& "$probe.exe"
if ($LASTEXITCODE -ne 0) { throw 'x64 execution probe failed' }
foreach ($tool in 'ffprobe','ffmpeg','wpr','wpa','xperf','renderdoccmd','PresentMon','python') {
    $command = Get-Command $tool -ErrorAction SilentlyContinue
    if ($command) { Write-Host "Found $($command.Source)" } else { Write-Host "Optional $tool absent from PATH" }
}
Get-PSDrive -PSProvider FileSystem
