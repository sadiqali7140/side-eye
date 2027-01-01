; Puts Side-eye in its own folder for this Windows account, in the Start menu, and in Windows' list of apps.
; iscc /DVersion=1.4.0 /DExe=path\side-eye.exe /O"folder" side-eye.iss
#ifndef Version
  #error Say which version: /DVersion=1.4.0
#endif
#ifndef Exe
  #define Exe "..\target\release\side-eye.exe"
#endif
; the file itself can only carry numbers
#define Plain Pos("-", Version) == 0 ? Version : Copy(Version, 1, Pos("-", Version) - 1)

[Setup]
; never change this: it is how Windows and the app know it is the same program
AppId=Side-eye
AppName=Side-eye
AppVersion={#Version}
AppVerName=Side-eye
AppPublisher=Sadiq Ali
AppPublisherURL=https://github.com/sadiqali7140/side-eye
VersionInfoVersion={#Plain}
DefaultDirName={localappdata}\Programs\Side-eye
; for one account, so nobody is asked for an administrator
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.22000
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
WizardStyle=modern dynamic
SetupIconFile=..\side-eye.ico
UninstallDisplayIcon={app}\side-eye.exe
UninstallDisplayName=Side-eye
; it is asked to quit below, so that it saves first
CloseApplications=no
OutputBaseFilename=side-eye-setup
Compression=lzma2/max
SolidCompression=yes

[Files]
; a newer one, from an update, is left alone
Source: "{#Exe}"; DestDir: "{app}"; DestName: "side-eye.exe"

[Icons]
Name: "{userprograms}\Side-eye"; Filename: "{app}\side-eye.exe"

[Registry]
; if another copy already starts with Windows, this one takes over
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Side-eye"; ValueData: """{app}\side-eye.exe"" --quiet"; Check: StartsWithWindows

[Run]
Filename: "{app}\side-eye.exe"; Description: "Open Side-eye"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
Type: files; Name: "{app}\side-eye.old"
Type: files; Name: "{app}\side-eye.new"
Type: dirifempty; Name: "{app}"

[Code]
const Run = 'Software\Microsoft\Windows\CurrentVersion\Run';

function StartsWithWindows: Boolean;
begin
  Result := RegValueExists(HKCU, Run, 'Side-eye');
end;

{ The message Windows uses to close a window: it saves what it has and quits. }
function Quit: Boolean;
var i: Integer; w: HWND;
begin
  for i := 1 to 50 do begin
    w := FindWindowByClassName('side-eye-hub');
    if w = 0 then begin
      if i > 1 then Sleep(700);
      Result := True;
      exit;
    end;
    PostMessage(w, $10, 0, 0);
    Sleep(200);
  end;
  Result := False;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  if Quit then Result := '' else Result := 'Side-eye is still open. Right-click the eye by the clock, choose Quit, then try again.';
end;

function InitializeUninstall: Boolean;
begin
  Result := Quit;
  if not Result then MsgBox('Side-eye is still open. Right-click the eye by the clock, choose Quit, then try again.', mbError, MB_OK);
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
var command: String;
begin
  if Step <> usUninstall then exit;
  { only if it starts this copy }
  if RegQueryStringValue(HKCU, Run, 'Side-eye', command) and (Pos(Lowercase(ExpandConstant('{app}\')), Lowercase(command)) > 0) then
    RegDeleteValue(HKCU, Run, 'Side-eye');
  if DirExists(ExpandConstant('{localappdata}\side-eye')) and not UninstallSilent then
    if MsgBox('Delete your history and settings too?' #13#10#13#10 'This can''t be undone. Choose No to keep them for next time.', mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
      DelTree(ExpandConstant('{localappdata}\side-eye'), True, True, True);
end;
