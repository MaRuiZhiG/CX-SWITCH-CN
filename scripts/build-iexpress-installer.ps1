param(
    [string]$RepoRoot = 'G:\CX\CX-SWITCH-CN\.worktrees\cx-switch-cn-isolation'
)

$ErrorActionPreference = 'Stop'

$releaseExe = Join-Path $RepoRoot 'src-tauri\target\release\cx-switch-cn.exe'
$installScript = Join-Path $RepoRoot 'scripts\windows\install-cx-switch-cn.ps1'
$uninstallScript = Join-Path $RepoRoot 'scripts\windows\uninstall-cx-switch-cn.ps1'
$iconFile = Join-Path $RepoRoot 'src-tauri\icons\icon.ico'
$outputDir = Join-Path $RepoRoot 'dist\installers'
$payloadDir = Join-Path $RepoRoot 'dist\iexpress-payload'
$sedPath = Join-Path $RepoRoot 'dist\installers\cx-switch-cn-installer.sed'
$targetExe = Join-Path $outputDir 'CX-SWITCH-CN-Setup.exe'

foreach ($path in @($releaseExe, $installScript, $uninstallScript, $iconFile)) {
    if (-not (Test-Path -LiteralPath $path)) {
        throw "Required file is missing: $path"
    }
}

New-Item -ItemType Directory -Force -Path $outputDir | Out-Null
if (Test-Path -LiteralPath $payloadDir) {
    Remove-Item -LiteralPath $payloadDir -Recurse -Force
}
New-Item -ItemType Directory -Force -Path $payloadDir | Out-Null

Copy-Item -LiteralPath $releaseExe -Destination (Join-Path $payloadDir 'cx-switch-cn.exe') -Force
Copy-Item -LiteralPath $installScript -Destination (Join-Path $payloadDir 'install-cx-switch-cn.ps1') -Force
Copy-Item -LiteralPath $uninstallScript -Destination (Join-Path $payloadDir 'uninstall-cx-switch-cn.ps1') -Force
Copy-Item -LiteralPath $iconFile -Destination (Join-Path $payloadDir 'app-icon.ico') -Force

[string]$sedContent = @"
[Version]
Class=IEXPRESS
SEDVersion=3
[Options]
PackagePurpose=InstallApp
ShowInstallProgramWindow=1
HideExtractAnimation=1
UseLongFileName=1
InsideCompressed=0
CAB_FixedSize=0
CAB_ResvCodeSigning=0
RebootMode=N
InstallPrompt=%InstallPrompt%
DisplayLicense=%DisplayLicense%
FinishMessage=%FinishMessage%
TargetName=%TargetName%
FriendlyName=%FriendlyName%
AppLaunched=%AppLaunched%
PostInstallCmd=<None>
AdminQuietInstCmd=%AdminQuietInstCmd%
UserQuietInstCmd=%UserQuietInstCmd%
SourceFiles=SourceFiles
[Strings]
InstallPrompt=
DisplayLicense=
FinishMessage=Installation complete. If the app does not open automatically, launch CX-SWITCH-CN from the desktop or Start menu.
TargetName=$targetExe
FriendlyName=CX-SWITCH-CN Setup
AppLaunched=powershell.exe -NoProfile -ExecutionPolicy Bypass -File install-cx-switch-cn.ps1
AdminQuietInstCmd=
UserQuietInstCmd=
FILE0=cx-switch-cn.exe
FILE1=install-cx-switch-cn.ps1
FILE2=uninstall-cx-switch-cn.ps1
FILE3=app-icon.ico
[SourceFiles]
SourceFiles0=$payloadDir
[SourceFiles0]
%FILE0%=
%FILE1%=
%FILE2%=
%FILE3%=
"@

Set-Content -LiteralPath $sedPath -Value $sedContent -Encoding ASCII

$iexpress = Join-Path $env:WINDIR 'System32\iexpress.exe'
if (-not (Test-Path -LiteralPath $iexpress)) {
    throw "IExpress not found: $iexpress"
}

& $iexpress /N /Q $sedPath | Out-Null

if (-not (Test-Path -LiteralPath $targetExe)) {
    throw "Installer build failed: $targetExe"
}

Get-Item -LiteralPath $targetExe | Select-Object FullName, Length, LastWriteTime
