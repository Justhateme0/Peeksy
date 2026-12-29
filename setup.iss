#define AppName "Peeksy"
#define AppVersion "1.0.2"
[Setup]
AppId={{947B6851-9200-41C8-AE6B-49C99CE5E135}
AppName={#AppName}
AppVersion={#AppVersion}
VersionInfoVersion=1.0.2.0
DefaultDirName={localappdata}\Programs\Peeksy
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.19041
UninstallDisplayIcon={app}\Peeksy.exe
SetupIconFile=assets\peeksy.ico
OutputDir=dist
OutputBaseFilename=Peeksy-Setup-1.0.2-x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
DisableProgramGroupPage=yes
DisableWelcomePage=no
AppMutex=Local\Peeksy.Search.1
#ifdef Stage
Uninstallable=no
CreateUninstallRegKey=no
UsePreviousAppDir=no
SetupLogging=no
#endif

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"

[CustomMessages]
english.Startup=Start Peeksy in the system tray when I sign in
russian.Startup=Запускать Peeksy в трее при входе в Windows
english.Launch=Open Peeksy
russian.Launch=Открыть Peeksy

[Files]
Source: "target\x86_64-pc-windows-msvc\release\peeksy.exe"; DestDir: "{app}"; DestName: "Peeksy.exe"; Flags: ignoreversion
Source: "README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "assets\OFL.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "assets\ThirdParty.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion

#ifndef Stage
[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked
Name: "startup"; Description: "{cm:Startup}"; Flags: unchecked

[Icons]
Name: "{userprograms}\Peeksy"; Filename: "{app}\Peeksy.exe"
Name: "{userdesktop}\Peeksy"; Filename: "{app}\Peeksy.exe"; Tasks: desktopicon
Name: "{userstartup}\Peeksy"; Filename: "{app}\Peeksy.exe"; Parameters: "--tray"; Tasks: startup

[Run]
Filename: "{app}\Peeksy.exe"; Description: "{cm:Launch}"; Flags: nowait postinstall skipifsilent
#endif
