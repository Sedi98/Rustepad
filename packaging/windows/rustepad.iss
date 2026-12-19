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
ChangesEnvironment=yes
ChangesAssociations=no

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; Flags: unchecked
Name: "contextmenu"; Description: "Add ""Open with Rustepad"" to the file &context menu"
Name: "addtopath"; Description: "Add Rustepad to &PATH (run ""rustepad"" from the terminal)"

[Files]
Source: "..\..\target\release\rustepad.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Rustepad"; Filename: "{app}\rustepad.exe"
Name: "{autodesktop}\Rustepad"; Filename: "{app}\rustepad.exe"; Tasks: desktopicon

[Registry]
; HKA = HKLM for an all-users install, HKCU for a per-user install.
Root: HKA; Subkey: "Software\Classes\*\shell\OpenWithRustepad"; ValueType: string; ValueName: ""; ValueData: "Open with Rustepad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\*\shell\OpenWithRustepad"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\rustepad.exe"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\*\shell\OpenWithRustepad\command"; ValueType: string; ValueName: ""; ValueData: """{app}\rustepad.exe"" ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "{code:GetEnvKey}"; ValueType: expandsz; ValueName: "Path"; ValueData: "{olddata};{app}"; Tasks: addtopath; Check: NeedsAddPath(ExpandConstant('{app}'))

[Run]
Filename: "{app}\rustepad.exe"; Description: "Launch Rustepad"; Flags: nowait postinstall skipifsilent

[Code]
function GetEnvKey(Param: string): string;
begin
  if IsAdminInstallMode then
    Result := 'SYSTEM\CurrentControlSet\Control\Session Manager\Environment'
  else
    Result := 'Environment';
end;

function EnvRoot: Integer;
begin
  if IsAdminInstallMode then
    Result := HKEY_LOCAL_MACHINE
  else
    Result := HKEY_CURRENT_USER;
end;

function NeedsAddPath(Dir: string): Boolean;
var
  OrigPath: string;
begin
  if not RegQueryStringValue(EnvRoot, GetEnvKey(''), 'Path', OrigPath) then
  begin
    Result := True;
    exit;
  end;
  Result := Pos(';' + Uppercase(Dir) + ';', ';' + Uppercase(OrigPath) + ';') = 0;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  OrigPath, Dir: string;
  P: Integer;
begin
  if CurUninstallStep <> usPostUninstall then exit;
  if not RegQueryStringValue(EnvRoot, GetEnvKey(''), 'Path', OrigPath) then exit;
  Dir := ExpandConstant('{app}');
  P := Pos(';' + Uppercase(Dir) + ';', ';' + Uppercase(OrigPath) + ';');
  if P = 0 then exit;
  // P indexes into the ';'-padded string, so it is the 1-based start of Dir in OrigPath.
  Delete(OrigPath, P, Length(Dir) + 1);
  if (Length(OrigPath) > 0) and (OrigPath[Length(OrigPath)] = ';') then
    Delete(OrigPath, Length(OrigPath), 1);
  RegWriteExpandStringValue(EnvRoot, GetEnvKey(''), 'Path', OrigPath);
end;
