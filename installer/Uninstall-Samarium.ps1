# Samarium Browser — Native Windows Uninstaller
$ErrorActionPreference = "SilentlyContinue"
$InstallDir = Join-Path $env:LOCALAPPDATA "Samarium"

Stop-Process -Name samarium -Force
Remove-Item -Path (Join-Path ([Environment]::GetFolderPath("Desktop")) "Samarium Browser.lnk") -Force
Remove-Item -Path (Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Samarium Browser") -Recurse -Force
Remove-Item -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\SamariumBrowser" -Recurse -Force
Remove-Item -Path $InstallDir -Recurse -Force

Write-Host "Samarium Browser has been uninstalled." -ForegroundColor Yellow
