---
name: aether-build-release
description: >-
  Build, test, package, tag, and publish a versioned Windows release of Aether Browser
  (v0.4.x / v0.5.0) while preserving older releases, updating WORKLOG.md, and pushing
  detailed commits to GitHub.
---

# Aether Browser — Build & Release Skill

Use this skill whenever preparing a new update or versioned release of Aether Browser.

## 1. Bump Semantic Version
Update the version string (e.g., `0.4.4`) in:
1. `Cargo.toml` (`[workspace.package] version = "X.Y.Z"`) — `browser-ai` `/health` and MCP `initialize` automatically pick this up via `env!("CARGO_PKG_VERSION")`.
2. `installer/aether.iss` (`AppVersion=X.Y.Z`, `OutputBaseFilename=Aether-Setup-X.Y.Z`).
3. `installer/Install-Aether.ps1` (`$AppVersion = "X.Y.Z"` and `Aether-X.Y.Z-win64\aether.exe`).
4. `README.md` (top release badge).

## 2. Test & Compile Release (PowerShell 5.1)
Remember: `.cargo/config.toml` builds to `C:/Users/Farid/AppData/Local/aether-target` (~50–90s release build).
```powershell
Stop-Process -Name aether -Force -ErrorAction SilentlyContinue
cargo test --workspace
if ($LASTEXITCODE -eq 0) { cargo build --release -p browser-app }
```
Verify **all unit tests pass** and **0 compiler warnings**.

## 3. Package & Verify Live Binary
Never delete older `dist\Aether-*-win64` directories or zips.
```powershell
$ver = "X.Y.Z"
$exe = "C:\Users\Farid\AppData\Local\aether-target\release\aether.exe"
$distDir = "G:\My Drive\Browser\dist\Aether-$ver-win64"
$zipPath = "G:\My Drive\Browser\dist\Aether-$ver-win64.zip"
New-Item -ItemType Directory -Force -Path $distDir | Out-Null
Copy-Item $exe "$distDir\aether.exe" -Force
Copy-Item "G:\My Drive\Browser\assets\aether.ico" "$distDir\aether.ico" -Force
Copy-Item "G:\My Drive\Browser\installer\Install-Aether.ps1" "$distDir\Install-Aether.ps1" -Force
Copy-Item "G:\My Drive\Browser\installer\Uninstall-Aether.ps1" "$distDir\Uninstall-Aether.ps1" -Force
Copy-Item "G:\My Drive\Browser\README.md" "$distDir\README.md" -Force
if (Test-Path $zipPath) { Remove-Item $zipPath -Force }
Compress-Archive -Path "$distDir\*" -DestinationPath $zipPath -CompressionLevel Optimal
if (Test-Path "$env:LOCALAPPDATA\Aether") { Copy-Item $exe "$env:LOCALAPPDATA\Aether\aether.exe" -Force }
Start-Process -FilePath $exe
Start-Sleep -Seconds 3
Invoke-RestMethod -Uri "http://127.0.0.1:47777/health" -TimeoutSec 5
```

## 4. Update `WORKLOG.md`, Commit, Tag & Push
1. Append a concise technical engineering entry (What, Where, Why, Verification) to `WORKLOG.md` — **never include chat transcripts**.
2. Write a **detailed multi-line commit message** to a scratch file and commit via `git commit -F <file>`.
3. Create an annotated tag `git tag -a vX.Y.Z -m "..."` and run `git push origin main --tags`.

## 5. Publish GitHub Release
Stage `Aether-X.Y.Z-win64.zip` into `<ArtifactDir>/browser_sandbox/uploads/Aether-X.Y.Z-win64.zip` and use the browser subagent to publish a new GitHub Release at `https://github.com/FaridBairamli/aether-browser/releases/new?tag=vX.Y.Z` (leaving all older releases intact).
