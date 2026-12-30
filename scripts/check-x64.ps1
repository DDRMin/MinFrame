param([Parameter(Mandatory)][string]$Path, [switch]$Dll, [switch]$Gui)
$ErrorActionPreference = 'Stop'
$reader = [IO.BinaryReader]::new([IO.File]::OpenRead((Resolve-Path -LiteralPath $Path).Path))
try {
    if ($reader.ReadUInt16() -ne 0x5a4d) { throw "Missing MZ header in $Path" }
    $reader.BaseStream.Position = 60
    $offset = $reader.ReadUInt32()
    $reader.BaseStream.Position = $offset
    if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne 0x8664) {
        throw "Expected x86-64 PE image in $Path"
    }
    $reader.BaseStream.Position = $offset + 22
    $isDll = ($reader.ReadUInt16() -band 0x2000) -ne 0
    if ($isDll -ne $Dll.IsPresent -or $reader.ReadUInt16() -ne 0x20b) {
        throw "Unexpected image type or optional header in $Path"
    }
    if ($Gui) {
        $reader.BaseStream.Position = $offset + 24 + 68
        if ($reader.ReadUInt16() -ne 2) { throw "Expected Windows GUI subsystem in $Path" }
    }
    Write-Host "AMD64 PE32+ verified $Path"
} finally { $reader.Dispose() }
