# Sample identical local 10 s AVC input. Reference comparison is for an SDR desktop.
param([ValidateRange(1,100)][int]$Runs=3,[switch]$Compare)
$ErrorActionPreference='Stop'
$root=(Resolve-Path "$PSScriptRoot\..").Path
$out=New-Item -ItemType Directory -Force "$root\target\bench"
$reference="$root\target\phase2\standalone"
$exe="$root\target\x86_64-pc-windows-msvc\release\minframe.exe"
$clip='target\media\avc.mkv'
$csv=Join-Path $out.FullName 'samples.csv'
function Test-ModuleImages($Process) {
    $names=foreach ($m in $Process.Modules) {
        $file=[IO.File]::Open($m.FileName,'Open','Read','ReadWrite, Delete')
        $reader=[IO.BinaryReader]::new($file)
        try {
            $file.Position=60
            $file.Position=$reader.ReadUInt32()
            if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne 0x8664) {throw "Unexpected module $($m.ModuleName)"}
            $file.Position+=18
            if ($reader.ReadUInt16() -ne 0x20b) {throw "Unexpected PE type $($m.ModuleName)"}
            $m.ModuleName
        } finally { $reader.Dispose() }
    }
    if (!$names) {throw 'Module snapshot unavailable'}
    $names
}
function Measure-PlaybackRun($name,$iteration) {
    $log=Join-Path $out.FullName "$name-$iteration"
    $bin=$exe
    $options=@('--idle-test',$clip)
    if ($name -eq 'mpv') {
        $bin="$reference\mpv.exe"
        $options=@('--no-config','--load-scripts=no','--osc=no','--ytdl=no','--autoload-files=no','--access-references=no',
            '--vo=gpu-next','--gpu-api=d3d11','--gpu-context=d3d11','--hwdec=auto','--ao=wasapi','--scale=spline36',
            '--cscale=bicubic','--deband=no','--geometry=1096x616','--keepaspect-window=no','--d3d11-output-format=rgb10_a2',
            '--target-prim=bt.709','--target-colorspace-hint=no','--d3d11-output-csp=srgb','--terminal=yes',
            '--no-input-terminal','--quiet','--term-playing-msg=decoder=${hwdec-current}', $clip)
    }
    $p=Start-Process -FilePath $bin -ArgumentList $options -WorkingDirectory $root -RedirectStandardError "$log.err" -RedirectStandardOutput "$log.out" -PassThru -NoNewWindow
    $clock=[Diagnostics.Stopwatch]::StartNew()
    $last=0; $cpu=0; $eof=$null; $images=$null
    try {
        while (!$p.HasExited) {
            $gpu=@{}
            try {
                $counters=Get-Counter '\GPU Engine(*)\Utilization Percentage' -ErrorAction SilentlyContinue
                foreach ($s in $counters.CounterSamples) {
                    if ($s.InstanceName -match "^pid_$($p.Id)_.*_engtype_(videodecode|video codec engine|3d|copy|compute)$" -and $s.Status -in 0,1) {
                        $gpu[$Matches[1]]+=$s.CookedValue
                    }
                }
            } catch { Write-Warning $_.Exception.Message }
            $delay=1000-[int](1000*($clock.Elapsed.TotalSeconds-$last))
            if ($delay -gt 0) {Start-Sleep -Milliseconds $delay}
            $p.Refresh()
            if ($p.HasExited) {break}
            $now=$clock.Elapsed.TotalSeconds
            if ($now -gt 35) {throw 'Playback timeout'}
            $current=$p.TotalProcessorTime.TotalSeconds
            $phase='transition'
            if ($null -eq $eof -and $name -eq 'minframe' -and (Select-String -LiteralPath "$log.err" -SimpleMatch 'event=eof ' -Quiet)) {$eof=$now}
            if ($last -ge 2 -and $now -lt 9.75 -and $null -eq $eof) {$phase='play'}
            if ($null -ne $eof -and $now-$eof -gt 1.5) {$phase='idle'}
            [pscustomobject]@{
                player=$name; run=$iteration; phase=$phase; seconds=[math]::Round($now,3)
                cpu_pct=[math]::Round(100*($current-$cpu)/($now-$last)/[Environment]::ProcessorCount,4)
                private_mib=[math]::Round($p.PrivateMemorySize64/1mb,2); working_mib=[math]::Round($p.WorkingSet64/1mb,2)
                handles=$p.HandleCount; videodecode=$gpu['videodecode']; codec=$gpu['video codec engine']
                render=$gpu['3d']; copy=$gpu['copy']; compute=$gpu['compute']
            }
            $last=$now; $cpu=$current
            if (!$images -and $now -ge 2) {
                $images=Test-ModuleImages $p
                $images | Set-Content "$log.modules"
                Write-Host "$name run $iteration verified $($images.Count) AMD64 images"
            }
        }
        $p.WaitForExit()
        if ($p.ExitCode -ne 0 -or !$images) {throw "$name failed, inspect $log.err"}
        if (!(Select-String -Path "$log.err","$log.out" -SimpleMatch 'd3d11va' -Quiet)) {throw "$name decoder unconfirmed"}
    } finally {
        if (!$p.HasExited) {$p.Kill()}
        $p.Dispose()
    }
}
Push-Location $root
try {
    if (!(Test-Path -LiteralPath $clip)) {throw 'Run python scripts/media.py first'}
    & "$PSScriptRoot\check-x64.ps1" $exe
    if ($Compare) {
        & "$PSScriptRoot\check-x64.ps1" "$reference\mpv.exe"
        & "$PSScriptRoot\check-x64.ps1" "$reference\vulkan-1.dll" -Dll
        if ((Get-FileHash "$reference\mpv.exe").Hash -ne '78F001C44BDD7D28EA57ECDA84D7E12E1EDD08EB66543E3BD3F350CF252CA894' -or
            (Get-FileHash "$reference\vulkan-1.dll").Hash -ne 'C2341E138917E7694A4CBFA4039B5BDEE8D50131E3676E71C2FD375F1D2DA7B7') {throw 'Reference digest mismatch'}
    }
    $samples=foreach ($i in 1..$Runs) {
        if ($Compare -and ($i%2 -eq 0)) {Measure-PlaybackRun mpv $i}
        Measure-PlaybackRun minframe $i
        if ($Compare -and ($i%2 -eq 1)) {Measure-PlaybackRun mpv $i}
    }
    $samples | Export-Csv $csv -NoTypeInformation
    Write-Host "Saved $csv"
} finally {Pop-Location}
