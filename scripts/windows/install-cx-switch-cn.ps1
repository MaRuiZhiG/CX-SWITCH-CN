param(
    [string]$InstallRoot = (Join-Path $env:LOCALAPPDATA 'Programs\CX-SWITCH-CN'),
    [switch]$NoLaunch
)

$ErrorActionPreference = 'Stop'

function New-AppShortcut {
    param(
        [Parameter(Mandatory = $true)]
        [string]$ShortcutPath,
        [Parameter(Mandatory = $true)]
        [string]$TargetPath,
        [Parameter(Mandatory = $true)]
        [string]$WorkingDirectory
    )

    $shell = New-Object -ComObject WScript.Shell
    $shortcut = $shell.CreateShortcut($ShortcutPath)
    $shortcut.TargetPath = $TargetPath
    $shortcut.WorkingDirectory = $WorkingDirectory
    $shortcut.IconLocation = $TargetPath
    $shortcut.Save()
}

function Ensure-Directory {
    param([string]$Path)

    if (-not (Test-Path -LiteralPath $Path)) {
        New-Item -ItemType Directory -Path $Path -Force | Out-Null
    }
}

$payloadDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$sourceExe = Join-Path $payloadDir 'cx-switch-cn.exe'
$sourceUninstaller = Join-Path $payloadDir 'uninstall-cx-switch-cn.ps1'
$sourceIcon = Join-Path $payloadDir 'app-icon.ico'

if (-not (Test-Path -LiteralPath $sourceExe)) {
    throw "Install source not found: $sourceExe"
}

$running = Get-Process -Name 'cx-switch-cn' -ErrorAction SilentlyContinue
if ($running) {
    throw 'CX-SWITCH-CN is currently running. Close it before installing.'
}

Ensure-Directory -Path $InstallRoot

$targetExe = Join-Path $InstallRoot 'cx-switch-cn.exe'
$targetUninstaller = Join-Path $InstallRoot 'uninstall-cx-switch-cn.ps1'
$targetIcon = Join-Path $InstallRoot 'app-icon.ico'

Copy-Item -LiteralPath $sourceExe -Destination $targetExe -Force
Copy-Item -LiteralPath $sourceUninstaller -Destination $targetUninstaller -Force
if (Test-Path -LiteralPath $sourceIcon) {
    Copy-Item -LiteralPath $sourceIcon -Destination $targetIcon -Force
}

$desktopShortcut = Join-Path ([Environment]::GetFolderPath('Desktop')) 'CX-SWITCH-CN.lnk'
$startMenuDir = Join-Path ([Environment]::GetFolderPath('Programs')) 'CX-SWITCH-CN'
$startMenuShortcut = Join-Path $startMenuDir 'CX-SWITCH-CN.lnk'

Ensure-Directory -Path $startMenuDir

New-AppShortcut -ShortcutPath $desktopShortcut -TargetPath $targetExe -WorkingDirectory $InstallRoot
New-AppShortcut -ShortcutPath $startMenuShortcut -TargetPath $targetExe -WorkingDirectory $InstallRoot

$shell = New-Object -ComObject WScript.Shell
foreach ($shortcutPath in @($desktopShortcut, $startMenuShortcut)) {
    $shortcut = $shell.CreateShortcut($shortcutPath)
    $shortcut.IconLocation = if (Test-Path -LiteralPath $targetIcon) { $targetIcon } else { $targetExe }
    $shortcut.Save()
}

$version = [System.Diagnostics.FileVersionInfo]::GetVersionInfo($targetExe).ProductVersion
if ([string]::IsNullOrWhiteSpace($version)) {
    $version = '3.15.0'
}

$uninstallKeyPath = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\CX-SWITCH-CN'
if (-not (Test-Path -LiteralPath $uninstallKeyPath)) {
    New-Item -Path $uninstallKeyPath -Force | Out-Null
}

$uninstallCommand = "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$targetUninstaller`""

Set-ItemProperty -Path $uninstallKeyPath -Name 'DisplayName' -Value 'CX-SWITCH-CN'
Set-ItemProperty -Path $uninstallKeyPath -Name 'DisplayVersion' -Value $version
Set-ItemProperty -Path $uninstallKeyPath -Name 'Publisher' -Value 'CX-SWITCH-CN'
Set-ItemProperty -Path $uninstallKeyPath -Name 'InstallLocation' -Value $InstallRoot
Set-ItemProperty -Path $uninstallKeyPath -Name 'DisplayIcon' -Value $(if (Test-Path -LiteralPath $targetIcon) { $targetIcon } else { $targetExe })
Set-ItemProperty -Path $uninstallKeyPath -Name 'UninstallString' -Value $uninstallCommand
Set-ItemProperty -Path $uninstallKeyPath -Name 'QuietUninstallString' -Value $uninstallCommand
Set-ItemProperty -Path $uninstallKeyPath -Name 'NoModify' -Value 1 -Type DWord
Set-ItemProperty -Path $uninstallKeyPath -Name 'NoRepair' -Value 1 -Type DWord

Write-Host "Installed to: $InstallRoot"
Write-Host "Desktop shortcut: $desktopShortcut"
Write-Host "Start menu shortcut: $startMenuShortcut"

if (-not $NoLaunch) {
    Start-Process -FilePath $targetExe -WorkingDirectory $InstallRoot
}
