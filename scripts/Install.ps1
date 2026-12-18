#Requires -Version 5.1
[CmdletBinding()]
param(
    [string]$LightWallpaper = "$env:WINDIR\Web\Wallpaper\Windows\img0.jpg",
    [string]$DarkWallpaper = "$env:WINDIR\Web\Wallpaper\Windows\img19.jpg",
    [string]$Executable = (Join-Path $PSScriptRoot 'Sync-ThemeWallpaper.exe'),
    [switch]$Update,
    [switch]$Preview
)
$ErrorActionPreference = 'Stop'
$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$task = @{TaskName='ThemeWallpaperSync';TaskPath='\AutomaticDarkColor\'}
$exe = (Get-Item -LiteralPath $Executable -ErrorAction Stop).FullName
if ([IO.Path]::GetFileName($exe) -ne 'Sync-ThemeWallpaper.exe') {throw 'Unexpected executable name.'}
$light = (Get-Item -LiteralPath $LightWallpaper).FullName
$dark = (Get-Item -LiteralPath $DarkWallpaper).FullName
foreach ($file in @($light,$dark)) {
    if (!(Test-Path -LiteralPath $file -PathType Leaf) -or [IO.Path]::GetExtension($file) -notin @('.jpg','.jpeg','.png','.bmp')) {throw "Invalid image: $file"}
}
$arguments = '-LightWallpaper "{0}" -DarkWallpaper "{1}"' -f $light,$dark
if ($Preview) { Write-Output ('"{0}" {1}' -f $exe,$arguments);return }
$tasks = Get-ScheduledTask | Where-Object TaskName -in @($task.TaskName,'AutomaticDarkColor-Full')
if ($tasks | Where-Object { $_.TaskName -eq 'AutomaticDarkColor-Full' -and $_.Settings.Enabled }) { throw 'Turn off Full auto-start first.' }
$existing = $tasks | Where-Object { $_.TaskName -eq $task.TaskName -and $_.TaskPath -eq $task.TaskPath }
$action = New-ScheduledTaskAction -Execute $exe -Argument $arguments
if ($existing) {
    if (!$Update) {throw 'This task exists. Pass -Update to change the arguments of the same installation.'}
    if ($existing.Actions.Count -ne 1 -or $existing.Actions[0].Execute -ne $exe -or $existing.Principal.UserId -notin @($identity.Name,$identity.User.Value,$env:USERNAME)) {throw 'Another installation owns this task.'}
    if (!$existing.Settings.Enabled) {throw 'Task disabled. Enable it in Task Scheduler first.'}
    if ($existing.State -eq 'Running') { Stop-ScheduledTask @task; Start-Sleep -Milliseconds 800 }
    try {Set-ScheduledTask @task -Action $action | Out-Null}
    catch {if ($existing.State -eq 'Running') { Start-ScheduledTask @task };throw}
} else {
    $trigger=New-ScheduledTaskTrigger -AtLogOn -User $identity.Name
    $principal=New-ScheduledTaskPrincipal -UserId $identity.Name -LogonType Interactive -RunLevel Limited
    $settings=New-ScheduledTaskSettingsSet -ExecutionTimeLimit ([TimeSpan]::Zero) -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -MultipleInstances IgnoreNew -StartWhenAvailable -RestartCount 3 -RestartInterval (New-TimeSpan -Minutes 1)
    Register-ScheduledTask @task -Action $action -Trigger $trigger -Principal $principal -Settings $settings -Description 'AutomaticDarkColor Lite' | Out-Null
}
Start-ScheduledTask @task
Start-Sleep -Seconds 2
if ((Get-ScheduledTask @task).State -ne 'Running') {throw 'Worker did not stay running. Check for another instance.'}
Write-Output 'AutomaticDarkColor Lite is running.'
