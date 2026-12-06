; Gear Programming Language - Inno Setup Installer Script
; Build: iscc installer\gear.iss

#define GearName "Gear"
#define GearVersion "0.1.0"
#define GearPublisher "Gear Contributors"

[Setup]
AppName={#GearName}
AppVersion={#GearVersion}
AppPublisher={#GearPublisher}
AppPublisherURL=https://github.com/gear-lang/gear
AppSupportURL=https://github.com/gear-lang/gear


; Default installation directory (C drive)
DefaultDirName=C:\Gear
DefaultGroupName={#GearName}

; Do not allow customizing the group name
DisableProgramGroupPage=yes

; License file shown during installation
LicenseFile=license.rtf

; Output settings
OutputDir=output
OutputBaseFilename=GearSetup-{#GearVersion}

; Compression
Compression=lzma2/ultra64
SolidCompression=yes

; Architecture
ArchitecturesInstallIn64BitMode=x64compatible
ArchitecturesAllowed=x64compatible

; UI settings
WizardStyle=modern
ShowLanguageDialog=no
LanguageDetectionMethod=none

; Uninstall settings
UninstallDisplayIcon={app}\gear.exe
UninstallDisplayName={#GearName} Programming Language

; Require admin to modify system PATH
PrivilegesRequiredOverridesAllowed=dialog
PrivilegesRequired=admin

[Files]
; Main executable (must be built with cargo build --release first)
Source: "..\target\release\gear.exe"; DestDir: "{app}"; Flags: ignoreversion

; Examples
Source: "..\examples\*.ge"; DestDir: "{app}\examples"; Flags: ignoreversion

; Documentation
Source: "..\docs\*.md"; DestDir: "{app}\docs"; Flags: ignoreversion

; License
Source: "..\LICENSE.txt"; DestDir: "{app}"; Flags: ignoreversion

; README
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Tasks]
; Task to add Gear to PATH (checked by default)
Name: "addtopath"; Description: "Add Gear to PATH (recommended)"; GroupDescription: "Environment:"

[Icons]
; Start menu shortcuts
Name: "{group}\Gear CLI"; Filename: "cmd.exe"; Parameters: "/k cd /d {app}"; Comment: "Open command prompt in Gear directory"
Name: "{group}\Uninstall Gear"; Filename: "{uninstallexe}"; Comment: "Uninstall Gear Programming Language"

; Desktop shortcut (optional)
Name: "{commondesktop}\Gear CLI"; Filename: "cmd.exe"; Parameters: "/k cd /d {app}"; Comment: "Open command prompt in Gear directory"; Tasks: addtopath

[Run]
; Post-install: verify installation
Filename: "{app}\gear.exe"; Parameters: "run examples\hello.ge"; Description: "Verify Gear installation"; Flags: postinstall skipifsilent nowait; WorkingDir: "{app}"

[UninstallRun]
; Pre-uninstall: nothing special needed

[UninstallDelete]
; Clean up installation directory
Type: filesandordirs; Name: "{app}"

[Code]
// PATH environment variable management
const
  // System-level environment key (requires admin)
  SysEnvKey = 'SYSTEM\CurrentControlSet\Control\Session Manager\Environment';
  // User-level environment key (no admin needed)
  UserEnvKey = 'Environment';

function GetEnvKeyRoot(): Integer;
begin
  if IsAdminInstallMode then
    Result := HKLM
  else
    Result := HKCU;
end;

function GetEnvKeyPath(): String;
begin
  if IsAdminInstallMode then
    Result := SysEnvKey
  else
    Result := UserEnvKey;
end;

function IsPathEntryAdded(OldPath: String; NewEntry: String): Boolean;
begin
  Result := Pos(';' + NewEntry + ';', ';' + OldPath + ';') > 0;
end;

procedure AddToPath(NewEntry: String);
var
  OldPath: String;
  NewPath: String;
  RootKey: Integer;
  KeyPath: String;
begin
  RootKey := GetEnvKeyRoot();
  KeyPath := GetEnvKeyPath();

  if not RegQueryStringValue(RootKey, KeyPath, 'Path', OldPath) then
    OldPath := '';

  if not IsPathEntryAdded(OldPath, NewEntry) then
  begin
    if (OldPath <> '') and (Copy(OldPath, Length(OldPath), 1) <> ';') then
      NewPath := OldPath + ';' + NewEntry
    else
      NewPath := OldPath + NewEntry;

    RegWriteStringValue(RootKey, KeyPath, 'Path', NewPath);
  end;
end;

procedure RemoveFromPath(EntryToRemove: String);
var
  OldPath: String;
  NewPath: String;
  RootKey: Integer;
  KeyPath: String;
  P: Integer;
begin
  RootKey := GetEnvKeyRoot();
  KeyPath := GetEnvKeyPath();

  if not RegQueryStringValue(RootKey, KeyPath, 'Path', OldPath) then
    Exit;

  // Remove the entry from PATH
  NewPath := OldPath;

  // Remove ";EntryToRemove"
  P := Pos(';' + EntryToRemove, NewPath);
  if P > 0 then
  begin
    Delete(NewPath, P, Length(';' + EntryToRemove));
  end
  else
  begin
    // Remove "EntryToRemove;" (at the beginning)
    P := Pos(EntryToRemove + ';', NewPath);
    if P = 1 then
      Delete(NewPath, P, Length(EntryToRemove + ';'))
    else if Pos(EntryToRemove, NewPath) = 1 then
      // EntryToRemove is the only entry
      NewPath := '';
  end;

  if NewPath <> OldPath then
  begin
    RegWriteStringValue(RootKey, KeyPath, 'Path', NewPath);
  end;
end;

// Called after installation completes
procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and WizardIsTaskSelected('addtopath') then
  begin
    AddToPath(ExpandConstant('{app}'));
  end;
end;

// Called during uninstallation
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
  begin
    RemoveFromPath(ExpandConstant('{app}'));
  end;
end;

// Custom code to check if Gear is already installed
function InitializeSetup(): Boolean;
var
  OldVersion: String;
begin
  Result := True;

  // Check if a previous version is installed
  if RegQueryStringValue(HKLM, 'SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Gear_is1', 'DisplayVersion', OldVersion) then
  begin
    if OldVersion <> '{#GearVersion}' then
    begin
      if MsgBox('A different version of Gear (' + OldVersion + ') is already installed. Do you want to upgrade?', mbConfirmation, MB_YESNO) = IDNO then
        Result := False;
    end;
  end;
end;
