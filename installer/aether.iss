; Aether Browser — Inno Setup Windows Installer Script
; Compile with Inno Setup 6 (iscc.exe installer\aether.iss)

[Setup]
AppId={{A7E4B210-9F53-4C1B-8D61-AETHER030001}
AppName=Aether Browser
AppVersion=1.0.0
AppPublisher=Aether Contributors
DefaultDirName={localappdata}\Aether
DefaultGroupName=Aether Browser
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=Aether-Setup-1.0.0
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "C:\Users\Farid\AppData\Local\aether-target\release\aether.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\aether.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Aether Browser"; Filename: "{app}\aether.exe"
Name: "{autodesktop}\Aether Browser"; Filename: "{app}\aether.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\aether.exe"; Description: "{cm:LaunchProgram,Aether Browser}"; Flags: nowait postinstall skipifsilent
