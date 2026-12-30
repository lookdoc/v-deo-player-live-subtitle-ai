; CineSub AI — Inno Setup 6 Windows Installer (x86_64, unsigned friendly)
#define MyAppName "CineSub AI"
#define MyAppVersion "0.1.0"
#define MyAppPublisher "CineSub AI Project"
#define MyAppURL "https://github.com/lookdoc/v-deo-player-live-subtitle-ai"
#define MyAppExeName "cinesub-player.exe"

[Setup]
AppId={{8F54A2B1-9C4D-4F7A-B132-0D0F14C1A100}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
LicenseFile=..\..\THIRD_PARTY_NOTICES.md
OutputDir=..\..\dist
OutputBaseFilename=CineSubAI-Setup-x86_64
SetupIconFile=..\..\assets\branding\app.ico
WizardImageFile=..\..\assets\branding\wizard-banner.bmp
WizardSmallImageFile=..\..\assets\branding\wizard-small.bmp
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
UninstallDisplayIcon={app}\{#MyAppExeName}
ChangesAssociations=yes

[Languages]
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
Name: "associate_media"; Description: "Associar arquivos de vídeo e playlists (.mp4, .mkv, .avi, .mov, .webm, .m3u8)"; GroupDescription: "Integração com Windows:"

[Files]
Source: "..\..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\assets\*"; DestDir: "{app}\assets"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\..\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
; Optional bundled libmpv-2.dll placed in packaging\windows\bundle\ by GitHub Actions
Source: "bundle\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\assets\branding\app.ico"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\assets\branding\app.ico"; Tasks: desktopicon

[Registry]
; File associations when user enables the task
Root: HKA; Subkey: "Software\Classes\.mkv\OpenWithProgids"; ValueType: string; ValueName: "CineSubAI.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associate_media
Root: HKA; Subkey: "Software\Classes\.mp4\OpenWithProgids"; ValueType: string; ValueName: "CineSubAI.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associate_media
Root: HKA; Subkey: "Software\Classes\.avi\OpenWithProgids"; ValueType: string; ValueName: "CineSubAI.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associate_media
Root: HKA; Subkey: "Software\Classes\.mov\OpenWithProgids"; ValueType: string; ValueName: "CineSubAI.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associate_media
Root: HKA; Subkey: "Software\Classes\.webm\OpenWithProgids"; ValueType: string; ValueName: "CineSubAI.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associate_media
Root: HKA; Subkey: "Software\Classes\.m3u8\OpenWithProgids"; ValueType: string; ValueName: "CineSubAI.Playlist"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associate_media
Root: HKA; Subkey: "Software\Classes\CineSubAI.Media"; ValueType: string; ValueName: ""; ValueData: "Arquivo de Mídia CineSub AI"; Flags: uninsdeletekey; Tasks: associate_media
Root: HKA; Subkey: "Software\Classes\CineSubAI.Media\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\assets\branding\app.ico"; Tasks: associate_media
Root: HKA; Subkey: "Software\Classes\CineSubAI.Media\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: associate_media
Root: HKA; Subkey: "Software\Classes\CineSubAI.Playlist"; ValueType: string; ValueName: ""; ValueData: "Playlist CineSub AI"; Flags: uninsdeletekey; Tasks: associate_media
Root: HKA; Subkey: "Software\Classes\CineSubAI.Playlist\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\assets\branding\app.ico"; Tasks: associate_media
Root: HKA; Subkey: "Software\Classes\CineSubAI.Playlist\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: associate_media

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
