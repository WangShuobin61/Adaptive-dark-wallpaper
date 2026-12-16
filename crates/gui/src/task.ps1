# Embedded in the settings app. Paths are data, never interpolated into code.
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$fullName = 'AutomaticDarkColor-Full'
$litePath = '\AutomaticDarkColor\'
$all = @(Get-ScheduledTask | Where-Object {
    ($_.TaskPath -eq '\' -and $_.TaskName -eq $fullName) -or
    ($_.TaskPath -eq $litePath -and $_.TaskName -eq 'ThemeWallpaperSync')
})
$full = $all | Where-Object TaskName -eq $fullName
$lite = $all | Where-Object TaskName -eq 'ThemeWallpaperSync'
$exe = $env:ADC_AGENT
$account = [Security.Principal.WindowsIdentity]::GetCurrent().Name
$allowed = @($account,[Security.Principal.WindowsIdentity]::GetCurrent().User.Value,$env:USERNAME)
if ($full -and ($full.Actions.Count -ne 1 -or $full.Actions[0].Execute -ne $exe -or $full.Principal.UserId -notin $allowed)) {
    throw 'Another installation owns the Full task.'
}
function Confirm-LiteTask {
    if (!$lite -or $lite.Actions.Count -ne 1 -or $lite.Principal.UserId -notin $allowed -or
        [IO.Path]::GetFileName($lite.Actions[0].Execute) -ne 'Sync-ThemeWallpaper.exe') {
        throw 'Unexpected Lite task. Please check Task Scheduler.'
    }
}
switch ($env:ADC_ACTION) {
    'query' { if ($full -and $full.Settings.Enabled) { 'on' } else { 'off' } }
    'pause' {
        Confirm-LiteTask
        if ($lite.State -ne 'Running') { throw 'Close the running Lite process first.' }
        $lite | Stop-ScheduledTask
    }
    'restore' { Confirm-LiteTask; $lite | Start-ScheduledTask }
    'install' {
        if (!(Test-Path -LiteralPath $exe -PathType Leaf)) {throw 'Worker missing'}
        $disable = $lite -and $lite.Settings.Enabled
        if ($disable) { Confirm-LiteTask }
        $action = New-ScheduledTaskAction -Execute $exe
        $trigger = New-ScheduledTaskTrigger -AtLogOn -User $account
        $principal = New-ScheduledTaskPrincipal -UserId $account -LogonType Interactive -RunLevel Limited
        $settings = New-ScheduledTaskSettingsSet -ExecutionTimeLimit ([TimeSpan]::Zero) -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -MultipleInstances IgnoreNew -StartWhenAvailable -RestartCount 3 -RestartInterval (New-TimeSpan -Minutes 1)
        $desc='AutomaticDarkColor Full'
        if ($disable -or $full.Description -eq 'AutomaticDarkColor Full (resume Lite)') { $desc+=' (resume Lite)' }
        if ($disable) { $lite | Disable-ScheduledTask | Out-Null }
        try {
            Register-ScheduledTask -TaskName $fullName -TaskPath '\' -Action $action -Trigger $trigger -Settings $settings -Principal $principal -Description $desc -Force | Out-Null
        } catch {
            if ($disable) { $lite | Enable-ScheduledTask | Out-Null }
            throw
        }
    }
    'remove' {
        if ($full) {
            if ($full.Description -eq 'AutomaticDarkColor Full (resume Lite)' -and $lite) {
                Confirm-LiteTask
                $lite | Enable-ScheduledTask | Out-Null
            }
            $full | Unregister-ScheduledTask -Confirm:$false
        }
    }
    default { throw 'Unknown operation' }
}
