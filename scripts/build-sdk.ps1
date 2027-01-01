# Private x64 MSVC ABI candidate only. No application staging or publication.
[CmdletBinding()]
param(
    [ValidatePattern('^[a-zA-Z][a-zA-Z0-9-]{0,15}$')][string]$BuildId='sdk-r2',
    [ValidateRange(1,16)][int]$Jobs=6,
    [switch]$Fetch
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
if ([Runtime.InteropServices.RuntimeInformation]::ProcessArchitecture -ne 'X64' -or
    [Runtime.InteropServices.RuntimeInformation]::OSArchitecture -ne 'X64' -or !$IsWindows) {
    throw 'Use native x64 PowerShell on Windows'
}
foreach ($name in 'CL','_CL_','CFLAGS','CXXFLAGS','CPPFLAGS','LDFLAGS','LINK','_LINK_','CMAKE_TOOLCHAIN_FILE') {
    if (Test-Path "Env:$name") { throw "Unexpected build override $name" }
}
Push-Location "$PSScriptRoot\.."
try {
    $tools = "$PWD\native\tools"
    $work = "$PWD\native\$BuildId"
    if (Test-Path -LiteralPath $work) { throw 'Choose a fresh -BuildId. Old builds are retained.' }
    if ($Fetch) {
        & ./scripts/download-sdk-tools.ps1
        python scripts/sdk/prepare.py --fetch
    }
    & ./scripts/download-sdk-tools.ps1 -Offline
    python scripts/sdk/prepare.py --work $work
    & "$env:ProgramFiles\7-Zip\7z.exe" x "$tools\LLVM-22.1.8-win64.exe" "-o$work\llvm" `
        'bin\clang.exe' 'bin\clang++.exe' 'bin\clang-cl.exe' 'bin\lld-link.exe' 'bin\llvm-ar.exe' `
        'bin\llvm-rc.exe' 'bin\llvm-lib.exe' 'bin\llvm-nm.exe' 'lib\clang\22\include\*'
    tar.exe -xf "$tools\nasm-3.02-win64.zip" -C $work
    python -m pip install --no-index --no-deps --target "$work\meson" "$tools\meson-1.13.1-py3-none-any.whl"
    . "$PSScriptRoot/sdk/env.ps1" $work
    & {
        python --version
        clang --version
        lld-link --version
        cmake --version
        ninja --version
        meson --version
        nasm -v
        "VS $env:VSCMD_VER MSVC $env:VCToolsVersion Windows SDK $env:WindowsSDKVersion"
        Get-FileHash (Get-Command clang,clang-cl,clang++,lld-link,llvm-ar,llvm-lib,llvm-nm,llvm-rc,nasm,ninja,cmake,python).Source |
            ForEach-Object { "$($_.Hash)  $($_.Path)" }
    } *> tools.log
    & "$PSScriptRoot/sdk/shaders.ps1" -Jobs $Jobs *> shaders.log
    & "$PSScriptRoot/sdk/lua.ps1" *> lua.log
    python "$PSScriptRoot/sdk/configure.py" *> configure.log
    python "$PSScriptRoot/sdk/collect.py" --build --jobs $Jobs
    Write-Host "Private evidence in $work. No change to the approved runtime."
} finally { Pop-Location }
