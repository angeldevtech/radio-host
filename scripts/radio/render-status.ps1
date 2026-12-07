#Requires -Version 7.0
[CmdletBinding()]
param(
    [string]$RepoRoot = (Split-Path (Split-Path $PSScriptRoot)),
    [string]$OutRoot
)

$ErrorActionPreference = 'Stop'
if (!$OutRoot) { $OutRoot = Join-Path $RepoRoot 'out' }
$ledger = Join-Path $OutRoot 'render-batches/ledger.jsonl'
if (!(Test-Path -LiteralPath $ledger -PathType Leaf)) {
    Write-Output "No batches recorded in $ledger."
    exit 0
}
$rows = @(Get-Content -LiteralPath $ledger | ForEach-Object { ConvertFrom-Json -AsHashtable $_ })
$batches = @($rows | Where-Object { !$_.error })
if (!$batches.Count) {
    Write-Output "No successful batches. See $($rows[-1].log)."
    exit 0
}
$latest = $batches[-1]
$latest.by_station_and_tier | Sort-Object tier,station | ForEach-Object { [pscustomobject]$_ } |
    Format-Table station,tier,done,remaining,ledger_failed
$wallMinutes = ($batches | Measure-Object wall_minutes -Sum).Sum
$seconds = ($batches | Measure-Object audio_seconds_produced -Sum).Sum
$clips = ($batches | Measure-Object new_bundle_segments -Sum).Sum
$eta = if ($seconds -gt 0) {
    '{0:N1} h' -f ($latest.remaining_estimated_audio_seconds / $seconds * $wallMinutes / 60)
} else { 'unavailable' }
Write-Output ("{0} completed batches, {1} bundled clips, {2} segments remaining." -f $batches.Count,$latest.bundle_clips,$latest.remaining_segments)
Write-Output ("Weighted throughput {0:N1} clips/hour and {1:N1} audio minutes/hour. ETA {2}." -f ($clips * 60 / $wallMinutes),($seconds / $wallMinutes),$eta)
if ($rows[-1].error) { Write-Output "Most recent batch failed. See $($rows[-1].log)." }
