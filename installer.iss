; Inno Setup script for FPM (v8.2 §17.4).
; The canonical AppId is preserved verbatim so an existing 3.23.3.0 install is replaced in place
; instead of appearing twice in Add/Remove Programs.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef PublishDir
  #define PublishDir "publish\app"
#endif
#define AppUrl "https://github.com/farmanullah1/FPM"

[Setup]
AppId={{8A4F2C1E-74B2-4E8F-96E8-9F2B0F1C3A5D}
AppName=FPM
AppVersion={#AppVersion}
AppVerName=FPM {#AppVersion}
AppPublisher=Farmanullah
AppPublisherURL={#AppUrl}
AppSupportURL={#AppUrl}/issues
AppUpdatesURL={#AppUrl}/releases
VersionInfoVersion={#AppVersion}
DefaultDirName={autopf}\FPM
DefaultGroupName=FPM
DisableProgramGroupPage=no
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog commandline
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=installer-output
OutputBaseFilename=FPM-Setup-{#AppVersion}
SetupIconFile=app\src\PCManager\Assets\fpm.ico
UninstallDisplayIcon={app}\FPM.exe
UninstallDisplayName=FPM
WizardStyle=modern
WizardImageFile=installer\wizard-large.bmp
WizardSmallImageFile=installer\wizard-small.bmp
LicenseFile=LICENSE
InfoBeforeFile=installer\InfoBefore.txt
InfoAfterFile=installer\InfoAfter.txt
Compression=lzma2/ultra64
SolidCompression=yes
CloseApplications=yes
CloseApplicationsFilter=FPM.exe;FPM.Helper.exe

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: checkedonce
Name: "startup"; Description: "Start FPM when I sign in"; GroupDescription: "Windows Integration:"; Flags: unchecked
Name: "toolbar"; Description: "Show the desktop toolbar when I sign in"; GroupDescription: "Windows Integration:"; Flags: unchecked
Name: "scheduledscan"; Description: "Create a scan-only scheduled task under \FPM\"; GroupDescription: "Windows Integration:"; Flags: unchecked

[Files]
Source: "{#PublishDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\FPM"; Filename: "{app}\FPM.exe"; AppUserModelID: "FPM.Desktop.8A4F2C1E"
Name: "{autoprograms}\Uninstall FPM"; Filename: "{uninstallexe}"
Name: "{autodesktop}\FPM"; Filename: "{app}\FPM.exe"; Tasks: desktopicon; AppUserModelID: "FPM.Desktop.8A4F2C1E"

[UninstallDelete]
; Written after setup finished, so the uninstaller's own file list does not know them.
Type: files; Name: "{app}\install-choices.json"
Type: files; Name: "{app}\install-choices.applied"
Type: dirifempty; Name: "{app}"

[Run]
; V9-12: unchecked, so setup never starts FPM unless the user ticks the box in the last page.
Filename: "{app}\FPM.exe"; Description: "{cm:LaunchProgram,FPM}"; Flags: nowait postinstall skipifsilent unchecked runasoriginaluser

[UninstallRun]
Filename: "{app}\FPM.exe"; Parameters: "--exit"; Flags: runhidden waituntilterminated; RunOnceId: "StopFPM"
; V9-12: removes the opt-in Audio Guard sign-in value written by FPM itself (HKCU of the signed-in
; user). Inno Setup 6 does not allow runasoriginaluser in [UninstallRun]; the elevated uninstaller
; runs reg.exe as the current (same) user, removes only FPM-AudioGuard and never touches Audio
; Guardian's entries.
Filename: "{sys}\reg.exe"; Parameters: "delete ""HKCU\Software\Microsoft\Windows\CurrentVersion\Run"" /v ""FPM-AudioGuard"" /f"; Flags: runhidden waituntilterminated; RunOnceId: "RemoveAudioGuardRun"

[Code]
var
  TaskCommand: String;
  ResultCode: Integer;

procedure RequestGracefulExit;
var
  ExitCode: Integer;
  OldExe: String;
begin
  OldExe := ExpandConstant('{app}\FPM.exe');
  if FileExists(OldExe) then
    Exec(OldExe, '--exit', '', SW_HIDE, ewWaitUntilTerminated, ExitCode);
end;

{ v8.2 §17.4: an elevated setup must not write HKCU (it may be a different account). The ticked
  choices are recorded here and FPM applies them once for the signed-in user at first launch. }
function JsonFlag(Value: Boolean): String;
begin
  if Value then
    Result := 'true'
  else
    Result := 'false';
end;

procedure WriteInstallChoices;
var
  Choices: String;
begin
  Choices := '{"startup": ' + JsonFlag(WizardIsTaskSelected('startup')) +
             ', "toolbar": ' + JsonFlag(WizardIsTaskSelected('toolbar')) + '}';
  SaveStringToFile(ExpandConstant('{app}\install-choices.json'), Choices, False);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssInstall then
  begin
    RequestGracefulExit;
  end;

  if CurStep = ssPostInstall then
  begin
    WriteInstallChoices;

    if WizardIsTaskSelected('scheduledscan') then
    begin
      TaskCommand := '/TR "' + ExpandConstant('{app}\FPM.exe') + '" --scan';
      Exec('schtasks.exe',
        '/Create /F /TN "\FPM\FPM Scan" ' + TaskCommand + ' /SC DAILY',
        '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
    end;
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
  begin
    RequestGracefulExit;
    Exec('schtasks.exe', '/Delete /F /TN "\FPM\FPM Scan"', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  end;

  if CurUninstallStep = usPostUninstall then
  begin
    { Silent uninstall (/VERYSILENT) must never delete user data: it cannot ask, and an
      auto-answered box would destroy settings. Only an interactive uninstall can agree. }
    if (not UninstallSilent) and
      (MsgBox('Delete FPM user data from %LOCALAPPDATA%\FPM?', mbConfirmation,
        MB_YESNO or MB_DEFBUTTON2) = IDYES) then
    begin
      DelTree(ExpandConstant('{localappdata}\FPM'), True, True, True);
    end;
  end;
end;
