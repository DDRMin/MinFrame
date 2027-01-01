# Download only. Keep the package cache private and outside Cargo output.
param([switch]$Offline)
$ErrorActionPreference = 'Stop'
$cache = Join-Path $PSScriptRoot '..\native\tools'
New-Item -ItemType Directory -Force -Path $cache | Out-Null

function Save-VerifiedSdkTool {
    param([string]$Url, [string]$Sha256, [string]$Existing)
    $name = $Url.Split('/')[-1]
    $file = Join-Path $cache $name
    if (Test-Path -LiteralPath $file) {
        if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne $Sha256) {
            throw "Unexpected SHA-256. Preserved existing file $file"
        }
    } else {
        if ($Offline) { throw "Missing verified input $file. Run download-sdk-tools.ps1 first." }
        $temp = "$file.$PID.part"
        if ((Test-Path -LiteralPath $Existing -PathType Leaf) -and
            (Get-FileHash -LiteralPath $Existing -Algorithm SHA256).Hash -eq $Sha256) {
            Copy-Item -LiteralPath $Existing -Destination $temp
        } else {
            Write-Host "Downloading $name"
            curl.exe --fail --location --proto '=https' --retry 3 --connect-timeout 30 --output $temp $Url
            if ($LASTEXITCODE) { throw "Download failed for $name" }
        }
        if ((Get-FileHash -LiteralPath $temp -Algorithm SHA256).Hash -ne $Sha256) {
            throw "SHA-256 mismatch for $name. Do not use $temp"
        }
        Move-Item -LiteralPath $temp -Destination $file
    }
    Write-Host "Verified $name"
}

Save-VerifiedSdkTool 'https://www.nasm.us/pub/nasm/releasebuilds/3.02/win64/nasm-3.02-win64.zip' `
    '161d0bfaff53c2f9e9f3e69fd0672323ebabafd1268976a5cec11be92a19aee7' `
    "$cache\..\inputs\nasm-3.02-win64.zip"
Save-VerifiedSdkTool 'https://files.pythonhosted.org/packages/03/61/c3c6dffe016ccdbb39811912124207cbc184720c37db79fc16536c738038/meson-1.13.1-py3-none-any.whl' `
    'a00d772ab99f1388b360f9641563927261b27856f61d0f34e3efee791967acf7' `
    "$cache\..\inputs\meson-1.13.1-py3-none-any.whl"
Save-VerifiedSdkTool 'https://github.com/llvm/llvm-project/releases/download/llvmorg-22.1.8/LLVM-22.1.8-win64.exe' `
    '16e5709785fef73c854646241c4a92c5cd574318d1b33c63330dd7721903e55c' `
    "$cache\..\r1\llvm.exe"
Write-Host 'All SDK tools verified. No installation performed.'
