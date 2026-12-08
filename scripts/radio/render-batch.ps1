#Requires -Version 7.0
[CmdletBinding()]
param(
    [ValidateRange(1, 1440)][int]$BudgetMinutes = 48,
    [string]$RepoRoot = (Split-Path (Split-Path $PSScriptRoot)),
    [string]$OutRoot,
    [ValidateRange(0, 3600)][int]$AsrSeconds = 180,
    [switch]$NoAsr,
    [switch]$RetryFailed
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$RepoRoot = (Resolve-Path -LiteralPath $RepoRoot).Path
if (!$OutRoot) { $OutRoot = Join-Path $RepoRoot 'out' }
$OutRoot = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutRoot)
$batches = Join-Path $OutRoot 'render-batches'
$cache = Join-Path $OutRoot 'cache'
$bundle = Join-Path $OutRoot 'bundle-p016'
$started = [DateTimeOffset]::UtcNow
$stamp = $started.ToString('yyyyMMddTHHmmss.fffZ')
$ledger = Join-Path $batches 'ledger.jsonl'
$log = Join-Path $batches "$stamp.log"
$gpuLock = '..\radio-worktrees\.gpu.lock'
$moss = '..\radio-worktrees\.bench-envs\moss'
$manifest = 'library/dev_windows_main.json'
$playlist = 'Playlist 016'
$target = Join-Path $RepoRoot 'target'
$radio = Join-Path $target 'release/radio.exe'
$asrPython = Join-Path $OutRoot 'asr/Scripts/python.exe'

function Write-BatchLog([string]$Message) {
    Add-Content -LiteralPath $log -Value "$([DateTimeOffset]::UtcNow.ToString('o')) $Message"
}

function Enter-GpuLock {
    if ([IO.File]::Exists($gpuLock) -and
        [datetime]::UtcNow - [IO.File]::GetLastWriteTimeUtc($gpuLock) -ge [timespan]::FromHours(1)) {
        try {
            # An open render lock cannot be acquired here. FileShare.Delete also
            # allows deletion while this handle excludes another writer.
            $stale = [IO.File]::Open($gpuLock, 'Open', 'ReadWrite', 'Delete')
            try {
                if ([datetime]::UtcNow - [IO.File]::GetLastWriteTimeUtc($gpuLock) -ge [timespan]::FromHours(1)) {
                    [IO.File]::Delete($gpuLock)
                }
            } finally { $stale.Dispose() }
        } catch [IO.IOException] {
            if ([IO.File]::Exists($gpuLock)) { return $null }
        }
    }
    try {
        return [IO.File]::Open($gpuLock, 'CreateNew', 'ReadWrite', 'None')
    } catch [IO.IOException] {
        if ([IO.File]::Exists($gpuLock)) { return $null }
        throw
    }
}

function Invoke-Radio([string]$Report, [string[]]$Arguments) {
    & $radio @Arguments --json > $Report 2>> $log
    $code = $LASTEXITCODE
    if ($code -gt 1 -or ($code -eq 1 -and $Arguments[0] -eq 'package')) {
        throw "radio $($Arguments[0]) exited $code. See $Report and $log."
    }
    return (Get-Content -LiteralPath $Report -Raw | ConvertFrom-Json -AsHashtable)
}

function Add-LedgerRow($Row) {
    Add-Content -LiteralPath $ledger -Value (ConvertTo-Json -InputObject $Row -Compress -Depth 8)
}

