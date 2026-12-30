$ErrorActionPreference = 'Stop'
$triple = 'x86_64-pc-windows-msvc'
function Invoke-CheckedCargo {
    & cargo @args
    if ($LASTEXITCODE -ne 0) { throw "cargo $args failed" }
}
Push-Location "$PSScriptRoot\.."
try {
    Invoke-CheckedCargo fmt --all '--' --check
    Invoke-CheckedCargo check --workspace --locked --target $triple
    Invoke-CheckedCargo clippy --workspace --locked --target $triple --all-targets '--' -D warnings
    Invoke-CheckedCargo test --workspace --locked --target $triple
    Invoke-CheckedCargo build --workspace --locked --target $triple
    Invoke-CheckedCargo build --workspace --locked --release --target $triple
    foreach ($mode in 'debug','release') {
        $dir = "target\$triple\$mode"
        & "$PSScriptRoot\check-x64.ps1" "$dir\minframe.exe" -Gui
        & "$PSScriptRoot\check-x64.ps1" "$dir\minframe-setup.exe" -Gui
        foreach ($file in Get-ChildItem -LiteralPath $dir -Filter '*.dll') {
            if ($file.Name -ne 'libmpv-2.dll') { throw "Unreviewed dependency $file" }
            & "$PSScriptRoot\stage.ps1" -Mode $mode -Dll $file.FullName
        }
    }
} finally { Pop-Location }
