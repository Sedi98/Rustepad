; Build: iscc /DAppVersion=0.1.0 packaging\windows\rustepad.iss
#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
[Setup]
AppId={{6F3C1B52-8E6E-4C57-9B4B-5A1F0E7D2A10}
AppName=Rustepad
AppVersion={#AppVersion}
AppPublisher=Sedi98
AppPublisherURL=https://github.com/Sedi98/Rustepad
DefaultDirName={autopf}\Rustepad
DefaultGroupName=Rustepad
DisableProgramGroupPage=yes
LicenseFile=..\..\LICENSE
OutputDir=..\..\dist
OutputBaseFilename=Rustepad-windows-x64-setup
Compression=lzma2
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequiredOverridesAllowed=dialog
UninstallDisplayIcon={app}\rustepad.exe

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; Flags: unchecked

[Files]
Source: "..\..\target\release\rustepad.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Rustepad"; Filename: "{app}\rustepad.exe"
Name: "{autodesktop}\Rustepad"; Filename: "{app}\rustepad.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\rustepad.exe"; Description: "Launch Rustepad"; Flags: nowait postinstall skipifsilent
