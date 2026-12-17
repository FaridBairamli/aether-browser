# Aether Browser — Native Windows Installer (No Admin Required)
# Installs Aether to %LOCALAPPDATA%\Aether, creates Start Menu & Desktop shortcuts,
# and registers an uninstaller in Windows Apps & Features.

param(
    [string]$SourceExe = ""
)

$ErrorActionPreference = "Stop"
$AppName = "Aether Browser"
$AppVersion = "0.4.4"
$InstallDir = Join-Path $env:LOCALAPPDATA "Aether"

if ([string]::IsNullOrWhiteSpace($SourceExe)) {
    $candidates = @(
        (Join-Path $PSScriptRoot "aether.exe"),
        "C:\Users\Farid\AppData\Local\aether-target\release\aether.exe",
        (Join-Path $PSScriptRoot "..\dist\Aether-0.4.4-win64\aether.exe")
    )
    foreach ($c in $candidates) {
        if (Test-Path $c) { $SourceExe = $c; break }
    }
}

if (-not (Test-Path $SourceExe)) {
    Write-Error "Could not locate aether.exe. Build it first with: cargo build --release -p browser-app"
    exit 1
}

Write-Host "Installing $AppName v$AppVersion to $InstallDir ..." -ForegroundColor Cyan
Stop-Process -Name aether -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
Copy-Item -Path $SourceExe -Destination (Join-Path $InstallDir "aether.exe") -Force
Copy-Item -Path (Join-Path $PSScriptRoot "Uninstall-Aether.ps1") -Destination (Join-Path $InstallDir "Uninstall-Aether.ps1") -Force

$TargetExe = Join-Path $InstallDir "aether.exe"
$WshShell = New-Object -ComObject WScript.Shell

# Desktop Shortcut
$DesktopLink = Join-Path ([Environment]::GetFolderPath("Desktop")) "Aether Browser.lnk"
$sc = $WshShell.CreateShortcut($DesktopLink)
$sc.TargetPath = $TargetExe
$sc.WorkingDirectory = $InstallDir
$sc.Description = "Aether Pure-Rust Desktop Browser"
$sc.Save()

# Start Menu Shortcut
$StartDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Aether Browser"
New-Item -ItemType Directory -Force -Path $StartDir | Out-Null
$StartLink = Join-Path $StartDir "Aether Browser.lnk"
$sc2 = $WshShell.CreateShortcut($StartLink)
$sc2.TargetPath = $TargetExe
$sc2.WorkingDirectory = $InstallDir
$sc2.Description = "Aether Pure-Rust Desktop Browser"
$sc2.Save()

# Register in Windows Add/Remove Programs (Current User)
$RegPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\AetherBrowser"
New-Item -Path $RegPath -Force | Out-Null
Set-ItemProperty -Path $RegPath -Name "DisplayName" -Value $AppName
Set-ItemProperty -Path $RegPath -Name "DisplayVersion" -Value $AppVersion
Set-ItemProperty -Path $RegPath -Name "Publisher" -Value "Aether Contributors"
Set-ItemProperty -Path $RegPath -Name "InstallLocation" -Value $InstallDir
Set-ItemProperty -Path $RegPath -Name "DisplayIcon" -Value $TargetExe
Set-ItemProperty -Path $RegPath -Name "UninstallString" -Value "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$InstallDir\Uninstall-Aether.ps1`""
Set-ItemProperty -Path $RegPath -Name "NoModify" -Value 1 -Type DWord
Set-ItemProperty -Path $RegPath -Name "NoRepair" -Value 1 -Type DWord

Write-Host "Installed $AppName successfully! Launch it from your Desktop or Start Menu." -ForegroundColor Green
