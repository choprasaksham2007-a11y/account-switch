; Built from a checked Desktop ZIP by tools/windows_installer.py.
; The Desktop executable and its loader stay together, separate from user data.
#define AppTitle "Codex and Antigravity Account Switcher"
#define DisplayTitle AppTitle + " Desktop"
#define AppBinary "Account-Switch-Desktop.exe"
#define ProjectURL "https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher"

[Setup]
AppId={{A73484A2-3BF3-4D57-A3C1-69088713BC44}
AppName={#DisplayTitle}
AppVersion={#ReleaseVersion}
AppVerName={#DisplayTitle} {#ReleaseVersion}
AppPublisher={#AppTitle} project
AppPublisherURL={#ProjectURL}
AppSupportURL={#ProjectURL}/issues
AppUpdatesURL={#ProjectURL}/releases/latest
VersionInfoVersion={#ReleaseVersion}.0
VersionInfoDescription={#DisplayTitle} installer
VersionInfoProductName={#DisplayTitle}
VersionInfoProductVersion={#ReleaseVersion}
SetupIconFile=icon.ico
OutputBaseFilename=Account-Switch-Desktop-Setup
OutputDir=output
MinVersion=10.0
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\{#AppTitle}\Desktop
UsePreviousAppDir=no
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableWelcomePage=yes
DisableReadyPage=no
UninstallDisplayName={#DisplayTitle}
UninstallDisplayIcon={app}\{#AppBinary}
UninstallFilesDir={app}\uninstall
CloseApplications=no
RestartApplications=no
WizardStyle=modern
Compression=lzma2
SolidCompression=yes

[Messages]
ReadyLabel1=Install the desktop app for your Windows user.
ReadyLabel2a=Quit Account Switcher before you click Install. Your saved accounts stay on this PC.
ReadyLabel2b=Quit Account Switcher before you click Install. Your saved accounts stay on this PC.
FinishedHeadingLabel=Account Switcher is ready
FinishedLabel=Open the desktop app from the Start menu. Choose Try the demo to explore with sample profiles, or Add account to get started.

[Files]
Source: "payload\{#AppBinary}"; DestDir: "{app}"; Flags: ignoreversion
Source: "payload\WebView2Loader.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "payload\LICENSE.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "payload\THIRD-PARTY-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "payload\DM-Sans-OFL.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "payload\WebView2-LICENSE.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "payload\WebView2-NOTICE.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\{#DisplayTitle}"; Filename: "{app}\{#AppBinary}"; WorkingDir: "{app}"

[Run]
Filename: "{app}\{#AppBinary}"; WorkingDir: "{app}"; Description: "Open Account Switcher"; Flags: postinstall nowait skipifsilent

[Code]
function RuntimePresent(Root: Integer): Boolean;
var
  Version: String;
begin
  Result := RegQueryStringValue(Root,
    'Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}',
    'pv', Version) and (Version <> '') and (Version <> '0.0.0.0');
end;

function InitializeSetup(): Boolean;
begin
  Result := RuntimePresent(HKLM32) or RuntimePresent(HKCU);
  if not Result then
    SuppressibleMsgBox('Account Switcher needs Microsoft Edge WebView2 Runtime.' +
      #13#10 + 'Install the Evergreen Runtime from Microsoft, then run this installer again.' +
      #13#10#13#10 + 'https://developer.microsoft.com/microsoft-edge/webview2/',
      mbError, MB_OK, IDOK);
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Command: String;
  Key: String;
begin
  { Preserve startup entries owned by a portable copy or any other program. }
  if Step = usUninstall then
  begin
    Key := 'Software\Microsoft\Windows\CurrentVersion\Run';
    if RegQueryStringValue(HKCU, Key, 'Account Switch Desktop', Command) and
      (CompareText(Command, '"' + ExpandConstant('{app}\{#AppBinary}') + '"') = 0) then
      RegDeleteValue(HKCU, Key, 'Account Switch Desktop');
  end;
end;
