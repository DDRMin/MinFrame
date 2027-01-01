param(
    [ValidateSet('release','debug')][string]$Mode = 'release',
    [string]$Dll = "$PSScriptRoot\..\native\sdk-mpv-5338090df-msvc-r2\mpv\libmpv-2.dll"
)
$ErrorActionPreference = 'Stop'
$expected = 'BC2BD6489AC7FDAA8DBEA2313CDECEE743CF2DF1F05598AE678D3ABCC5A649D1'
$bin = "$PSScriptRoot\..\target\x86_64-pc-windows-msvc\$Mode"
& "$PSScriptRoot\check-x64.ps1" -Path "$bin\minframe.exe"
& "$PSScriptRoot\check-x64.ps1" -Path $Dll -Dll
if ((Get-FileHash -LiteralPath $Dll).Hash -ne $expected) { throw 'Unreviewed libmpv. See docs/DEPENDENCIES.md' }
$out = "$bin\libmpv-2.dll"
if (Test-Path -LiteralPath $out) {
    if ((Get-FileHash -LiteralPath $out).Hash -ne $expected) { throw "Unexpected DLL already at $out" }
} else {
    [IO.File]::Copy((Resolve-Path -LiteralPath $Dll).Path, $out, $false)
}
if ((Get-FileHash -LiteralPath $out).Hash -ne $expected) { throw 'Staged DLL failed verification' }
