; BioShock Remastered / BioShock: Legacy Edition — Unified Russian Localization Installer
; Text & UI: ZoG Forum Team v1.35 (LinkOFF, makc_ar, StiGMaT, alexxx744)
; Speech & Videos: 1C / Siberian GRemlin (Siberian-Studio.RU)
; Legacy Edition (Dec 2026) fixes: .swf.gsc cache cleanup + native Rust BSM/Bink patcher

#define MyAppName "BioShock Remastered / Legacy Edition — Русификатор"
#define MyAppVersion "1.35 + Legacy Fix"
#define MyAppPublisher "ZoG Forum Team / Siberian Studio (Legacy Edition Fix)"

[Setup]
AppId={{7B6E1F2A-8C44-4E53-9A21-2026B105C0CA}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={code:GetDefaultGameDir}
DisableProgramGroupPage=yes
DirExistsWarning=no
AppendDefaultDirName=no
UsePreviousAppDir=yes
InfoBeforeFile=Readme_rus.txt
OutputDir=dist
OutputBaseFilename=BioShock_Remastered_Legacy_Rus_Full
UninstallFilesDir={app}\Install_Rus_Unified
Compression=lzma2/fast
LZMANumBlockThreads=8
LZMAUseSeparateProcess=yes
SolidCompression=no
WizardStyle=modern
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
DiskSpanning=no

[Languages]
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"

[Types]
Name: "full"; Description: "Полная русификация (текст, интерфейс и озвучка)"
Name: "textonly"; Description: "Только текст и интерфейс"
Name: "voiceonly"; Description: "Только озвучка и видеоролики"
Name: "custom"; Description: "Выборочная установка"; Flags: iscustom

[Components]
Name: "text"; Description: "Перевод текста и интерфейса"; Types: full textonly custom
Name: "voice"; Description: "Русская озвучка и видеоролики"; Types: full voiceonly custom

[Tasks]
Name: "backup"; Description: "Создать резервную копию оригинальных файлов (для полного отката при удалении)"; GroupDescription: "Дополнительно:"

[Files]
; Readme in game root
Source: "Readme_rus.txt"; DestDir: "{app}"; DestName: "Readme_Rus_Legacy.txt"; Flags: ignoreversion

; --- TEXT & UI COMPONENT (ZoG Forum Team v1.35) ---
Source: "assets\text\ContentBaked\pc\Localizedint.lbf"; DestDir: "{app}\ContentBaked\pc"; Components: text; Flags: ignoreversion uninsneveruninstall
Source: "assets\text\ContentBaked\pc\FlashMovies\*"; DestDir: "{app}\ContentBaked\pc\FlashMovies"; Components: text; Flags: ignoreversion uninsneveruninstall

; --- VOICE & VIDEO COMPONENT (1C / Siberian Studio + Rust patcher) ---
Source: "assets\voice\ContentBaked\pc\Sounds_Windows\*"; DestDir: "{app}\ContentBaked\pc\Sounds_Windows"; Components: voice; Flags: ignoreversion uninsneveruninstall
; Temporary patching tools (cleaned up automatically when installer exits)
Source: "patcher\target\release\bioshock_rus_patcher.exe"; DestDir: "{tmp}"; Components: voice; Flags: deleteafterinstall
Source: "assets\voice\voices.pak"; DestDir: "{tmp}"; Components: voice; Flags: deleteafterinstall
Source: "assets\voice\bink_audio.pak"; DestDir: "{tmp}"; Components: voice; Flags: deleteafterinstall

[Code]
const
  BackupRootRel = 'Install_Rus_Unified\Backup';

function GetSwfList(): TArrayOfString;
begin
  SetArrayLength(Result, 14);
  Result[0]  := 'ControlsContainer.swf';
  Result[1]  := 'craftingStation.swf';
  Result[2]  := 'craftingStationPC.swf';
  Result[3]  := 'fonts.swf';
  Result[4]  := 'hacking.swf';
  Result[5]  := 'hackingPC.swf';
  Result[6]  := 'HUDPC.swf';
  Result[7]  := 'maps.swf';
  Result[8]  := 'pausePC.swf';
  Result[9]  := 'PlasmidEquipStation.swf';
  Result[10] := 'PlasmiNow.swf';
  Result[11] := 'PlasmiNowPC.swf';
  Result[12] := 'Warning.swf';
  Result[13] := 'WarningPC.swf';
end;

function GetFsbList(): TArrayOfString;
begin
  SetArrayLength(Result, 10);
  Result[0] := 'streams_0_audio.fsb';
  Result[1] := 'streams_1_audio.fsb';
  Result[2] := 'streams_2_audio.fsb';
  Result[3] := 'streams_3_audio.fsb';
  Result[4] := 'streams_4_audio.fsb';
  Result[5] := 'streams_5_audio.fsb';
  Result[6] := 'streams_6_audio.fsb';
  Result[7] := 'streams_7_audio.fsb';
  Result[8] := 'streams_99_audio.fsb';
  Result[9] := 'streams_aivo_audio.fsb';
end;

function FindSteamGameDir(): String;
var
  SteamPath, Candidate, VdfPath, Line, LibPath: String;
  Lines: TArrayOfString;
  I, P1, P2: Integer;
  Drives: TArrayOfString;
begin
  Result := '';

  // 1. Check Steam registry install path + libraryfolders.vdf
  if not RegQueryStringValue(HKCU, 'Software\Valve\Steam', 'SteamPath', SteamPath) then
    RegQueryStringValue(HKLM, 'SOFTWARE\WOW6432Node\Valve\Steam', 'InstallPath', SteamPath);

  if SteamPath <> '' then
  begin
    StringChangeEx(SteamPath, '/', '\', True);
    Candidate := AddBackslash(SteamPath) + 'steamapps\common\BioShock Remastered';
    if DirExists(Candidate) then
    begin
      Result := Candidate;
      Exit;
    end;

    VdfPath := AddBackslash(SteamPath) + 'steamapps\libraryfolders.vdf';
    if FileExists(VdfPath) and LoadStringsFromFile(VdfPath, Lines) then
    begin
      for I := 0 to GetArrayLength(Lines) - 1 do
      begin
        Line := Trim(Lines[I]);
        if Pos('"path"', Lowercase(Line)) = 1 then
        begin
          P1 := Pos('"', Copy(Line, 7, Length(Line)));
          if P1 > 0 then
          begin
            LibPath := Copy(Line, 7 + P1, Length(Line));
            P2 := Pos('"', LibPath);
            if P2 > 0 then
            begin
              LibPath := Copy(LibPath, 1, P2 - 1);
              StringChangeEx(LibPath, '\\', '\', True);
              Candidate := AddBackslash(LibPath) + 'steamapps\common\BioShock Remastered';
              if DirExists(Candidate) then
              begin
                Result := Candidate;
                Exit;
              end;
            end;
          end;
        end;
      end;
    end;
  end;

  // 2. Fallback common Steam library paths
  SetArrayLength(Drives, 5);
  Drives[0] := 'C:\Program Files (x86)\Steam';
  Drives[1] := 'D:\SteamLibrary';
  Drives[2] := 'E:\SteamLibrary';
  Drives[3] := 'C:\Games\BioShock Remastered';
  Drives[4] := 'D:\Games\BioShock Remastered';
  for I := 0 to GetArrayLength(Drives) - 1 do
  begin
    if Pos('BioShock Remastered', Drives[I]) > 0 then
      Candidate := Drives[I]
    else
      Candidate := AddBackslash(Drives[I]) + 'steamapps\common\BioShock Remastered';
    if DirExists(Candidate) then
    begin
      Result := Candidate;
      Exit;
    end;
  end;
end;

function GetDefaultGameDir(Param: String): String;
begin
  Result := FindSteamGameDir();
  if Result = '' then
    Result := ExpandConstant('{autopf}\Steam\steamapps\common\BioShock Remastered');
end;

function NextButtonClick(CurPageID: Integer): Boolean;
var
  Dir: String;
begin
  Result := True;
  if CurPageID = wpSelectDir then
  begin
    Dir := WizardDirValue;
    if not DirExists(AddBackslash(Dir) + 'ContentBaked\pc') then
    begin
      if MsgBox(
        'В выбранной папке не найдена подпапка "ContentBaked\pc" (возможно, указана не папка BioShock Remastered).' + #13#10 + #13#10 +
        'Вы уверены, что хотите продолжить установку в:' + #13#10 + Dir + '?',
        mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDNO then
      begin
        Result := False;
      end;
    end;
  end
  else if CurPageID = wpSelectComponents then
  begin
    if (not WizardIsComponentSelected('text')) and (not WizardIsComponentSelected('voice')) then
    begin
      MsgBox('Пожалуйста, выберите хотя бы один компонент для установки (текст или озвучку).', mbError, MB_OK);
      Result := False;
    end;
  end;
end;

procedure BackupFileIfMissing(const Src, Dst: String);
begin
  if FileExists(Src) and (not FileExists(Dst)) then
  begin
    ForceDirectories(ExtractFileDir(Dst));
    CopyFile(Src, Dst, False);
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  AppDir, BakRoot, FmDir, BakFmDir, SwDir, BakSwDir: String;
  Swfs, Fsbs: TArrayOfString;
  I, ResultCode: Integer;
  GscPath, BakGscPath, PatcherExe, Params, MapsDir, BinkDir, BakMapsDir, BakBinkDir: String;
  DoBackup: Boolean;
begin
  AppDir := WizardDirValue;
  BakRoot := AddBackslash(AppDir) + BackupRootRel;
  DoBackup := WizardIsTaskSelected('backup');

  if CurStep = ssInstall then
  begin
    // Back up original files BEFORE Inno Setup overwrites them
    if WizardIsComponentSelected('text') then
    begin
      FmDir := AddBackslash(AppDir) + 'ContentBaked\pc\FlashMovies';
      BakFmDir := AddBackslash(BakRoot) + 'ContentBaked\pc\FlashMovies';

      if DoBackup then
        BackupFileIfMissing(
          AddBackslash(AppDir) + 'ContentBaked\pc\Localizedint.lbf',
          AddBackslash(BakRoot) + 'ContentBaked\pc\Localizedint.lbf'
        );

      Swfs := GetSwfList();
      for I := 0 to GetArrayLength(Swfs) - 1 do
      begin
        if DoBackup then
          BackupFileIfMissing(AddBackslash(FmDir) + Swfs[I], AddBackslash(BakFmDir) + Swfs[I]);

        // ALWAYS remove mismatched .swf.gsc caches (backing them up if requested)
        // This is what fixes the 0x0081049d crash on save load!
        GscPath := AddBackslash(FmDir) + Swfs[I] + '.gsc';
        if FileExists(GscPath) then
        begin
          if DoBackup then
          begin
            BakGscPath := AddBackslash(BakFmDir) + Swfs[I] + '.gsc';
            BackupFileIfMissing(GscPath, BakGscPath);
          end;
          DeleteFile(GscPath);
        end;
      end;
    end;

    if WizardIsComponentSelected('voice') and DoBackup then
    begin
      SwDir := AddBackslash(AppDir) + 'ContentBaked\pc\Sounds_Windows';
      BakSwDir := AddBackslash(BakRoot) + 'ContentBaked\pc\Sounds_Windows';
      Fsbs := GetFsbList();
      for I := 0 to GetArrayLength(Fsbs) - 1 do
        BackupFileIfMissing(AddBackslash(SwDir) + Fsbs[I], AddBackslash(BakSwDir) + Fsbs[I]);
    end;
  end
  else if CurStep = ssPostInstall then
  begin
    // Run our native Rust patcher on Maps\*_int.bsm and BinkMovies\*.bik
    if WizardIsComponentSelected('voice') then
    begin
      PatcherExe := ExpandConstant('{tmp}\bioshock_rus_patcher.exe');
      MapsDir := AddBackslash(AppDir) + 'ContentBaked\pc\Maps';
      BinkDir := AddBackslash(AppDir) + 'ContentBaked\pc\BinkMovies';
      BakMapsDir := AddBackslash(BakRoot) + 'ContentBaked\pc\Maps';
      BakBinkDir := AddBackslash(BakRoot) + 'ContentBaked\pc\BinkMovies';

      WizardForm.StatusLabel.Caption := 'Патчинг карт озвучки (Maps\*_int.bsm)...';
      if DoBackup then
        Params := 'patch-bsm "' + MapsDir + '" "' + ExpandConstant('{tmp}\voices.pak') + '" "' + BakMapsDir + '"'
      else
        Params := 'patch-bsm "' + MapsDir + '" "' + ExpandConstant('{tmp}\voices.pak') + '"';

      if (not Exec(PatcherExe, Params, '', SW_HIDE, ewWaitUntilTerminated, ResultCode)) or (ResultCode <> 0) then
      begin
        MsgBox(
          'Ошибка при патчинге файлов карт Maps\*_int.bsm (код ' + IntToStr(ResultCode) + ').' + #13#10 +
          'Если ранее устанавливался старый русификатор озвучки, выполните проверку целостности файлов игры в Steam и запустите установку повторно.',
          mbError, MB_OK
        );
      end;

      if DirExists(BinkDir) then
      begin
        WizardForm.StatusLabel.Caption := 'Патчинг аудиодорожек видеороликов (BinkMovies\*.bik)...';
        if DoBackup then
          Params := 'patch-bink "' + BinkDir + '" "' + ExpandConstant('{tmp}\bink_audio.pak') + '" "' + BakBinkDir + '"'
        else
          Params := 'patch-bink "' + BinkDir + '" "' + ExpandConstant('{tmp}\bink_audio.pak') + '"';

        if (not Exec(PatcherExe, Params, '', SW_HIDE, ewWaitUntilTerminated, ResultCode)) or (ResultCode <> 0) then
        begin
          MsgBox(
            'Предупреждение: не удалось пропатчить часть видеороликов в BinkMovies (код ' + IntToStr(ResultCode) + '). Основная озвучка в игре установлена.',
            mbInformation, MB_OK
          );
        end;
      end;
    end;
  end;
end;

procedure RestoreTree(const SrcDir, DstDir: String);
var
  FindRec: TFindRec;
  SrcPath, DstPath: String;
begin
  if not DirExists(SrcDir) then
    Exit;
  ForceDirectories(DstDir);
  if FindFirst(AddBackslash(SrcDir) + '*', FindRec) then
  begin
    try
      repeat
        if (FindRec.Name <> '.') and (FindRec.Name <> '..') then
        begin
          SrcPath := AddBackslash(SrcDir) + FindRec.Name;
          DstPath := AddBackslash(DstDir) + FindRec.Name;
          if (FindRec.Attributes and FILE_ATTRIBUTE_DIRECTORY) <> 0 then
            RestoreTree(SrcPath, DstPath)
          else
            CopyFile(SrcPath, DstPath, False);
        end;
      until not FindNext(FindRec);
    finally
      FindClose(FindRec);
    end;
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  AppDir, BakRoot: String;
begin
  if CurUninstallStep = usUninstall then
  begin
    AppDir := ExpandConstant('{app}');
    BakRoot := AddBackslash(AppDir) + BackupRootRel;
    Log('UnifiedRus Uninstall: AppDir=' + AppDir + ' BakRoot=' + BakRoot);
    if DirExists(BakRoot) then
    begin
      Log('UnifiedRus Uninstall: Restoring backup tree...');
      RestoreTree(BakRoot, AppDir);
      DelTree(BakRoot, True, True, True);
      Log('UnifiedRus Uninstall: Backup restored and cleaned up.');
    end;
  end
  else if CurUninstallStep = usPostUninstall then
  begin
    AppDir := ExpandConstant('{app}');
    RemoveDir(AddBackslash(AppDir) + 'Install_Rus_Unified');
  end;
end;
