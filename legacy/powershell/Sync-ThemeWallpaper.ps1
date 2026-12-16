#Requires -Version 5.1
<#
.SYNOPSIS
    Selects a desktop wallpaper based on the current Windows system color mode.
.DESCRIPTION
    Applies a wallpaper at startup and waits for Windows registry notifications
    to detect changes to the current user's SystemUsesLightTheme setting.
    Use -Preview to validate the paths and show which wallpaper would be applied.
.EXAMPLE
    .\Sync-ThemeWallpaper.ps1 -LightWallpaper 'D:\Wallpapers\light.jpg' -DarkWallpaper 'D:\Wallpapers\dark.jpg' -Preview
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [ValidateNotNullOrEmpty()]
    [string]$LightWallpaper,

    [Parameter(Mandatory)]
    [ValidateNotNullOrEmpty()]
    [string]$DarkWallpaper,

    [switch]$Preview
)

$ErrorActionPreference = 'Stop'
$themeKeyPath = 'Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'

function Resolve-WallpaperFile([string]$Path) {
    $file = Get-Item -LiteralPath $Path
    if ($file -isnot [System.IO.FileInfo]) {
        throw "Wallpaper must be a file: $Path"
    }
    return $file.FullName
}

function Get-SystemColorMode {
    $registryPath = "HKEY_CURRENT_USER\$themeKeyPath"
    $value = [Microsoft.Win32.Registry]::GetValue($registryPath, 'SystemUsesLightTheme', $null)
    switch ($value) {
        0 { return 'Dark' }
        1 { return 'Light' }
        default { throw 'Windows system color mode is unavailable. In Light Switch, enable System under Apply dark mode to.' }
    }
}

$wallpapers = @{
    Light = Resolve-WallpaperFile $LightWallpaper
    Dark = Resolve-WallpaperFile $DarkWallpaper
}

if (-not ('ThemeWallpaperSync.RegistryNotification' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Threading;
using Microsoft.Win32;
using Microsoft.Win32.SafeHandles;

namespace ThemeWallpaperSync
{
    public static class RegistryNotification
    {
        private const uint NotifyValueChanges = 0x00000004;
        private const uint ThreadAgnostic = 0x10000000;

        [DllImport("advapi32.dll", ExactSpelling = true)]
        private static extern int RegNotifyChangeKeyValue(
            SafeRegistryHandle key,
            [MarshalAs(UnmanagedType.Bool)] bool watchSubtree,
            uint filter,
            SafeWaitHandle signal,
            [MarshalAs(UnmanagedType.Bool)] bool asynchronous);

        public static void Arm(RegistryKey key, AutoResetEvent signal)
        {
            int result = RegNotifyChangeKeyValue(
                key.Handle, false, NotifyValueChanges | ThreadAgnostic, signal.SafeWaitHandle, true);
            if (result != 0)
                throw new Win32Exception(result);
        }
    }

    [ComImport]
    [Guid("B92B56A9-8B55-4E14-9A89-0199BBB6F93B")]
    [InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    internal interface IDesktopWallpaper
    {
        void SetWallpaper(
            [MarshalAs(UnmanagedType.LPWStr)] string monitorId,
            [MarshalAs(UnmanagedType.LPWStr)] string wallpaper);
    }

    public static class Desktop
    {
        public static void SetWallpaper(string path)
        {
            var classId = new Guid("C2CF3110-460E-4FC1-B9D0-8A1C0C9CC4BD");
            var instance = Activator.CreateInstance(Type.GetTypeFromCLSID(classId, true));
            try
            {
                // A null monitor ID applies the image to all connected monitors.
                ((IDesktopWallpaper)instance).SetWallpaper(null, path);
            }
            finally
            {
                Marshal.ReleaseComObject(instance);
            }
        }
    }
}
'@
}

if ($Preview) {
    $mode = Get-SystemColorMode
    [pscustomobject]@{
        SystemMode = $mode
        Wallpaper = $wallpapers[$mode]
    }
    return
}

$lastAppliedMode = $null
$lastWarning = $null
$themeKey = $null
$notificationArmed = $false
$changeSignal = [System.Threading.AutoResetEvent]::new($false)
try {
    while ($true) {
        $waitMilliseconds = [System.Threading.Timeout]::Infinite
        try {
            if (-not $notificationArmed) {
                if ($null -eq $themeKey) {
                    $themeKey = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($themeKeyPath)
                    if ($null -eq $themeKey) {
                        throw 'Windows theme registry key is unavailable.'
                    }
                }

                # Arm before reading so a change during the update is also detected.
                [ThemeWallpaperSync.RegistryNotification]::Arm($themeKey, $changeSignal)
                $notificationArmed = $true
            }

            $mode = Get-SystemColorMode
            if ($mode -ne $lastAppliedMode) {
                $path = $wallpapers[$mode]
                [ThemeWallpaperSync.Desktop]::SetWallpaper($path)
                $lastAppliedMode = $mode
                Write-Verbose "Applied $mode wallpaper: $path"
            }
            $lastWarning = $null
        }
        catch {
            if (-not $notificationArmed -and $null -ne $themeKey) {
                $themeKey.Dispose()
                $themeKey = $null
                [void]$changeSignal.Reset()
            }

            $lastAppliedMode = $null
            $message = $_.Exception.Message
            if ($message -ne $lastWarning) {
                Write-Warning $message
                $lastWarning = $message
            }
            $waitMilliseconds = 10000
        }

        # A registration delivers one notification. Timeouts only retry errors.
        if ($changeSignal.WaitOne($waitMilliseconds)) {
            $notificationArmed = $false
        }
    }
}
finally {
    if ($null -ne $themeKey) {
        $themeKey.Dispose()
    }
    $changeSignal.Dispose()
}
