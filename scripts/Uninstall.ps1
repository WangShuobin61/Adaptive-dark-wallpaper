#Requires -Version 5.1
[CmdletBinding(SupportsShouldProcess)]
param([string]$Executable = (Join-Path $PSScriptRoot 'Sync-ThemeWallpaper.exe'))
$ErrorActionPreference = 'Stop'
$task = @{TaskName='ThemeWallpaperSync';TaskPath='\AutomaticDarkColor\'}
$current = Get-ScheduledTask @task
$exe = (Get-Item -LiteralPath $Executable).FullName
$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
if ($current.Actions.Count -ne 1 -or $current.Actions[0].Execute -ne $exe -or
    [IO.Path]::GetFileName($exe) -ne 'Sync-ThemeWallpaper.exe' -or
    $current.Principal.UserId -notin @($identity.Name,$identity.User.Value,$env:USERNAME)) {
    throw 'This task belongs to a different installation.'
}
if ($PSCmdlet.ShouldProcess($exe,'Stop and unregister the Lite logon task')) {
    if ($current.State -eq 'Running') {Stop-ScheduledTask @task}
    Unregister-ScheduledTask @task -Confirm:$false
    Write-Output 'Removed the Lite task. All files were kept.'
}
