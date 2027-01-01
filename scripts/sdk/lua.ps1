# Build the locked static LuaJIT library with its own x64 MSVC generator.
# Stop before the standalone interpreter and retain generated headers/objects.
if ($env:VSCMD_ARG_TGT_ARCH -ne 'x64' -or $env:VSCMD_ARG_HOST_ARCH -ne 'x64') { throw 'Expected VS x64' }
Push-Location mpv/subprojects/luajit/src
try {
    $source = Get-Content -Raw msvcbuild.bat
    if (!$source.Contains(':MTDLL') -or !$source.Contains(':BAD')) { throw 'Unexpected LuaJIT recipe' }
    $source = $source -replace '(?m)^:MTDLL\r?$', ":MTDLL`r`n@exit /b 0" -replace '(?m)^:BAD\r?$', ":BAD`r`n@exit /b 1"
    $source = $source.Replace('cl /nologo /c /O2', 'cl /nologo /c /MT /O2')
    [IO.File]::WriteAllText("$PWD\library.bat", $source.ReplaceLineEndings("`r`n"), [Text.Encoding]::ASCII)
    & .\library.bat static
    if ($LASTEXITCODE -or !(Test-Path lua51.lib)) { throw 'LuaJIT failed' }
} finally { Pop-Location }
