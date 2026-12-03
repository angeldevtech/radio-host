#Requires -Version 7.0
[CmdletBinding()]
param(
    [string]$Shino = '..\shino',
    [string]$Work,
    [string]$Root,
    [string]$File,
    [switch]$Write,
    [switch]$Force,
    [switch]$Json
)

$ErrorActionPreference = 'Stop'
$shinoPath = (Resolve-Path -LiteralPath $Shino).ProviderPath
$scriptArgs = @((Join-Path $PSScriptRoot 'apply_tag_corrections.py'))
if ($Work) { $scriptArgs += @('--work', (Resolve-Path -LiteralPath $Work).ProviderPath) }
if ($Root) { $scriptArgs += @('--root', (Resolve-Path -LiteralPath $Root).ProviderPath) }
if ($File) { $scriptArgs += @('--file', (Resolve-Path -LiteralPath $File).ProviderPath) }
if ($Write) { $scriptArgs += '--write' }
if ($Force) { $scriptArgs += '--force' }
if ($Json) { $scriptArgs += '--json' }

Push-Location -LiteralPath $shinoPath
try {
    & uv run python -X utf8 @scriptArgs
    $status = $LASTEXITCODE
} finally {
    Pop-Location
}
exit $status
