# Aether Browser — Native Windows Uninstaller
$ErrorActionPreference = "SilentlyContinue"
$InstallDir = Join-Path $env:LOCALAPPDATA "Aether"

Stop-Process -Name aether -Force
Remove-Item -Path (Join-Path ([Environment]::GetFolderPath("Desktop")) "Aether Browser.lnk") -Force
Remove-Item -Path (Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Aether Browser") -Recurse -Force
Remove-Item -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\AetherBrowser" -Recurse -Force
Remove-Item -Path $InstallDir -Recurse -Force

Write-Host "Aether Browser has been uninstalled." -ForegroundColor Yellow
