; SPDX-License-Identifier: GPL-3.0-or-later
; Inno Setup script for FPM Alpha (Rust port, card V10-R7-03).
; Uses ALPHA_APP_ID from rust/crates/alpha/src/lib.rs so it installs side by side
; with the stable C# v1.x FPM install and never overwrites it or its data.

#ifndef AppVersion
  #define AppVersion "2.0.0-alpha.1"
#endif
#ifndef StageDir
  #define StageDir "installer-output\rust-stage"
#endif
#define AppUrl "https://github.com/farmanullah1/FPM"

[Setup]
AppId={{B7E4D2A9-3C61-4F58-A1D0-6E2F9C4B7A83}
AppName=FPM Alpha
AppVersion={#AppVersion}
AppVerName=FPM Alpha {#AppVersion}
AppPublisher=Farmanullah
AppPublisherURL={#AppUrl}
AppSupportURL={#AppUrl}/issues
AppUpdatesURL={#AppUrl}/releases
VersionInfoVersion=2.0.0.0
DefaultDirName={autopf}\FPM Alpha
DefaultGroupName=FPM Alpha
DisableProgramGroupPage=no
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog commandline
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=installer-output
OutputBaseFilename=FPM-Alpha-Setup-{#AppVersion}
SetupIconFile=rust\crates\app-shell\icons\icon.ico
UninstallDisplayIcon={app}\fpm-app-shell.exe
UninstallDisplayName=FPM Alpha
WizardStyle=modern
WizardImageFile=installer\wizard-large.bmp
WizardSmallImageFile=installer\wizard-small.bmp
LicenseFile=LICENSE
InfoBeforeFile=installer\InfoBefore.txt
InfoAfterFile=installer\InfoAfter.txt
Compression=lzma2/ultra64
SolidCompression=yes
CloseApplications=yes
CloseApplicationsFilter=fpm-app-shell.exe;fpm-helper.exe;fpm-nmhost.exe

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#StageDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\FPM Alpha"; Filename: "{app}\fpm-app-shell.exe"; AppUserModelID: "FPM.Alpha.B7E4D2A9"
Name: "{autoprograms}\Uninstall FPM Alpha"; Filename: "{uninstallexe}"
Name: "{autodesktop}\FPM Alpha"; Filename: "{app}\fpm-app-shell.exe"; Tasks: desktopicon; AppUserModelID: "FPM.Alpha.B7E4D2A9"

[UninstallDelete]
Type: dirifempty; Name: "{app}"

[Run]
Filename: "{app}\fpm-app-shell.exe"; Description: "{cm:LaunchProgram,FPM Alpha}"; Flags: nowait postinstall skipifsilent unchecked runasoriginaluser
