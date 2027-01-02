; SPDX-License-Identifier: GPL-3.0-only
; Ported-From: nv-rs-fork/packages-windows-installer
; Inno Setup script for the Windows installer of a product of Raul's Toolbox.
; Built by build-installer.ps1:
;   ISCC /DProduct=<raul|nvengine> /DVersion=<text> /DVersionNumeric=a.b.c.d
;       /DStage=<folder> /DOutputDir=<folder> raul.iss
; The installer is unsigned. It puts the portable package's files, unchanged, in a folder the
; player chooses. The package raul holds two programs: the command line raul.exe and the
; window raul-desktop.exe; the Start menu entry opens the window.
#ifndef Product
  #error Pass /DProduct=<raul|nvengine>
#endif
#ifndef Version
  #error Pass /DVersion=<text>
#endif
#ifndef VersionNumeric
  #define VersionNumeric "0.0.0.0"
#endif
#ifndef Stage
  #error Pass /DStage=<the staged package folder>
#endif
#ifndef OutputDir
  #define OutputDir "."
#endif
#if Product == "raul"
  #define MainExe "raul-desktop.exe"
  #define AppTitle "Raul's Toolbox"
  #define AppId "{{8F3A2B1C-9D4E-4F6A-B7C8-1E2D3F4A5B6C}"
#else
  #define MainExe Product + ".exe"
  #define AppTitle Product
  #define AppId "{{3A7B9C2D-1E4F-4A6B-8C9D-2E3F4A5B6C7D}"
#endif
; In [Code] (Pascal) a single quote inside a string must be doubled; AppTitleCode is AppTitle
; with every apostrophe doubled, for the messages there. [Setup] and [Icons] use double quotes
; and take AppTitle as it is.
#define AppTitleCode StringChange(AppTitle, "'", "''")

[Setup]
AppId={#AppId}
AppName={#AppTitle}
AppVersion={#Version}
AppVerName={#AppTitle} {#Version}
AppPublisher=JorisJonkers-dev
AppPublisherURL=https://github.com/JorisJonkers-dev/rauls-toolbox
AppSupportURL=https://github.com/JorisJonkers-dev/rauls-toolbox
VersionInfoVersion={#VersionNumeric}
; Per user, no administrator rights: the programs write their saves and settings in the
; player's own data folder.
PrivilegesRequired=lowest
DefaultDirName={autopf}\{#Product}
DisableProgramGroupPage=yes
DisableReadyPage=no
OutputDir={#OutputDir}
OutputBaseFilename={#Product}-{#Version}-windows-x86_64
Compression=lzma2
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
WizardStyle=modern
UninstallDisplayIcon={app}\{#MainExe}
LicenseFile={#Stage}\LICENSE.txt

[Files]
; The list of files is for the update of a folder (packaging-inventory.js); an installed copy is not updated by Raul.
Source: "{#Stage}\*"; DestDir: "{app}"; Excludes: "\INSTALLED-FILES.sha256"; Flags: recursesubdirs createallsubdirs ignoreversion

[Icons]
Name: "{autoprograms}\{#AppTitle}"; Filename: "{app}\{#MainExe}"; WorkingDir: "{app}"
#if Product == "raul"
Name: "{autoprograms}\{#AppTitle}\raul (command line)"; Filename: "{app}\raul.exe"; WorkingDir: "{app}"
#endif

[Code]
// The programs keep their data in the player's own folder and cannot write in Program Files,
// so the installer refuses Program Files, Documents and AppData too, in the wizard and for
// /DIR on a silent install. The per-user program folder {userpf} (below {localappdata}) is
// allowed: with PrivilegesRequired=lowest it is the folder the wizard proposes.
function IsUnder(Lower, Folder: String): Boolean;
begin
  Result := (Folder <> '') and (Pos(AddBackslash(Lowercase(Folder)), Lower) = 1);
end;

function BadFolder(Dir: String): String;
var
  Lower: String;
begin
  Result := '';
  Lower := AddBackslash(Lowercase(Dir));
  // {userpf} and what is below it is the per-user program folder: allowed.
  if IsUnder(Lower, ExpandConstant('{userpf}')) then
    Result := ''
  else if (IsUnder(Lower, GetEnv('ProgramFiles')) or IsUnder(Lower, GetEnv('ProgramFiles(x86)')) or
      IsUnder(Lower, GetEnv('ProgramW6432'))) then
    Result := 'Program Files'
  else if Pos(AddBackslash(Lowercase(ExpandConstant('{userdocs}'))), Lower) = 1 then
    Result := 'Documents'
  else if (Pos(AddBackslash(Lowercase(ExpandConstant('{localappdata}'))), Lower) = 1) or
          (Pos(AddBackslash(Lowercase(ExpandConstant('{userappdata}'))), Lower) = 1) then
    Result := 'AppData';
end;

function NextButtonClick(CurPageID: Integer): Boolean;
var
  Bad: String;
begin
  Result := True;
  if (CurPageID = wpSelectDir) and not WizardSilent then
  begin
    Bad := BadFolder(WizardDirValue);
    if Bad <> '' then
    begin
      MsgBox('{#AppTitleCode} keeps your data in your own folder and keeps away from ' + Bad +
        '. Choose another folder.', mbError, MB_OK);
      Result := False;
    end;
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Bad: String;
begin
  Result := '';
  Bad := BadFolder(ExpandConstant('{app}'));
  if Bad <> '' then
  begin
    // A reason here ends the setup, also a silent one, with an exit code that is not 0 and nothing written.
    Result := '{#AppTitleCode} cannot be installed in ' + Bad + '. Use another folder.';
    Log(Result);
  end;
end;
