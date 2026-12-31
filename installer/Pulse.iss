[Setup]
AppId={{2EC217DE-B87F-4730-8A96-383E67009A77}
AppName=Pulse
SetupIconFile=..\assets\Pulse.ico
VersionInfoVersion=1.1.0.0
VersionInfoProductName=Pulse
VersionInfoProductVersion=1.1.0.0
VersionInfoProductTextVersion=1.1.0
ChangesAssociations=yes
AppVersion=1.1.0
AppPublisher=Pulse contributors
DefaultDirName={autopf}\Pulse
DisableDirPage=yes
UsePreviousAppDir=no
DefaultGroupName=Pulse
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
MinVersion=10.0.19041
OutputDir=..\dist
#ifndef Smoke
#ifdef NoBundledDriver
OutputBaseFilename=Pulse-1.1.0-Windows-x64-NoBundledDriver
#else
OutputBaseFilename=Pulse-1.1.0-Windows-x64-Setup
#endif
#endif
UninstallDisplayIcon={app}\Pulse.exe
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
CloseApplications=yes
#ifdef Smoke
PrivilegesRequiredOverridesAllowed=commandline
Uninstallable=no
CreateUninstallRegKey=no
OutputBaseFilename=Pulse-smoke
#endif

[Languages]
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
ru.Pawn=Запустить установку PawnIO 2.2.0 из комплекта для датчика температуры CPU (системный драйвер)
en.Pawn=Run bundled PawnIO 2.2.0 setup for CPU temperature (system driver)
ru.Missing=Для Pulse нужна Windows 10 версии 2004 или новее с .NET Framework 4.8.
en.Missing=Pulse requires Windows 10 version 2004 or newer with .NET Framework 4.8.
ru.Basic=Pulse без запроса прав администратора
en.Basic=Pulse without elevation
ru.PawnFail=PawnIO не установлен. Некоторые датчики могут быть недоступны. Можно повторно запустить установщик Pulse.
en.PawnFail=PawnIO was not installed. Some sensors may be unavailable. Run Pulse setup again to retry.

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked
#ifndef NoBundledDriver
Name: "pawn"; Description: "{cm:Pawn}"; Check: NeedPawn
#endif

[Files]
Source: "..\stage\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
#ifndef NoBundledDriver
Source: "..\cache\PawnIO_setup.exe"; DestDir: "{tmp}"; Flags: deleteafterinstall; Tasks: pawn; Check: NeedPawn
#endif

#ifndef Smoke
[Icons]
Name: "{group}\Pulse"; Filename: "{app}\Pulse.exe"; IconFilename: "{app}\Pulse.ico"
Name: "{group}\{cm:Basic}"; Filename: "{app}\Pulse.exe"; IconFilename: "{app}\Pulse.ico"; Parameters: "--no-cpu"
Name: "{autodesktop}\Pulse"; Filename: "{app}\Pulse.exe"; IconFilename: "{app}\Pulse.ico"; Tasks: desktopicon
[Run]
Filename: "{app}\Pulse.exe"; Description: "{cm:LaunchProgram,Pulse}"; Flags: nowait postinstall skipifsilent runasoriginaluser
#endif

[Code]
function NeedPawn: Boolean;
begin
  Result := not RegKeyExists(HKLM, 'SYSTEM\CurrentControlSet\Services\PawnIO');
end;
function InitializeSetup: Boolean;
var N: Cardinal;
begin
  Result := RegQueryDWordValue(HKLM64,'SOFTWARE\Microsoft\NET Framework Setup\NDP\v4\Full','Release',N) and (N >= 528040);
  if not Result then MsgBox(ExpandConstant('{cm:Missing}'),mbError,MB_OK);
end;
#ifndef NoBundledDriver
procedure CurStepChanged(CurStep: TSetupStep);
var Code: Integer;
begin
  if (CurStep=ssPostInstall) and WizardIsTaskSelected('pawn') and NeedPawn and not WizardSilent then begin
    if not Exec(ExpandConstant('{tmp}\PawnIO_setup.exe'),'','',SW_SHOWNORMAL,ewWaitUntilTerminated,Code) or NeedPawn then
      MsgBox(ExpandConstant('{cm:PawnFail}'),mbInformation,MB_OK);
  end;
end;
#endif

#ifndef Smoke
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var Cmd, RunKey: String;
begin
  if CurUninstallStep = usUninstall then begin
    RunKey := 'Software\Microsoft\Windows\CurrentVersion\Run';
    if RegQueryStringValue(HKCU, RunKey, 'Zeexot.Pulse', Cmd) then
      if CompareText(Cmd, '"' + ExpandConstant('{app}\Pulse.exe') + '" --startup --no-cpu') = 0 then
        RegDeleteValue(HKCU, RunKey, 'Zeexot.Pulse');
  end;
end;
#endif
