param([Parameter(Mandatory)][string]$Work)
$ErrorActionPreference = 'Stop'
$vs = & "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
Import-Module "$vs\Common7\Tools\Microsoft.VisualStudio.DevShell.dll"
Enter-VsDevShell -VsInstallPath $vs -SkipAutomaticLocation -DevCmdArguments '-arch=x64 -host_arch=x64' | Out-Null
if ($env:VSCMD_ARG_TGT_ARCH -ne 'x64' -or $env:VSCMD_ARG_HOST_ARCH -ne 'x64') { throw 'Need native x64 VS' }
$work = (Resolve-Path $Work).Path
$env:PATH = "$work\llvm\bin;$work\nasm-3.02;$work\meson\bin;$work\meson\Scripts;$env:PATH"
$env:PYTHONPATH = "$work\meson"
$env:PYTHONNOUSERSITE = '1'
$env:GIT_CEILING_DIRECTORIES = $work
$env:CC = 'clang'
$env:CXX = 'clang++'
$env:CC_LD = 'lld-link'
$env:CXX_LD = 'lld-link'
$env:WINDRES = 'llvm-rc'
Set-Location -LiteralPath $work
if ((clang -dumpmachine) -ne 'x86_64-pc-windows-msvc') { throw 'Unexpected clang target' }
