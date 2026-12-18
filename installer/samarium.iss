; Samarium Browser — Inno Setup Windows Installer Script
; Compile with Inno Setup 6 (iscc.exe installer\samarium.iss)

[Setup]
AppId={{B8F5C321-0A64-5D2C-9E72-SAMARIUM0101}
AppName=Samarium Browser
AppVersion=1.0.1
AppPublisher=Samarium Contributors
DefaultDirName={localappdata}\Samarium
DefaultGroupName=Samarium Browser
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=Samarium-Setup-1.0.1
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "C:\Users\Farid\AppData\Local\aether-target\release\samarium.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\samarium.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Samarium Browser"; Filename: "{app}\samarium.exe"
Name: "{autodesktop}\Samarium Browser"; Filename: "{app}\samarium.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\samarium.exe"; Description: "{cm:LaunchProgram,Samarium Browser}"; Flags: nowait postinstall skipifsilent
