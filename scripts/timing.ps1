# Signed x64 AMD-bundled PresentMon CLI. No elevation, session replacement or input tracking.
param([switch]$Overlay,[string]$PresentMon="$env:ProgramFiles\AMD\CNext\CNext\PresentMon-x64.exe")
$ErrorActionPreference='Stop'
$original=$env:LOCALAPPDATA
Push-Location "$PSScriptRoot\.."
try {
    & "$PSScriptRoot\check-x64.ps1" $PresentMon
    $signature=Get-AuthenticodeSignature -LiteralPath $PresentMon
    if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notlike 'CN=Advanced Micro Devices,*') {
        throw 'Expected signed AMD PresentMon. Review other builds before use.'
    }
    $exe='target\x86_64-pc-windows-msvc\release\minframe.exe'
    & "$PSScriptRoot\check-x64.ps1" $exe
    $out=New-Item -ItemType Directory -Force target/phase3/timing
    $cases='avc','main10','hevc4k','hdr10','hlg','avc60','hevc60','av160','pq60'
    if ($Overlay) {
        $out=New-Item -ItemType Directory -Force target/ui-timing
        $config=New-Item -ItemType Directory -Force "$out/settings/MinFrame"
        $env:LOCALAPPDATA=$config.Parent.FullName
        $cases='hidden','solid','frosted','liquid'
    }
    foreach ($name in $cases) {
        $media="target/media/$name.mkv"
        if ($Overlay) {
            $media='target/media/hevc60.mkv'
            $value=@{hidden=0;solid=3;frosted=0;liquid=1}[$name]
            $visibility=if ($name -eq 'hidden'){2}else{1}
            "[choices]`nvisibility=$visibility`nmaterial=$value" | Set-Content "$config/appearance.toml"
        }
        if (!(Test-Path -LiteralPath $media)) {throw "Missing $media"}
        $dest="$out\$name.csv"
        $seconds=if ($name -eq 'avc') {14} else {10}
        $p=Start-Process -FilePath $exe -ArgumentList '--diagnostics',$media -NoNewWindow -PassThru -RedirectStandardError "$out\$name.log"
        try {
            & $PresentMon --process_id $p.Id --session_name "MinFrame-$PID-$name" --timed $seconds --terminate_after_timed --terminate_on_proc_exit --no_track_input --no_console_stats --v1_metrics --output_file $dest
            if ($LASTEXITCODE -ne 0 -or !$p.WaitForExit(5000) -or $p.ExitCode -ne 0 -or
                !(Select-String -LiteralPath "$out\$name.log" -Pattern '^event=eof ' -Quiet) -or
                !(Select-String -LiteralPath $dest -SimpleMatch "minframe.exe,$($p.Id)," -Quiet)) {
                throw "Incomplete timing capture for $name"
            }
        } finally {
            if (!$p.HasExited) {$p.Kill()}
            $p.Dispose()
        }
    }
    if ($Overlay) {
        python -c "import sys; sys.path.insert(0,'scripts'); import timing; timing.BASE=timing.ROOT/'target/ui-timing'; timing.CASES=['hidden','solid','frosted','liquid']; timing.main()"
    } else {python scripts/timing.py}
    if ($LASTEXITCODE -ne 0) {throw 'Timing analysis failed'}
} finally {$env:LOCALAPPDATA=$original; Pop-Location}
