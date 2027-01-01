# Profile generated media only. Keep the samples on disk even if a trial fails.
param(
    [ValidatePattern('^[a-zA-Z0-9_-]+$')][string[]]$Cases=@('avc60','hevc60','av160','pq60','widevfr','portrait'),
    [ValidateRange(1,100)][int]$Cycles=1,
    [ValidatePattern('^[a-zA-Z0-9_-]+$')][string]$Label='stress',
    [string]$TrialDirectory
)
$ErrorActionPreference='Stop'
Push-Location "$PSScriptRoot\.."
try {
    $exe='target\x86_64-pc-windows-msvc\release\minframe.exe'
    if ($TrialDirectory) {
        $base=Get-Item -LiteralPath $TrialDirectory
        $trial=Join-Path $base.FullName 'minframe.exe'
        if ((Get-FileHash -LiteralPath $trial).Hash -ne (Get-FileHash -LiteralPath $exe).Hash) {
            throw 'Trial player differs from the release build'
        }
        $exe=$trial
    } else {
        $base=New-Item -ItemType Directory -Force target/phase3
    }
    & "$PSScriptRoot\check-x64.ps1" $exe
    $log="$base\$Label.log"
    $csv="$base\$Label.csv"
    $seconds=0
    $files=foreach ($name in $Cases) {
        $file="target/media/$name.mkv"
        $duration=& ffprobe -v error -show_entries format=duration -of csv=p=0 $file
        if ($LASTEXITCODE -ne 0 -or [double]$duration -le 0) {throw "Missing duration for $name"}
        $seconds+=[double]$duration
        $file
    }
    $argsList=@('--diagnostics','--idle-test','--profile-memory')+(@($files)*$Cycles)
    if (($argsList -join ' ').Length -gt 30000) {throw 'Too many arguments. Extend a source instead.'}
    $limit=30+($seconds*1.15+$Cases.Count*2)*$Cycles
    $paths=@('\GPU Engine(*)\Utilization Percentage','\GPU Process Memory(*)\Shared Usage',
             '\GPU Process Memory(*)\Dedicated Usage','\GPU Process Memory(*)\Total Committed')
    $p=Start-Process -FilePath $exe -ArgumentList $argsList -NoNewWindow -PassThru -RedirectStandardError $log
    if ($Label -match '^ui-(menu|motion)-[0-9]+$') {
        $stimulus=Start-Process -FilePath python -WindowStyle Hidden -PassThru -ArgumentList @("scripts/ui_stimulus.py",$p.Id,$Matches[1])
    }
    $clock=[Diagnostics.Stopwatch]::StartNew()
    $last=0
    $cpu=0
    try {
        while (!$p.HasExited) {
            if ($clock.Elapsed.TotalSeconds -gt $limit) {throw 'Playback timeout'}
            $gpu=@{}
            try {
                $data=Get-Counter -Counter $paths -ErrorAction SilentlyContinue
                foreach ($s in $data.CounterSamples) {
                    if ($s.Status -notin 0,1 -or $s.InstanceName -notlike "pid_$($p.Id)_*") {continue}
                    if ($s.InstanceName -match '_engtype_(videodecode|video codec engine|3d|copy|compute)$') {
                        $gpu[$Matches[1]]+=$s.CookedValue
                    } elseif ($s.Path -match '\\(shared usage|dedicated usage|total committed)$') {
                        $gpu[$Matches[1]]+=$s.CookedValue/1mb
                    }
                }
            } catch { Write-Warning $_.Exception.Message }
            $delay=1000-[int](1000*($clock.Elapsed.TotalSeconds-$last))
            if ($delay -gt 0) {Start-Sleep -Milliseconds $delay}
            $p.Refresh()
            if ($p.HasExited) {break}
            $now=$clock.Elapsed.TotalSeconds
            $current=$p.TotalProcessorTime.TotalSeconds
            [pscustomobject]@{
                seconds=[math]::Round($now,3)
                cpu_pct=[math]::Round(100*($current-$cpu)/($now-$last)/[Environment]::ProcessorCount,4)
                private_mib=[math]::Round($p.PrivateMemorySize64/1mb,2)
                working_mib=[math]::Round($p.WorkingSet64/1mb,2)
                handles=$p.HandleCount
                threads=$p.Threads.Count
                decode=$gpu['videodecode']
                codec=$gpu['video codec engine']
                render=$gpu['3d']
                copy=$gpu['copy']
                compute=$gpu['compute']
                gpu_dedicated_mib=$gpu['dedicated usage']
                gpu_shared_mib=$gpu['shared usage']
                gpu_commit_mib=$gpu['total committed']
            } | Export-Csv -LiteralPath $csv -NoTypeInformation -Append:($last -gt 0)
            $last=$now
            $cpu=$current
        }
        $p.WaitForExit()
        if ($p.ExitCode -ne 0 -or @(Select-String -LiteralPath $log -Pattern '^event=eof ').Count -ne $Cases.Count*$Cycles -or
            !(Select-String -LiteralPath $log -SimpleMatch 'stage=settled' -Quiet) -or !$last) {
            throw "Incomplete run. Inspect $log"
        }
        Write-Host "Saved $log and $csv"
        Select-String -LiteralPath $log -Pattern '^event=eof |^level="(error|fatal)"' | ForEach-Object Line
    } finally {
        if (!$p.HasExited) {$p.Kill()}
        $p.Dispose()
    }
} finally {Pop-Location}
