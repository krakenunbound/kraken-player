; Kraken Player Installer - Inno Setup Script
; File association selection + opens Default Apps settings to confirm

#define MyAppName "Kraken Player"
#define MyAppVersion "2.0.0"
#define MyAppPublisher "Kraken"
#define MyAppExeName "kraken_player.exe"

[Setup]
AppId={{8F4E2A1C-3B5D-4E6F-9A8B-1C2D3E4F5A6B}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
OutputDir=installer_output
OutputBaseFilename=KrakenPlayerSetup
SetupIconFile=kraken_player.ico
UninstallDisplayIcon={app}\kraken_player.ico
Compression=lzma
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=admin
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayName={#MyAppName}
ChangesAssociations=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
; File association tasks - each audio format as a checkbox
; mp3, wav, flac checked by default
Name: "assoc_mp3";  Description: "Associate .mp3 files";  GroupDescription: "File Associations:"
Name: "assoc_wav";  Description: "Associate .wav files";  GroupDescription: "File Associations:"
Name: "assoc_flac"; Description: "Associate .flac files"; GroupDescription: "File Associations:"
Name: "assoc_ogg";  Description: "Associate .ogg files";  GroupDescription: "File Associations:"; Flags: unchecked
Name: "assoc_m4a";  Description: "Associate .m4a files";  GroupDescription: "File Associations:"; Flags: unchecked
Name: "assoc_aac";  Description: "Associate .aac files";  GroupDescription: "File Associations:"; Flags: unchecked
Name: "assoc_aiff"; Description: "Associate .aiff files"; GroupDescription: "File Associations:"; Flags: unchecked
Name: "assoc_wma";  Description: "Associate .wma files";  GroupDescription: "File Associations:"; Flags: unchecked
Name: "assoc_opus"; Description: "Associate .opus files"; GroupDescription: "File Associations:"; Flags: unchecked
Name: "assoc_mp4";  Description: "Associate .mp4 files";  GroupDescription: "File Associations:"; Flags: unchecked
Name: "assoc_webm"; Description: "Associate .webm files"; GroupDescription: "File Associations:"; Flags: unchecked
Name: "assoc_mkv";  Description: "Associate .mkv files";  GroupDescription: "File Associations:"; Flags: unchecked
Name: "setdefault"; Description: "Open Windows Settings to set Kraken Player as default (recommended)"; GroupDescription: "Set as Default Player:"

[Files]
Source: "target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "kraken_player.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\kraken_player.ico"
Name: "{group}\Uninstall {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\kraken_player.ico"; Tasks: desktopicon

[Registry]
; ═══════════════════ Application Registration ═══════════════════
; Register with Windows "Default Apps" / "Registered Applications"
Root: HKLM; Subkey: "SOFTWARE\RegisteredApplications"; ValueType: string; ValueName: "KrakenPlayer"; ValueData: "SOFTWARE\KrakenPlayer\Capabilities"; Flags: uninsdeletevalue

Root: HKLM; Subkey: "SOFTWARE\KrakenPlayer"; Flags: uninsdeletekey
Root: HKLM; Subkey: "SOFTWARE\KrakenPlayer\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "{#MyAppName}"
Root: HKLM; Subkey: "SOFTWARE\KrakenPlayer\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "Kraken Player - Audio & Video Player with EQ"

; ═══════════════════ ProgId with embedded icon ═══════════════════
; The icon comes from the exe itself (index 0) since we embedded it via winresource
Root: HKLM; Subkey: "SOFTWARE\Classes\KrakenPlayer.AudioFile"; ValueType: string; ValueData: "Kraken Player Audio File"; Flags: uninsdeletekey
Root: HKLM; Subkey: "SOFTWARE\Classes\KrakenPlayer.AudioFile\DefaultIcon"; ValueType: string; ValueData: "{app}\{#MyAppExeName},0"
Root: HKLM; Subkey: "SOFTWARE\Classes\KrakenPlayer.AudioFile\shell"; ValueType: string; ValueData: "open"
Root: HKLM; Subkey: "SOFTWARE\Classes\KrakenPlayer.AudioFile\shell\open"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "{#MyAppName}"
Root: HKLM; Subkey: "SOFTWARE\Classes\KrakenPlayer.AudioFile\shell\open\command"; ValueType: string; ValueData: """{app}\{#MyAppExeName}"" ""%1"""

; Also register under Applications key so Windows finds us in "Open With"
Root: HKLM; Subkey: "SOFTWARE\Classes\Applications\{#MyAppExeName}"; ValueType: string; ValueData: "{#MyAppName}"; Flags: uninsdeletekey
Root: HKLM; Subkey: "SOFTWARE\Classes\Applications\{#MyAppExeName}\DefaultIcon"; ValueType: string; ValueData: "{app}\{#MyAppExeName},0"
Root: HKLM; Subkey: "SOFTWARE\Classes\Applications\{#MyAppExeName}\shell\open\command"; ValueType: string; ValueData: """{app}\{#MyAppExeName}"" ""%1"""
Root: HKLM; Subkey: "SOFTWARE\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".mp3"; ValueData: ""
Root: HKLM; Subkey: "SOFTWARE\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".wav"; ValueData: ""
Root: HKLM; Subkey: "SOFTWARE\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".flac"; ValueData: ""
Root: HKLM; Subkey: "SOFTWARE\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".ogg"; ValueData: ""
Root: HKLM; Subkey: "SOFTWARE\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".m4a"; ValueData: ""
Root: HKLM; Subkey: "SOFTWARE\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".aac"; ValueData: ""
Root: HKLM; Subkey: "SOFTWARE\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".aiff"; ValueData: ""
Root: HKLM; Subkey: "SOFTWARE\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".wma"; ValueData: ""
Root: HKLM; Subkey: "SOFTWARE\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".opus"; ValueData: ""
Root: HKLM; Subkey: "SOFTWARE\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".mp4"; ValueData: ""
Root: HKLM; Subkey: "SOFTWARE\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".webm"; ValueData: ""
Root: HKLM; Subkey: "SOFTWARE\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".mkv"; ValueData: ""

; ═══════════════════ Per-extension registration ═══════════════════
; Capabilities FileAssociations (for Default Programs panel)
; + OpenWithProgids (for Open With menu)
; + OpenWithList (another way Windows discovers apps for Open With)

; MP3
Root: HKLM; Subkey: "SOFTWARE\KrakenPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mp3"; ValueData: "KrakenPlayer.AudioFile"; Tasks: assoc_mp3
Root: HKLM; Subkey: "SOFTWARE\Classes\.mp3\OpenWithProgids"; ValueType: string; ValueName: "KrakenPlayer.AudioFile"; ValueData: ""; Tasks: assoc_mp3
Root: HKLM; Subkey: "SOFTWARE\Classes\.mp3\OpenWithList\{#MyAppExeName}"; ValueType: string; ValueData: ""; Tasks: assoc_mp3

; WAV
Root: HKLM; Subkey: "SOFTWARE\KrakenPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".wav"; ValueData: "KrakenPlayer.AudioFile"; Tasks: assoc_wav
Root: HKLM; Subkey: "SOFTWARE\Classes\.wav\OpenWithProgids"; ValueType: string; ValueName: "KrakenPlayer.AudioFile"; ValueData: ""; Tasks: assoc_wav
Root: HKLM; Subkey: "SOFTWARE\Classes\.wav\OpenWithList\{#MyAppExeName}"; ValueType: string; ValueData: ""; Tasks: assoc_wav

; FLAC
Root: HKLM; Subkey: "SOFTWARE\KrakenPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".flac"; ValueData: "KrakenPlayer.AudioFile"; Tasks: assoc_flac
Root: HKLM; Subkey: "SOFTWARE\Classes\.flac\OpenWithProgids"; ValueType: string; ValueName: "KrakenPlayer.AudioFile"; ValueData: ""; Tasks: assoc_flac
Root: HKLM; Subkey: "SOFTWARE\Classes\.flac\OpenWithList\{#MyAppExeName}"; ValueType: string; ValueData: ""; Tasks: assoc_flac

; OGG
Root: HKLM; Subkey: "SOFTWARE\KrakenPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".ogg"; ValueData: "KrakenPlayer.AudioFile"; Tasks: assoc_ogg
Root: HKLM; Subkey: "SOFTWARE\Classes\.ogg\OpenWithProgids"; ValueType: string; ValueName: "KrakenPlayer.AudioFile"; ValueData: ""; Tasks: assoc_ogg
Root: HKLM; Subkey: "SOFTWARE\Classes\.ogg\OpenWithList\{#MyAppExeName}"; ValueType: string; ValueData: ""; Tasks: assoc_ogg

; M4A
Root: HKLM; Subkey: "SOFTWARE\KrakenPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".m4a"; ValueData: "KrakenPlayer.AudioFile"; Tasks: assoc_m4a
Root: HKLM; Subkey: "SOFTWARE\Classes\.m4a\OpenWithProgids"; ValueType: string; ValueName: "KrakenPlayer.AudioFile"; ValueData: ""; Tasks: assoc_m4a
Root: HKLM; Subkey: "SOFTWARE\Classes\.m4a\OpenWithList\{#MyAppExeName}"; ValueType: string; ValueData: ""; Tasks: assoc_m4a

; AAC
Root: HKLM; Subkey: "SOFTWARE\KrakenPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".aac"; ValueData: "KrakenPlayer.AudioFile"; Tasks: assoc_aac
Root: HKLM; Subkey: "SOFTWARE\Classes\.aac\OpenWithProgids"; ValueType: string; ValueName: "KrakenPlayer.AudioFile"; ValueData: ""; Tasks: assoc_aac
Root: HKLM; Subkey: "SOFTWARE\Classes\.aac\OpenWithList\{#MyAppExeName}"; ValueType: string; ValueData: ""; Tasks: assoc_aac

; AIFF
Root: HKLM; Subkey: "SOFTWARE\KrakenPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".aiff"; ValueData: "KrakenPlayer.AudioFile"; Tasks: assoc_aiff
Root: HKLM; Subkey: "SOFTWARE\Classes\.aiff\OpenWithProgids"; ValueType: string; ValueName: "KrakenPlayer.AudioFile"; ValueData: ""; Tasks: assoc_aiff
Root: HKLM; Subkey: "SOFTWARE\Classes\.aiff\OpenWithList\{#MyAppExeName}"; ValueType: string; ValueData: ""; Tasks: assoc_aiff

; WMA
Root: HKLM; Subkey: "SOFTWARE\KrakenPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".wma"; ValueData: "KrakenPlayer.AudioFile"; Tasks: assoc_wma
Root: HKLM; Subkey: "SOFTWARE\Classes\.wma\OpenWithProgids"; ValueType: string; ValueName: "KrakenPlayer.AudioFile"; ValueData: ""; Tasks: assoc_wma
Root: HKLM; Subkey: "SOFTWARE\Classes\.wma\OpenWithList\{#MyAppExeName}"; ValueType: string; ValueData: ""; Tasks: assoc_wma

; OPUS
Root: HKLM; Subkey: "SOFTWARE\KrakenPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".opus"; ValueData: "KrakenPlayer.AudioFile"; Tasks: assoc_opus
Root: HKLM; Subkey: "SOFTWARE\Classes\.opus\OpenWithProgids"; ValueType: string; ValueName: "KrakenPlayer.AudioFile"; ValueData: ""; Tasks: assoc_opus
Root: HKLM; Subkey: "SOFTWARE\Classes\.opus\OpenWithList\{#MyAppExeName}"; ValueType: string; ValueData: ""; Tasks: assoc_opus

; MP4
Root: HKLM; Subkey: "SOFTWARE\KrakenPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mp4"; ValueData: "KrakenPlayer.AudioFile"; Tasks: assoc_mp4
Root: HKLM; Subkey: "SOFTWARE\Classes\.mp4\OpenWithProgids"; ValueType: string; ValueName: "KrakenPlayer.AudioFile"; ValueData: ""; Tasks: assoc_mp4
Root: HKLM; Subkey: "SOFTWARE\Classes\.mp4\OpenWithList\{#MyAppExeName}"; ValueType: string; ValueData: ""; Tasks: assoc_mp4

; WEBM
Root: HKLM; Subkey: "SOFTWARE\KrakenPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".webm"; ValueData: "KrakenPlayer.AudioFile"; Tasks: assoc_webm
Root: HKLM; Subkey: "SOFTWARE\Classes\.webm\OpenWithProgids"; ValueType: string; ValueName: "KrakenPlayer.AudioFile"; ValueData: ""; Tasks: assoc_webm
Root: HKLM; Subkey: "SOFTWARE\Classes\.webm\OpenWithList\{#MyAppExeName}"; ValueType: string; ValueData: ""; Tasks: assoc_webm

; MKV
Root: HKLM; Subkey: "SOFTWARE\KrakenPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mkv"; ValueData: "KrakenPlayer.AudioFile"; Tasks: assoc_mkv
Root: HKLM; Subkey: "SOFTWARE\Classes\.mkv\OpenWithProgids"; ValueType: string; ValueName: "KrakenPlayer.AudioFile"; ValueData: ""; Tasks: assoc_mkv
Root: HKLM; Subkey: "SOFTWARE\Classes\.mkv\OpenWithList\{#MyAppExeName}"; ValueType: string; ValueData: ""; Tasks: assoc_mkv

[Run]
; After install, launch the app
Filename: "{app}\{#MyAppExeName}"; Description: "Launch {#MyAppName}"; Flags: nowait postinstall skipifsilent

[Code]
procedure SHChangeNotify(wEventId, uFlags, dwItem1, dwItem2: Integer);
  external 'SHChangeNotify@shell32.dll stdcall';

const
  SHCNE_ASSOCCHANGED = $08000000;
  SHCNF_IDLIST = $0000;

procedure CurStepChanged(CurStep: TSetupStep);
var
  ResultCode: Integer;
begin
  if CurStep = ssPostInstall then
  begin
    // Flush icon cache and notify shell of association changes
    SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, 0, 0);

    // If user chose to set as default, open Windows Default Apps settings
    // This is the ONLY reliable way on Windows 10/11 to change default apps -
    // Microsoft requires user interaction through their Settings UI.
    if IsTaskSelected('setdefault') then
    begin
      ShellExec('open', 'ms-settings:defaultapps', '', '', SW_SHOWNORMAL, ewNoWait, ResultCode);
    end;
  end;
end;