New-Item -ItemType Directory -Force -Path $batches | Out-Null
try {
    $batchLock = [IO.File]::Open((Join-Path $batches '.batch.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
} catch [IO.IOException] {
    if ($_.Exception.HResult -ne -2147024864) { throw }
    Write-BatchLog 'Another batch owns this output directory.'
    Write-Output 'Another batch owns this output directory.'
    exit 0
}

Push-Location -LiteralPath $RepoRoot
try {
    $gpu = Enter-GpuLock
    if (!$gpu) {
        Write-BatchLog "GPU lock held at $gpuLock. Skipping this hour."
        Write-Output "GPU lock held at $gpuLock. Skipping this hour."
        exit 0
    }
    $monitor = $null
    $gpuCsv = Join-Path $batches "$stamp.vram.csv"
    try {
        $branch = (git branch --show-current)
        $commit = (git rev-parse HEAD)
        $tag = [Text.Encoding]::UTF8.GetBytes("$branch $($started.ToString('o')) PID $PID")
        $gpu.Write($tag, 0, $tag.Length)
        $gpu.Flush()
        $dirty = [bool](git status --porcelain)
        Write-BatchLog "Building $branch $commit from $RepoRoot (working tree changes: $dirty)"
        & cargo build --release -p radio_cli --target-dir $target >> $log 2>&1
        if ($LASTEXITCODE -ne 0) { throw "Release build failed. See $log." }
        $monitor = Start-Process nvidia-smi -ArgumentList @(
            '--query-gpu=memory.used,utilization.gpu', '--format=csv,noheader,nounits', '-l', '1'
        ) -RedirectStandardOutput $gpuCsv -RedirectStandardError (Join-Path $batches "$stamp.vram-errors.log") -PassThru -WindowStyle Hidden
        $renderArguments = @(
            'render', '--tracks', $manifest, '--playlist', $playlist,
            '--order', 'priority', '--budget-minutes', $BudgetMinutes, '--retakes', '2',
            '--cache', $cache, '--voices', (Join-Path $OutRoot 'voices.json'),
            '--server', (Join-Path $moss 'moss-tts-server.exe'),
            '--weights', (Join-Path $moss 'weights/moss-tts-v1.5-q8_0.gguf'),
            '--gpu-lock', $gpuLock, '--external-gpu-lock', '--gpu-wait-secs', '30'
        )
        if ($RetryFailed) { $renderArguments += '--retry-failed' }
        # The owner may be using the PC: never squeeze MOSS into a busy GPU.
        # GPU-only needs 14,350 MiB free (MOSS peaks at ~14,100 MiB, measured 2026-12-07); --aux-cpu (about 3x slower) needs 10,000 MiB.
        $freeMib = [int](& nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits | Select-Object -First 1)
        if ($freeMib -lt 10000) {
            Write-BatchLog "Skipped: only $freeMib MiB GPU memory free (need 10000 even with --aux-cpu)."
            exit 0
        }
        if ($freeMib -lt 14350) {
            Write-BatchLog "Only $freeMib MiB GPU memory free; rendering with --aux-cpu."
            $renderArguments += '--aux-cpu'
        }
        $previousModelCache = $env:HF_HUB_CACHE
        try {
            if (!$NoAsr -and (Test-Path -LiteralPath $asrPython -PathType Leaf)) {
                $env:HF_HUB_CACHE = Join-Path $OutRoot 'asr-models'
                $renderArguments += @('--asr-python', $asrPython)
            }
            $render = Invoke-Radio (Join-Path $batches "$stamp.render.json") $renderArguments
        } finally {
            $env:HF_HUB_CACHE = $previousModelCache
        }
    } finally {
        try {
            if ($monitor -and !$monitor.HasExited) {
                Stop-Process -InputObject $monitor -ErrorAction SilentlyContinue
            }
        } finally {
            $gpu.Dispose()
            [IO.File]::Delete($gpuLock)
        }
    }

    $fresh = @($render.clips | Where-Object { $_.sha256 -and $_.source -ne 'cache' })
    $qcPath = Join-Path $batches "$stamp.qc.json"
    $qcArguments = @('qc', '--cache', $cache, '--quarantine')
    $priorQc = Get-ChildItem -LiteralPath $batches -Filter '20*.qc.json' |
        Sort-Object Name -Descending | Select-Object -First 1
    if ($priorQc) {
        $proof = Get-Content -LiteralPath $priorQc.FullName -Raw | ConvertFrom-Json -AsHashtable -ErrorAction SilentlyContinue
        if ($proof -and $proof.Contains('clips')) {
            $qcArguments += @('--previous-report', $priorQc.FullName)
        }
    }
    $qc = Invoke-Radio $qcPath $qcArguments
    $qcFailures = @($qc.clips | Where-Object { $_.reasons.Count })
    $quarantined = @($qc.quarantined)
    $asr = $null
    $asrError = $null
    $asrIds = @($fresh | Where-Object { $_.id -notin $quarantined } | ForEach-Object { $_.id })
    if (!$NoAsr -and $asrIds.Count -and (Test-Path -LiteralPath $asrPython -PathType Leaf)) {
        $idFile = Join-Path $batches "$stamp.asr-ids.txt"
        Set-Content -LiteralPath $idFile -Value $asrIds
        $previousModelCache = $env:HF_HUB_CACHE
        try {
            $env:HF_HUB_CACHE = Join-Path $OutRoot 'asr-models'
            $asr = Invoke-Radio (Join-Path $batches "$stamp.asr.json") @(
                'qc', '--cache', $cache, '--segments-file', $idFile,
                '--asr', '--asr-python', $asrPython, '--asr-max-seconds', $AsrSeconds,
                '--quarantine'
            )
            $qcFailures += @($asr.clips | Where-Object { $_.reasons.Count })
            $quarantined += @($asr.quarantined)
        } catch {
            if ($AsrSeconds -eq 0) { throw }
            $asrError = $_.Exception.Message
            Write-BatchLog $asrError
        } finally {
            $env:HF_HUB_CACHE = $previousModelCache
        }
    } elseif (!$NoAsr -and $asrIds.Count) {
        $asrError = "ASR environment missing at $asrPython."
        Write-BatchLog $asrError
        if ($AsrSeconds -eq 0) { throw $asrError }
    }

    $package = Invoke-Radio (Join-Path $batches "$stamp.package.json") @(
        'package', '--cache', $cache, '--out', $bundle, '--tracks-from', $manifest,
        '--playlist', $playlist, '--station', 'es', '--station', 'en', '--exclude-news', '--qc-report', $qcPath
    )
    $missing = [System.Collections.Generic.HashSet[string]]::new([string[]]$package.missing_clips)
    $produced = @($fresh | Where-Object { !$missing.Contains($_.id) })
    $failed = @($render.clips | Where-Object { $_.source -eq 'failed' })
    $skipped = @($render.clips | Where-Object { $_.source -eq 'skipped_failed' })
    $reused = @($render.clips | Where-Object { $_.source -eq 'cache' })
    $retaken = @($render.clips | Where-Object { $_.attempts -gt 1 })
    $remaining = @($render.clips | Where-Object { $missing.Contains($_.id) })
    $remainingSeconds = ($remaining | Measure-Object expected_duration_s -Sum).Sum
    $audioSeconds = ($produced | Measure-Object duration_ms -Sum).Sum / 1000
    $renderSeconds = ($fresh | Measure-Object elapsed_s -Sum).Sum
    $rawAudioSeconds = ($fresh | Measure-Object duration_ms -Sum).Sum / 1000
    $vram = Get-Content -LiteralPath $gpuCsv | ForEach-Object {
        if ($_ -match '^\s*(\d+),') { [int]$Matches[1] }
    } | Measure-Object -Maximum

    $groups = foreach ($group in ($render.clips | Group-Object station,tier)) {
        $doneCount = 0
        $newCount = 0
        $failedCount = 0
        $freshCount = 0
        $reusedCount = 0
        $retakenCount = 0
        $newMs = 0
        $pendingSeconds = 0.0
        foreach ($clip in $group.Group) {
            if (!$missing.Contains($clip.id)) {
                $doneCount++
                if ($clip.sha256 -and $clip.source -ne 'cache') {
                    $newCount++
                    $newMs += $clip.duration_ms
                }
            } else {
                $pendingSeconds += $clip.expected_duration_s
            }
            if ($clip.sha256 -and $clip.source -ne 'cache') { $freshCount++ }
            if ($clip.source -eq 'cache') { $reusedCount++ }
            if ($clip.attempts -gt 1) { $retakenCount++ }
            if ($clip.source -in 'failed', 'skipped_failed') { $failedCount++ }
        }
        @{
            station = $group.Group[0].station; tier = $group.Group[0].tier
            done = $doneCount; new = $newCount; remaining = $group.Count - $doneCount
            rendered = $freshCount; reused = $reusedCount; retaken = $retakenCount
            ledger_failed = $failedCount; audio_seconds_produced = $newMs / 1000
            remaining_estimated_audio_seconds = $pendingSeconds
        }
    }
    $ended = [DateTimeOffset]::UtcNow
    $wallSeconds = ($ended - $started).TotalSeconds
    $rate = $audioSeconds / $wallSeconds
    $row = [ordered]@{
        start = $started.ToString('o'); end = $ended.ToString('o'); commit = $commit; worktree_dirty = $dirty
        wall_minutes = $wallSeconds / 60; render_minutes = $render.elapsed_s / 60
        stopped = $render.stopped; rendered = $fresh.Count; reused = $reused.Count
        failed = $failed.Count; skipped_failed = $skipped.Count; retaken = $retaken.Count
        new_bundle_segments = $produced.Count; audio_seconds_produced = $audioSeconds
        rendered_audio_seconds = $rawAudioSeconds
        audio_minutes_per_wall_minute = $rate
        rtf = if ($rawAudioSeconds) { $renderSeconds / $rawAudioSeconds } else { $null }
        peak_vram_mib = $vram.Maximum; by_station_and_tier = @($groups)
        remaining_segments = $remaining.Count; remaining_estimated_audio_seconds = $remainingSeconds
        projected_hours = if ($rate) { $remainingSeconds / $rate / 3600 } else { $null }
        qc_checked = $qc.clips.Count; qc_reused = [int]$qc.reused; qc_failures = $qcFailures.Count
        asr_checked = [int]$asr.asr_checked; asr_pending = $asrIds.Count - [int]$asr.asr_checked
        asr_error = $asrError; quarantined = @($quarantined | Sort-Object -Unique).Count
        bundle_clips = $package.clips; bundle_bytes = $package.bundle_bytes
        log = $log
    }
    Add-LedgerRow $row
    Write-Output ("Rendered {0}, reused {1}, failed {2}, retaken {3} in {4:N1} min." -f $row.rendered,$row.reused,$row.failed,$row.retaken,$row.wall_minutes)
    Write-Output ("Bundled {0} clips ({1:N2} MiB). {2:N2} audio min/wall min. QC flagged {3}." -f $row.bundle_clips,($row.bundle_bytes / 1MB),$rate,$row.qc_failures)
    $eta = if ($null -eq $row.projected_hours) { 'unavailable' } else { '{0:N1} h' -f $row.projected_hours }
    Write-Output ("{0} segments remaining ({1} in the failure ledger). ETA {2}. Log {3}" -f $remaining.Count,($failed.Count + $skipped.Count),$eta,$log)
} catch {
    Write-BatchLog $_.Exception.Message
    Add-LedgerRow @{
        start = $started.ToString('o'); end = [DateTimeOffset]::UtcNow.ToString('o')
        error = $_.Exception.Message; log = $log
    }
    throw
} finally {
    Pop-Location
    $batchLock.Dispose()
}
