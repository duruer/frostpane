<#
.SYNOPSIS
  Fails when a Windows exe imports the Visual C++ runtime DLLs.

.DESCRIPTION
  The release zips ship only frostpane.exe, so it must not need
  VCRUNTIME*.dll or MSVCP*.dll (.cargo/config.toml links them statically).
  Reads the import and delay-import tables from the PE file itself, so it
  works for every architecture and needs no Visual Studio tools.

.EXAMPLE
  pwsh scripts/check-windows-imports.ps1 target/release/frostpane.exe
#>
param(
    [Parameter(Mandatory)][string]$Exe
)

$ErrorActionPreference = 'Stop'
$b = [IO.File]::ReadAllBytes((Resolve-Path -LiteralPath $Exe).ProviderPath)
function Get-U16([int]$at) { [BitConverter]::ToUInt16($b, $at) }
function Get-U32([int]$at) { [BitConverter]::ToUInt32($b, $at) }

$pe = Get-U32 0x3C
if ((Get-U32 $pe) -ne 0x4550) { throw "$Exe is not a PE file" }
$optional = $pe + 24
# The data directories follow the PE32 (0x10B) or PE32+ (0x20B) header.
$dirs = $optional + $(if ((Get-U16 $optional) -eq 0x20B) { 112 } else { 96 })
$sections = $optional + (Get-U16 ($pe + 20))
$sectionCount = Get-U16 ($pe + 6)

function Get-Offset([long]$rva) {
    for ($i = 0; $i -lt $sectionCount; $i++) {
        $s = $sections + 40 * $i
        $start = Get-U32 ($s + 12)
        if ($rva -ge $start -and $rva -lt $start + (Get-U32 ($s + 16))) {
            return $rva - $start + (Get-U32 ($s + 20))
        }
    }
    throw "RVA $rva is outside every section of $Exe"
}

# Directory index, descriptor size and offset of the DLL name RVA in it:
# IMAGE_IMPORT_DESCRIPTOR, then IMAGE_DELAYLOAD_DESCRIPTOR.
$dlls = foreach ($table in @(1, 20, 12), @(13, 32, 4)) {
    $rva = Get-U32 ($dirs + 8 * $table[0])
    if ($rva -eq 0) { continue }
    $at = Get-Offset $rva
    while (($name = Get-U32 ($at + $table[2])) -ne 0) {
        $from = Get-Offset $name
        [Text.Encoding]::ASCII.GetString($b, $from, [Array]::IndexOf($b, [byte]0, $from) - $from)
        $at += $table[1]
    }
}

if ($dlls -notcontains 'KERNEL32.dll') { throw "could not read the import table of $Exe" }
Write-Host "$Exe imports: $(($dlls | Sort-Object -Unique) -join ', ')"
$bad = $dlls -match '^(VCRUNTIME|MSVCP)'
if ($bad) { throw "$Exe needs DLLs that are not shipped: $($bad -join ', ')" }
