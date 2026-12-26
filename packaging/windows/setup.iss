; FramePlayerX's setup program for Windows, made with Inno Setup 6.7
; (https://jrsoftware.org/isinfo.php). tools/package-windows.sh runs it:
;
;   ISCC /DStage=<folder with the package> /DVersion=1.2.3 setup.iss
;
; It installs for the current user, in a folder the in-app updates can write
; to. Those leave the uninstaller there alone.

; Another folder's name here keeps a trial of the uninstaller off the real one.
#ifndef Data
  #define Data "frameplayerx"
#endif

[Setup]
AppId=FramePlayerX
AppName=FramePlayerX
; No AppVersion: Windows would go on listing it after an in-app update.
AppVerName=FramePlayerX
AppPublisher=FramePlayerX
AppPublisherURL=https://github.com/frankyfife/frameplayerx_ff
AppSupportURL=https://github.com/frankyfife/frameplayerx_ff/blob/main/docs/USER-GUIDE.md
VersionInfoVersion={#Version}
DefaultDirName={autopf}\FramePlayerX
PrivilegesRequired=lowest
MinVersion=10.0
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableDirPage=yes
DisableProgramGroupPage=yes
RestartApplications=no
ShowLanguageDialog=auto
WizardStyle=modern dynamic
WizardImageFile=..\..\assets\windows\setup.png
WizardImageFileDynamicDark=..\..\assets\windows\setup.png
WizardSmallImageFile=..\..\assets\steam\icon.png
WizardSmallImageFileDynamicDark=..\..\assets\steam\icon.png
SetupIconFile=..\..\assets\windows\frameplayerx.ico
UninstallDisplayIcon={app}\frameplayerx.exe
UninstallDisplayName=FramePlayerX
SolidCompression=yes
OutputBaseFilename=FramePlayerX-Setup

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "pl"; MessagesFile: "compiler:Languages\Polish.isl"
; From Inno Setup's own sources, as its compiler comes without these two.
Name: "zhCN"; MessagesFile: "ChineseSimplified.isl"
Name: "zhTW"; MessagesFile: "ChineseTraditional.isl"

[InstallDelete]
; The version before may have had others.
Type: files; Name: "{app}\*.dll"
Type: filesandordirs; Name: "{app}\licenses"

[Files]
Source: "{#Stage}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{autoprograms}\FramePlayerX"; Filename: "{app}\frameplayerx.exe"; WorkingDir: "{app}"

[Run]
Filename: "{app}\frameplayerx.exe"; Description: "{cm:LaunchProgram,FramePlayerX}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; What in-app updates brought and kept.
Type: files; Name: "{app}\*.dll"
Type: filesandordirs; Name: "{app}\licenses"
Type: filesandordirs; Name: "{app}.old"
Type: filesandordirs; Name: "{app}.new"

[CustomMessages]
en.DeleteData=Also delete your FramePlayerX settings, sources, watch history and downloads?%n%nYour own videos stay where they are.
de.DeleteData=Auch Ihre Einstellungen, Quellen, den Verlauf und die Downloads von FramePlayerX löschen?%n%nIhre eigenen Videos bleiben, wo sie sind.
es.DeleteData=¿Eliminar también los ajustes, las fuentes, el historial y las descargas de FramePlayerX?%n%nSus propios vídeos se quedan donde están.
fr.DeleteData=Supprimer aussi les paramètres, les sources, l’historique et les téléchargements de FramePlayerX ?%n%nVos propres vidéos restent où elles sont.
ja.DeleteData=FramePlayerX の設定、ソース、視聴履歴、ダウンロードも削除しますか？%n%nご自身の動画はそのまま残ります。
pl.DeleteData=Usunąć też ustawienia, źródła, historię oglądania i pobrane pliki FramePlayerX?%n%nTwoje własne filmy zostaną na miejscu.
zhCN.DeleteData=是否同时删除 FramePlayerX 的设置、来源、观看记录和下载内容？%n%n你自己的视频会保留在原处。
zhTW.DeleteData=是否一併刪除 FramePlayerX 的設定、來源、觀看記錄和下載內容？%n%n您自己的影片會保留在原處。

[Code]
// Windows lets nobody write to the file of a running program.
function IsRunning: Boolean;
var
  Exe: String;
begin
  Exe := ExpandConstant('{app}\frameplayerx.exe');
  Result := False;
  if FileExists(Exe) then
    try
      TFileStream.Create(Exe, fmOpenReadWrite).Free;
    except
      Result := True;
    end;
end;

function InitializeUninstall: Boolean;
begin
  Result := True;
  while Result and IsRunning do
    Result := SuppressibleMsgBox(
      FmtMessage(SetupMessage(msgUninstallAppRunningError), ['FramePlayerX']),
      mbError, MB_OKCANCEL, IDCANCEL) = IDOK;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep <> usPostUninstall then
    Exit;
  if SuppressibleMsgBox(CustomMessage('DeleteData'), mbConfirmation,
    MB_YESNO or MB_DEFBUTTON2, IDNO) = IDYES then
  begin
    DelTree(ExpandConstant('{userappdata}\{#Data}'), True, True, True);
    DelTree(ExpandConstant('{localappdata}\{#Data}'), True, True, True);
  end;
end;
