# Optional asset rebuild. Cargo embeds the ICO files directly.
param([string]$Source = "$PSScriptRoot\..\Frosted Glass Play Button.png")
$ErrorActionPreference = 'Stop'

function Write-MinFrameIcon([string]$Name, [int[]]$Sizes, [string[]]$InputArgs, [string]$Filter) {
    $streams = foreach ($size in $Sizes) { '-map'; '0:v' }
    $filters = for ($i = 0; $i -lt $Sizes.Length; $i++) {
        "-filter:v:$i"
        "$Filter,format=gbrap,premultiply=inplace=1,scale=$($Sizes[$i]):-1:flags=lanczos,unpremultiply=inplace=1,format=rgba"
    }
    & ffmpeg -v error -y @InputArgs @streams @filters -c:v png "$PSScriptRoot\..\apps\windows\$Name.ico"
    if ($LASTEXITCODE -ne 0) { throw "Could not encode $Name.ico" }
}

# Keep the entire glass rim while removing the unused transparent border.
$small = 16,20,24,28,32,36,40,42,48,56,64
Write-MinFrameIcon 'minframe' ($small + @(72,80,88,96,104,112,120,128,144,160,176,192,208,224,240,256)) @('-i',$Source) 'crop=880:880:182:200'

# The small overlay artwork is independent of the main application resource.
# Signed distances to a triangle and two bars in a 256px square.
# Supersample a pale face and dark keyline for legibility over light and dark icons.
$shapes = @{
    playing = 'max(49-X,(abs(Y-128)+0.56*(X-220))*0.87)'
    paused = 'max(abs(abs(X-128)-50)-29,abs(Y-128)-88)'
}
foreach ($name in $shapes.Keys) {
    $d = $shapes[$name]
    $filter = "format=rgba,geq=r='if(lte($d,0),255-0.23*Y,12)':g='if(lte($d,0),255-0.12*Y,30)':b='if(lte($d,0),255,58)':a='if(lte($d,15),255,0)'"
    Write-MinFrameIcon $name $small @('-f','lavfi','-i','nullsrc=size=256x256:rate=1:duration=1') $filter
}
