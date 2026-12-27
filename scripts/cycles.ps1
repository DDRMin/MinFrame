# Repeated EOF/reopen in one process. Keep raw counters separate from startup trials.
param([ValidateRange(2,100)][int]$Count=6)
$ErrorActionPreference='Stop'
Push-Location "$PSScriptRoot\.."
try {
    $out=New-Item -ItemType Directory -Force target/bench
    $exe='target\x86_64-pc-windows-msvc\release\minframe.exe'
    $files=@('target/media/vp9.mkv')*$Count
    $p=Start-Process -FilePath $exe -ArgumentList $files -PassThru -NoNewWindow -RedirectStandardError "$out\repeat.log"
    $clock=[Diagnostics.Stopwatch]::StartNew()
    try {
        $rows=while (!$p.HasExited) {
            if ($clock.Elapsed.TotalSeconds -gt (10+$Count*7)) {throw 'Playback timeout'}
            $before=$clock.ElapsedMilliseconds
            $samples=Get-Counter '\GPU Engine(*)\Utilization Percentage' -ErrorAction SilentlyContinue
            $delay=1000-($clock.ElapsedMilliseconds-$before)
            if ($delay -gt 0) {Start-Sleep -Milliseconds $delay}
            $p.Refresh()
            if (!$p.HasExited) {
                $gpu=$samples.CounterSamples | Where-Object {$_.InstanceName -like "pid_$($p.Id)_*" -and $_.Status -in 0,1}
                [pscustomobject]@{
                    sec=[math]::Round($clock.Elapsed.TotalSeconds,2)
                    working_mib=[math]::Round($p.WorkingSet64/1mb,2)
                    private_mib=[math]::Round($p.PrivateMemorySize64/1mb,2)
                    handles=$p.HandleCount
                    engines=($gpu | ForEach-Object {($_.InstanceName -split '_engtype_')[-1] + '='+[math]::Round($_.CookedValue,3)}) -join ';'
                }
            }
        }
        $p.WaitForExit()
        $rows | Export-Csv "$out\repeat.csv" -NoTypeInformation
        if ($p.ExitCode -ne 0 -or @(Select-String -LiteralPath "$out\repeat.log" -Pattern '^event=eof ').Count -ne $Count) {
            throw "Expected $Count successful EOF events"
        }
    } finally {
        if (!$p.HasExited) {$p.Kill()}
        $p.Dispose()
    }
} finally {Pop-Location}
