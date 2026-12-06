; Inno Setup script for the Windows installer. The workflow runs:
;   iscc /DAppVersion=1.5.0 /DStageDir=<folder> /DAppURL=<url> edit-cbm.iss
; StageDir holds edit-cbm.exe, the documents, the fonts and samples folders and
; assets\fonts\Pet-Me (the same layout as the .zip package).

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef StageDir
  #define StageDir "."
#endif
#ifndef AppURL
  #define AppURL ""
#endif

[Setup]
; Never change this: it is how a later version finds and replaces this one.
AppId={{74975CDA-0234-4790-9684-45E27B8D771E}
AppName=Edit CBM
AppVersion={#AppVersion}
AppVerName=Edit CBM {#AppVersion}
AppPublisher=Steve Norton
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}
AppUpdatesURL={#AppURL}/releases
DefaultDirName={autopf}\Edit CBM
DefaultGroupName=Edit CBM
UninstallDisplayIcon={app}\edit-cbm.exe
SetupIconFile={#StageDir}\edit-cbm.ico
LicenseFile={#StageDir}\LICENSE
OutputDir=.
OutputBaseFilename=edit-cbm-{#AppVersion}-windows-x86_64-setup
Compression=lzma2
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
; Everyone's Program Files by default; the first page offers "only for me".
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog
WizardStyle=modern
DisableProgramGroupPage=yes

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; Flags: unchecked

[Files]
Source: "{#StageDir}\edit-cbm.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\edit-cbm.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\THIRD_PARTY.txt"; DestDir: "{app}"; Flags: ignoreversion
; The fonts' licences, and the Pet Me fonts the characters are drawn from
; (the program looks in assets\fonts\Pet-Me beside itself).
Source: "{#StageDir}\fonts\*"; DestDir: "{app}\fonts"; Flags: ignoreversion recursesubdirs
Source: "{#StageDir}\assets\*"; DestDir: "{app}\assets"; Flags: ignoreversion recursesubdirs
; Example files for the user to open.
Source: "{#StageDir}\samples\*"; DestDir: "{app}\samples"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{autoprograms}\Edit CBM"; Filename: "{app}\edit-cbm.exe"
Name: "{autoprograms}\Edit CBM Samples"; Filename: "{app}\samples"
Name: "{autodesktop}\Edit CBM"; Filename: "{app}\edit-cbm.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\edit-cbm.exe"; Description: "Start Edit CBM"; Flags: nowait postinstall skipifsilent
