# Run in a disposable Windows 11 x64 VM. Only inbox PowerShell and Windows tools required.
param(
    [Parameter(Mandatory)][string]$Distribution,
    [Parameter(Mandatory)][string]$Clip
)
$ErrorActionPreference = 'Stop'
if (![Environment]::Is64BitProcess -or $env:PROCESSOR_ARCHITECTURE -ne 'AMD64') { throw 'Use native x64 PowerShell' }
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\DDRMin.MinFrame'
$start = Join-Path ([Environment]::GetFolderPath('Programs')) 'MinFrame.lnk'
$desktop = Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'MinFrame.lnk'
foreach ($existing in $key,($key.Replace('HKCU:', 'HKLM:')),$start,$desktop) {
    if (Test-Path -LiteralPath $existing) { throw 'Use a clean VM profile' }
}
$folder = (Resolve-Path -LiteralPath $Distribution).Path
$clipPath = (Resolve-Path -LiteralPath $Clip).Path
$version = (Get-Content -LiteralPath "$folder\inventory.json" -Raw | ConvertFrom-Json).version
if ($version -cnotmatch '^\d+\.\d+\.\d+(-[a-z]+(\.\d+)?)?$') { throw 'Invalid version' }
$name = "MinFrame-$version-windows-x64"
$sums = Get-Content -LiteralPath "$folder\SHA256SUMS.txt"
foreach ($file in "$name-setup.exe","$name-portable.zip","$name-source.zip",'inventory.json') {
    $digest = (Get-FileHash -LiteralPath "$folder\$file").Hash.ToLowerInvariant()
    if ($sums -cnotcontains "$digest  $file") { throw "Checksum failure for $file" }
}
$root = Join-Path ([IO.Path]::GetTempPath()) ("MinFrame VM " + [guid]::NewGuid())
$install = Join-Path $root ('Video ' + [char]0x5f71)
$portable = Join-Path $root 'Portable media'
$setup = "$folder\$name-setup.exe"
function Invoke-DistributionTest([string]$Binary, [string]$Arguments) {
    $p = Start-Process -FilePath $Binary -ArgumentList $Arguments -PassThru -WindowStyle Hidden
    if (!$p.WaitForExit(90000)) { throw "Timeout for $Binary. Inspect the VM before reverting." }
    if ($p.ExitCode -ne 0) { throw "$Binary failed with exit $($p.ExitCode)" }
}
Expand-Archive -LiteralPath "$folder\$name-portable.zip" -DestinationPath $portable
try {
    Invoke-DistributionTest $setup "/S /D=$install"
    if ((Get-ItemProperty -LiteralPath $key).InstallLocation -ne $install) { throw 'Wrong location' }
    if (!(Test-Path -LiteralPath $start)) { throw 'Start shortcut missing' }
    foreach ($path in $portable,$install) {
        Invoke-DistributionTest "$path\minframe.exe" ('--smoke -- "' + $clipPath + '"')
    }
    if (!(Test-Path -LiteralPath "$portable\Data")) { throw 'Portable mode missing' }
    Invoke-DistributionTest $setup '/S'
} finally {
    if ((Test-Path -LiteralPath $key) -and (Get-ItemProperty -LiteralPath $key).InstallLocation -eq $install) {
        Invoke-DistributionTest "$install\Uninstall.exe" '/S'
    }
}
foreach ($item in $key,$start,$desktop,$install) {
    if (Test-Path -LiteralPath $item) { throw "Unexpected leftover $item" }
}
Write-Host "VM smoke passed. Revert the disposable snapshot to discard the portable copy and logs under $root."
