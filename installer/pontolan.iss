; Script do Instalador Windows (Inno Setup 6) — PontoLAN
; Licença do projeto: AGPL-3.0-or-later
; Exibe Termos de Uso + Política de Privacidade em pt-BR, English e Español.
; O aceite só é liberado depois que o usuário rola o texto até o fim.

#define MyAppName "PontoLAN"
#define MyAppVersion "0.9.20"
#define MyAppPublisher "Alef De Araujo Dias"
#define MyAppExeName "pontolan.exe"

[Setup]
AppId={{8F4C2E91-7B3A-4D5E-9A12-6C8E4F1B2D30}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppCopyright=Copyright (C) 2026 {#MyAppPublisher}
VersionInfoCompany={#MyAppPublisher}
DefaultDirName={autopf}\PontoLAN
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
OutputDir=..\dist-installer
OutputBaseFilename=PontoLAN-Setup-{#MyAppVersion}
SetupIconFile=..\design\icon.ico
UninstallDisplayIcon={app}\pontolan.ico
ChangesAssociations=yes
Compression=lzma2
SolidCompression=no
WizardStyle=modern
DisableWelcomePage=no
ShowLanguageDialog=auto
UsePreviousLanguage=no
PrivilegesRequired=admin
CloseApplications=yes
RestartApplications=no
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
; Documentos legais embutidos no instalador (Extraídos temporariamente por idioma no [Code]).
Source: "..\legal\termos-e-privacidade.pt-BR.txt"; DestDir: "{tmp}"; Flags: dontcopy
Source: "..\legal\termos-e-privacidade.en.txt"; DestDir: "{tmp}"; Flags: dontcopy
Source: "..\legal\termos-e-privacidade.es.txt"; DestDir: "{tmp}"; Flags: dontcopy
Source: "..\src-tauri\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\design\icon.ico"; DestDir: "{app}"; DestName: "pontolan.ico"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\pontolan.ico"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\pontolan.ico"; Tasks: desktopicon

[Registry]
; A partir da 0.8.6 o início automático é gravado pelo próprio app em HKCU,
; evitando duas entradas (HKLM + HKCU) e dois processos no logon. Entradas
; HKLM antigas são removidas no [Code] abaixo.

[Run]
; Libera a porta 47800/TCP e o executável (TCP/UDP para chamadas) apenas em redes locais (domain,private)
Filename: "netsh"; Parameters: "advfirewall firewall add rule name=""PontoLAN"" dir=in action=allow protocol=TCP localport=47800 profile=domain,private"; Flags: runhidden waituntilterminated; StatusMsg: "{cm:FirewallPortaMsg}"
Filename: "netsh"; Parameters: "advfirewall firewall add rule name=""PontoLAN (app)"" dir=in action=allow program=""{app}\{#MyAppExeName}"" enable=yes profile=domain,private"; Flags: runhidden waituntilterminated; StatusMsg: "{cm:FirewallAppMsg}"
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
; Remove as duas regras de firewall criadas na instalação (sem abrir janela preta)
Filename: "netsh"; Parameters: "advfirewall firewall delete rule name=""PontoLAN"""; Flags: runhidden waituntilterminated; RunOnceId: "RemoveFirewallRule"
Filename: "netsh"; Parameters: "advfirewall firewall delete rule name=""PontoLAN (app)"""; Flags: runhidden waituntilterminated; RunOnceId: "RemoveFirewallAppRule"

[CustomMessages]
; ----- Português (pt-BR) -----
brazilianportuguese.TermosPaginaTitulo=Termos de Uso e Política de Privacidade
brazilianportuguese.TermosPaginaDescricao=Leia os termos até o fim para liberar o aceite e continuar a instalação.
brazilianportuguese.TermosInstrucao=Role o texto abaixo até o final. A caixa de aceite será liberada quando você chegar ao fim.
brazilianportuguese.TermosAceiteCheck=Li e aceito os Termos de Uso e a Política de Privacidade do PontoLAN
brazilianportuguese.TermosRolarPrimeiro=Role o texto dos Termos de Uso e da Política de Privacidade até o final antes de aceitar.
brazilianportuguese.TermosMarcarAceite=Para continuar, marque a caixa confirmando que leu e aceita os Termos de Uso e a Política de Privacidade.
brazilianportuguese.TermosErroCarregar=Não foi possível carregar o texto dos termos. Reinstale ou baixe o instalador novamente.
brazilianportuguese.FirewallPortaMsg=Configurando regra de firewall (porta 47800/TCP)...
brazilianportuguese.FirewallAppMsg=Configurando regra de firewall do aplicativo (chamadas)...
brazilianportuguese.DesinstalarAviso1=Sentiremos sua falta!
brazilianportuguese.DesinstalarAviso2=Antes de remover o PontoLAN, lembre-se de que ele é gratuito, livre, privado, funciona direto na rede local sem internet e não coleta dados seus. Se algo não funcionou como esperado, experimente verificar atualizações nos Ajustes do app antes de desinstalar.
brazilianportuguese.DesinstalarPergunta=Tem certeza de que deseja desinstalar o PontoLAN deste computador?
brazilianportuguese.DesinstalacaoConcluida=O PontoLAN foi removido deste computador e as regras de firewall foram limpas com segurança. Sempre que precisar conversar na rede local com privacidade, estaremos por aqui!
; ----- English -----
english.TermosPaginaTitulo=Terms of Use and Privacy Policy
english.TermosPaginaDescricao=Read the terms to the end to enable acceptance and continue the installation.
english.TermosInstrucao=Scroll the text below to the end. The acceptance check box will be enabled when you reach the end.
english.TermosAceiteCheck=I have read and accept the PontoLAN Terms of Use and Privacy Policy
english.TermosRolarPrimeiro=Scroll the Terms of Use and Privacy Policy text to the end before accepting.
english.TermosMarcarAceite=To continue, check the box confirming that you have read and accept the Terms of Use and Privacy Policy.
english.TermosErroCarregar=Could not load the terms text. Please reinstall or download the installer again.
english.FirewallPortaMsg=Configuring firewall rule (port 47800/TCP)...
english.FirewallAppMsg=Configuring application firewall rule (calls)...
english.DesinstalarAviso1=We will miss you!
english.DesinstalarAviso2=Before removing PontoLAN, remember that it is free, libre, private, runs directly on your local network without internet and does not collect any of your data. If something did not work as expected, check for updates in the app Settings before uninstalling.
english.DesinstalarPergunta=Are you sure you want to uninstall PontoLAN from this computer?
english.DesinstalacaoConcluida=PontoLAN was removed from this computer and the firewall rules were safely cleaned up. Whenever you need to chat privately on your local network, we will be here!
; ----- Español -----
spanish.TermosPaginaTitulo=Términos de Uso y Política de Privacidad
spanish.TermosPaginaDescricao=Lea los términos hasta el final para habilitar la aceptación y continuar la instalación.
spanish.TermosInstrucao=Desplace el texto de abajo hasta el final. La casilla de aceptación se habilitará cuando llegue al final.
spanish.TermosAceiteCheck=He leído y acepto los Términos de Uso y la Política de Privacidad de PontoLAN
spanish.TermosRolarPrimeiro=Desplace el texto de los Términos de Uso y la Política de Privacidad hasta el final antes de aceptar.
spanish.TermosMarcarAceite=Para continuar, marque la casilla confirmando que leyó y acepta los Términos de Uso y la Política de Privacidad.
spanish.TermosErroCarregar=No fue posible cargar el texto de los términos. Reinstale o descargue el instalador nuevamente.
spanish.FirewallPortaMsg=Configurando regla de firewall (puerto 47800/TCP)...
spanish.FirewallAppMsg=Configurando regla de firewall de la aplicación (llamadas)...
spanish.DesinstalarAviso1=¡Te extrañaremos!
spanish.DesinstalarAviso2=Antes de quitar PontoLAN, recuerde que es gratuito, libre, privado, funciona directamente en la red local sin internet y no recopila sus datos. Si algo no funcionó como esperado, compruebe si hay actualizaciones en los Ajustes de la aplicación antes de desinstalar.
spanish.DesinstalarPergunta=¿Está seguro de que desea desinstalar PontoLAN de este equipo?
spanish.DesinstalacaoConcluida=PontoLAN se eliminó de este equipo y las reglas de firewall se limpiaron de forma segura. Cuando necesite conversar con privacidad en la red local, ¡estaremos aquí!

[Code]
const
  SB_VERT = 1;
  SIF_RANGE = $1;
  SIF_PAGE = $2;
  SIF_POS = $4;
  TIMER_INTERVALO_MS = 250;

type
  TScrollInfo = record
    cbSize: DWORD;
    fMask: DWORD;
    nMin: Integer;
    nMax: Integer;
    nPage: Integer;
    nPos: Integer;
    nTrackPos: Integer;
  end;

function SetTimer(hWnd: HWND; nIDEvent: UINT_PTR; uElapse: UINT; lpTimerFunc: NativeInt): UINT_PTR;
  external 'SetTimer@user32.dll stdcall';
function KillTimer(hWnd: HWND; nIDEvent: UINT_PTR): BOOL;
  external 'KillTimer@user32.dll stdcall';
function GetScrollInfo(hWnd: HWND; nBar: Integer; var ScrollInfo: TScrollInfo): BOOL;
  external 'GetScrollInfo@user32.dll stdcall';

var
  TermosPagina: TWizardPage;
  TermosInstrucao: TNewStaticText;
  TermosMemo: TNewMemo;
  TermosCheck: TNewCheckBox;
  TermosTimerID: UINT_PTR;
  TermosLido: Boolean;

function ArquivoTermosPorIdioma: String;
begin
  if ActiveLanguage = 'english' then
    Result := 'termos-e-privacidade.en.txt'
  else if ActiveLanguage = 'spanish' then
    Result := 'termos-e-privacidade.es.txt'
  else
    Result := 'termos-e-privacidade.pt-BR.txt';
end;

function TermosEstaNoFim: Boolean;
var
  Info: TScrollInfo;
begin
  Result := True;
  if (TermosMemo = nil) or (TermosMemo.Handle = 0) then
    Exit;

  Info.cbSize := 28;
  Info.fMask := SIF_RANGE or SIF_PAGE or SIF_POS;
  Info.nMin := 0;
  Info.nMax := 0;
  Info.nPage := 0;
  Info.nPos := 0;
  Info.nTrackPos := 0;

  if not GetScrollInfo(TermosMemo.Handle, SB_VERT, Info) then
    Exit;

  // Sem barra de rolagem ou conteúdo que cabe inteiro na janela: já está no fim.
  if (Info.nMax <= Info.nPage) or (Info.nMax <= 0) then
    Exit;

  // Área rolável chega ao fim quando nPos alcança nMax - nPage + 1.
  // Tolerância de 2 linhas para não prender o usuário em arredondamentos.
  Result := Info.nPos >= (Info.nMax - Info.nPage - 1);
end;

procedure LiberarAceiteSeLido;
begin
  if TermosLido then
    Exit;
  if TermosEstaNoFim then
  begin
    TermosLido := True;
    TermosCheck.Enabled := True;
  end;
end;

procedure TermosTimerProc(Arg1: HWND; Arg2: UINT; Arg3: UINT_PTR; Arg4: DWORD);
begin
  if (TermosPagina = nil) or (WizardForm = nil) then
    Exit;
  if WizardForm.CurPageID <> TermosPagina.ID then
    Exit;
  LiberarAceiteSeLido;
end;

procedure CarregarTextoTermos;
var
  NomeArquivo: String;
  CaminhoArquivo: String;
begin
  NomeArquivo := ArquivoTermosPorIdioma;
  ExtractTemporaryFile(NomeArquivo);
  CaminhoArquivo := ExpandConstant('{tmp}\' + NomeArquivo);
  if FileExists(CaminhoArquivo) then
    TermosMemo.Lines.LoadFromFile(CaminhoArquivo)
  else
    TermosMemo.Lines.Text := CustomMessage('TermosErroCarregar');
end;

procedure InitializeWizard;
var
  AlturaInstrucao: Integer;
  TopMemo: Integer;
  TopCheck: Integer;
  AlturaMemo: Integer;
begin
  TermosPagina := CreateCustomPage(wpWelcome,
    CustomMessage('TermosPaginaTitulo'),
    CustomMessage('TermosPaginaDescricao'));

  TermosLido := False;

  TermosInstrucao := TNewStaticText.Create(TermosPagina);
  TermosInstrucao.Parent := TermosPagina.Surface;
  TermosInstrucao.Left := 0;
  TermosInstrucao.Top := 0;
  TermosInstrucao.Width := TermosPagina.SurfaceWidth;
  TermosInstrucao.WordWrap := True;
  TermosInstrucao.Caption := CustomMessage('TermosInstrucao');
  AlturaInstrucao := TermosInstrucao.AdjustHeight;
  TermosInstrucao.Height := AlturaInstrucao;

  TopCheck := TermosPagina.SurfaceHeight - ScaleY(24);
  TopMemo := AlturaInstrucao + ScaleY(8);
  AlturaMemo := TopCheck - TopMemo - ScaleY(8);
  if AlturaMemo < ScaleY(120) then
    AlturaMemo := ScaleY(120);

  TermosMemo := TNewMemo.Create(TermosPagina);
  TermosMemo.Parent := TermosPagina.Surface;
  TermosMemo.SetBounds(0, TopMemo, TermosPagina.SurfaceWidth, AlturaMemo);
  TermosMemo.ReadOnly := True;
  TermosMemo.WordWrap := True;
  TermosMemo.ScrollBars := ssVertical;
  TermosMemo.TabStop := True;

  TermosCheck := TNewCheckBox.Create(TermosPagina);
  TermosCheck.Parent := TermosPagina.Surface;
  TermosCheck.SetBounds(0, TopCheck, TermosPagina.SurfaceWidth, ScaleY(24));
  TermosCheck.Caption := CustomMessage('TermosAceiteCheck');
  TermosCheck.Checked := False;
  TermosCheck.Enabled := False;

  CarregarTextoTermos;

  TermosTimerID := SetTimer(0, 0, TIMER_INTERVALO_MS, CreateCallback(@TermosTimerProc));
end;

procedure DeinitializeSetup;
begin
  if TermosTimerID <> 0 then
  begin
    KillTimer(0, TermosTimerID);
    TermosTimerID := 0;
  end;
end;

function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := False;
  if (TermosPagina <> nil) and (PageID = TermosPagina.ID) then
    Result := WizardSilent;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if (TermosPagina <> nil) and (CurPageID = TermosPagina.ID) then
  begin
    if (not TermosLido) and (TermosCheck.Enabled = False) then
      LiberarAceiteSeLido;
    if TermosMemo.CanFocus then
      WizardForm.ActiveControl := TermosMemo;
  end;
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if (TermosPagina <> nil) and (CurPageID = TermosPagina.ID) then
  begin
    if not TermosLido then
    begin
      MsgBox(CustomMessage('TermosRolarPrimeiro'), mbError, MB_OK);
      Result := False;
    end
    else if not TermosCheck.Checked then
    begin
      MsgBox(CustomMessage('TermosMarcarAceite'), mbError, MB_OK);
      Result := False;
    end;
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
  begin
    // Remove a entrada HKLM criada por versões antigas do instalador.
    // O app grava a única entrada de autostart em HKCU ao iniciar.
    RegDeleteValue(HKLM, 'Software\Microsoft\Windows\CurrentVersion\Run', 'PontoLAN');
  end;
end;

function InitializeUninstall(): Boolean;
var
  Resposta: Integer;
begin
  Result := True;
  if not UninstallSilent then
  begin
    Resposta := MsgBox(
      CustomMessage('DesinstalarAviso1') + #13#10 + #13#10 +
      CustomMessage('DesinstalarAviso2') + #13#10 + #13#10 +
      CustomMessage('DesinstalarPergunta'),
      mbConfirmation,
      MB_YESNO or MB_DEFBUTTON2
    );
    if Resposta <> IDYES then
      Result := False;
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
  begin
    // Limpa eventual entrada antiga do NSIS e autostart do usuário atual
    RegDeleteKeyIncludingSubkeys(HKLM, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\PontoLAN');
    RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\PontoLAN');
    RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'PontoLAN');
    RegDeleteValue(HKLM, 'Software\Microsoft\Windows\CurrentVersion\Run', 'PontoLAN');
    if not UninstallSilent then
    begin
      MsgBox(
        CustomMessage('DesinstalacaoConcluida'),
        mbInformation,
        MB_OK
      );
    end;
  end;
end;
