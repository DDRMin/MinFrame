# Use the Phase 3 counter sampler unchanged. Preferences apply to these child processes only.
param([ValidateRange(1,5)][int]$Runs=2,[switch]$Wide)
$ErrorActionPreference='Stop'
$original=$env:LOCALAPPDATA
Push-Location "$PSScriptRoot\.."
try {
    $root=New-Item -ItemType Directory -Force "target/ui-bench-$PID/MinFrame"
    $env:LOCALAPPDATA=$root.Parent.FullName
    $cases=[ordered]@{
        hidden='visibility = 2'
        solid='material = 3'
        translucent='material = 2'
        frosted='material = 0'
        liquid='material = 1'
        menu='material = 0'
        motion='motion = 1'
        off='motion = 3'
        economy="material = 2`nmotion = 2`nshadow = 0"
    }
    if ($Wide) {
        $cases=[ordered]@{
            'wide-solid'="layout = 4`nchrome = 1`nmaterial = 3"
            'wide-liquid'="layout = 4`nchrome = 1`nmaterial = 1"
        }
    }
    for ($i=1;$i -le $Runs;$i++) {
        $names=@($cases.Keys)
        if ($i%2 -eq 0) {[Array]::Reverse($names)}
        foreach ($name in $names) {
            $options=if ($name -eq 'hidden') {$cases[$name]} else {"visibility = 1`n"+$cases[$name]}
            "version = 1`n[choices]`n$options" | Set-Content "$root/appearance.toml"
            $label="ui-$name-$i"
            & "$PSScriptRoot/soak.ps1" -Cases avc -Label $label
            if (Select-String "target/phase3/$label.log" -Pattern 'invalid_preferences|overlay_retry' -Quiet) {throw "Unexpected fallback for $label"}
        }
    }
} finally {
    $env:LOCALAPPDATA=$original
    Pop-Location
}
