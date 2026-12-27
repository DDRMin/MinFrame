# Sample an already configured player playing target/media/avc.mkv.
# Start this script first, then start one new player process within 60 seconds.
param([Parameter(Mandatory)][ValidateSet('mpc-hc64','PotPlayerMini64')][string]$Player)
$ErrorActionPreference='Stop'
$dir=New-Item -ItemType Directory -Force "$PSScriptRoot\..\target\bench"
$existing=@(Get-Process -Name $Player -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Id)
$deadline=[datetime]::UtcNow.AddSeconds(60)
Write-Host "Waiting for a new $Player process with the 10 s fixture"
do {
    Start-Sleep -Milliseconds 200
    $process=Get-Process -Name $Player -ErrorAction SilentlyContinue | Where-Object Id -NotIn $existing | Select-Object -First 1
} until ($process -or [datetime]::UtcNow -gt $deadline)
if (!$process) {throw 'No new process found. Disable instance reuse for the trial.'}
& "$PSScriptRoot\check-x64.ps1" $process.Path
$clock=[Diagnostics.Stopwatch]::StartNew()
$last=0
$cpu=$process.TotalProcessorTime.TotalSeconds
$rows=while ($clock.Elapsed.TotalSeconds -lt 9.75 -and !$process.HasExited) {
    $samples=Get-Counter '\GPU Engine(*)\Utilization Percentage' -ErrorAction SilentlyContinue
    $gpu=@{}
    foreach ($s in $samples.CounterSamples) {
        if ($s.InstanceName -match "^pid_$($process.Id)_.*_engtype_(videodecode|video codec engine|3d|copy)$" -and $s.Status -in 0,1) {
            $gpu[$Matches[1]]+=$s.CookedValue
        }
    }
    $remaining=1000-[int](1000*($clock.Elapsed.TotalSeconds-$last))
    if ($remaining -gt 0) {Start-Sleep -Milliseconds $remaining}
    $process.Refresh()
    $now=$clock.Elapsed.TotalSeconds
    if ($process.HasExited -or $now -gt 9.75) {break}
    $current=$process.TotalProcessorTime.TotalSeconds
    if ($last -ge 2) {
        [pscustomobject]@{
            player=$Player; seconds=$now; cpu_pct=100*($current-$cpu)/($now-$last)/[Environment]::ProcessorCount
            private_mib=$process.PrivateMemorySize64/1mb; working_mib=$process.WorkingSet64/1mb
            videodecode=$gpu['videodecode']; codec=$gpu['video codec engine']; render=$gpu['3d']; copy=$gpu['copy']
        }
    }
    $last=$now; $cpu=$current
}
if (!$rows) {throw 'No steady playback samples'}
$rows | Export-Csv "$dir\$Player-$($process.Id).csv" -NoTypeInformation
Write-Host 'Check the active decoder and renderer in the player before using these samples.'
