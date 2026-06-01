param(
    [string]$InstallRoot = (Join-Path $env:LOCALAPPDATA 'Programs\CX-SWITCH-CN')
)

$ErrorActionPreference = 'Stop'

$resolvedRoot = [System.IO.Path]::GetFullPath($InstallRoot)
$expectedRoot = [System.IO.Path]::GetFullPath((Join-Path $env:LOCALAPPDATA 'Programs\CX-SWITCH-CN'))

if ($resolvedRoot -ne $expectedRoot) {
    throw "Refusing to remove unexpected directory: $resolvedRoot"
}

$running = Get-Process -Name 'cx-switch-cn' -ErrorAction SilentlyContinue
if ($running) {
    $running | Stop-Process -Force
}

$desktopShortcut = Join-Path ([Environment]::GetFolderPath('Desktop')) 'CX-SWITCH-CN.lnk'
$startMenuDir = Join-Path ([Environment]::GetFolderPath('Programs')) 'CX-SWITCH-CN'

if (Test-Path -LiteralPath $desktopShortcut) {
    Remove-Item -LiteralPath $desktopShortcut -Force
}

if (Test-Path -LiteralPath $startMenuDir) {
    Remove-Item -LiteralPath $startMenuDir -Recurse -Force
}

$uninstallKeyPath = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\CX-SWITCH-CN'
if (Test-Path -LiteralPath $uninstallKeyPath) {
    Remove-Item -LiteralPath $uninstallKeyPath -Recurse -Force
}

if (Test-Path -LiteralPath $resolvedRoot) {
    Remove-Item -LiteralPath $resolvedRoot -Recurse -Force
}

Write-Host "Uninstalled: $resolvedRoot"
