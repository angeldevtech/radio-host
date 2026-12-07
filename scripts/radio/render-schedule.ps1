#Requires -Version 7.0
[CmdletBinding(DefaultParameterSetName = 'Status')]
param(
    [Parameter(Mandatory, ParameterSetName = 'Enable')][switch]$Enable,
    [Parameter(Mandatory, ParameterSetName = 'Disable')][switch]$Disable,
    [Parameter(ParameterSetName = 'Status')][switch]$Status
)

$ErrorActionPreference = 'Stop'
$name = 'SentioRadioRender'
$checkout = '.'
$task = Get-ScheduledTask -TaskName $name -ErrorAction SilentlyContinue
if ($Disable) {
    if ($task) { Unregister-ScheduledTask -InputObject $task -Confirm:$false }
} elseif ($Enable) {
    $script = Join-Path $checkout 'scripts/radio/render-batch.ps1'
    if (!(Test-Path -LiteralPath $script -PathType Leaf)) {
        throw "The batch script is missing from $checkout."
    }
    $pwsh = (Get-Command pwsh -CommandType Application | Select-Object -First 1).Source
    $action = New-ScheduledTaskAction -Execute $pwsh -WorkingDirectory $checkout `
        -Argument "-NoProfile -NonInteractive -WindowStyle Hidden -File `"$script`""
    # Omitting repetition duration makes the hourly trigger repeat indefinitely.
    $trigger = New-ScheduledTaskTrigger -Once -At (Get-Date).AddMinutes(1) `
        -RepetitionInterval (New-TimeSpan -Hours 1)
    $settings = New-ScheduledTaskSettingsSet -MultipleInstances IgnoreNew `
        -ExecutionTimeLimit (New-TimeSpan -Hours 2) -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries
    $userName = [Security.Principal.WindowsIdentity]::GetCurrent().Name
    $principal = New-ScheduledTaskPrincipal -UserId $userName -LogonType Interactive -RunLevel Limited
    Register-ScheduledTask -TaskName $name -Action $action -Trigger $trigger `
        -Settings $settings -Principal $principal -Force | Out-Null
}
$task = Get-ScheduledTask -TaskName $name -ErrorAction SilentlyContinue
if ($task) {
    $details = Get-ScheduledTaskInfo -InputObject $task
    [pscustomobject]@{
        TaskName = $name; State = $task.State; LastRunTime = $details.LastRunTime
        NextRunTime = $details.NextRunTime; LastTaskResult = $details.LastTaskResult
    }
} else {
    Write-Output "$name is not registered."
}
