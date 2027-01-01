param(
    [ValidateSet('performance','balanced','battery-saver')][string]$ProfileName = 'balanced',
    [string]$Dll = "$PSScriptRoot\..\native\sdk-mpv-5338090df-msvc-r2\mpv\libmpv-2.dll",
    [switch]$VideoOnly
)
$ErrorActionPreference = 'Stop'
Push-Location "$PSScriptRoot\.."
try {
    & "$PSScriptRoot\stage.ps1" -Dll $Dll
    $clip = "target\smoke-$PID.mp4"
    $audio = @()
    if (!$VideoOnly) { $audio = @('-f','lavfi','-i','anullsrc=r=48000:cl=stereo','-c:a','aac') }
    & ffmpeg -hide_banner -loglevel error -n -f lavfi -i 'testsrc2=size=1280x720:rate=30' @audio -t 6 -c:v libx264 -preset veryfast -pix_fmt yuv420p $clip
    if ($LASTEXITCODE -ne 0) { throw 'FFmpeg fixture generation failed' }
    & ffprobe -v error -show_entries stream=codec_name,width,height,nb_frames $clip
    if ($LASTEXITCODE -ne 0) { throw 'FFprobe failed' }
    $exe = 'target\x86_64-pc-windows-msvc\release\minframe.exe'
    $process = Start-Process -FilePath $exe -ArgumentList '--smoke','--profile',$ProfileName,$clip -NoNewWindow -PassThru
    if (!$process.WaitForExit(45000)) {
        $process.Kill()
        throw 'Playback timed out after 45 seconds'
    }
    if ($process.ExitCode -ne 0) { throw "Smoke failed with code $($process.ExitCode)" }
    Remove-Item -LiteralPath $clip
} finally { Pop-Location }
