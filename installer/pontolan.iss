; Script do Instalador Windows (Inno Setup 6) — Cais Messenger

#define MyAppName "PontoLAN"
#define MyAppVersion "0.8.6"
#define MyAppPublisher "Alef De Araujo Dias"
#define MyAppExeName "cais-messenger.exe"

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
SolidCompression=yes
WizardStyle=modern
DisableWelcomePage=no
InfoBeforeFile=LEIA-ME-ANTES.txt
InfoAfterFile=LEIA-ME-DEPOIS.txt
PrivilegesRequired=admin
CloseApplications=yes
RestartApplications=no
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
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
Filename: "netsh"; Parameters: "advfirewall firewall add rule name=""PontoLAN"" dir=in action=allow protocol=TCP localport=47800 profile=domain,private"; Flags: runhidden waituntilterminated; StatusMsg: "Configurando regra de firewall (porta 47800/TCP)..."
Filename: "netsh"; Parameters: "advfirewall firewall add rule name=""PontoLAN (app)"" dir=in action=allow program=""{app}\{#MyAppExeName}"" enable=yes profile=domain,private"; Flags: runhidden waituntilterminated; StatusMsg: "Configurando regra de firewall do aplicativo (chamadas)..."
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
; Remove as duas regras de firewall criadas na instalação (sem abrir janela preta)
Filename: "netsh"; Parameters: "advfirewall firewall delete rule name=""PontoLAN"""; Flags: runhidden waituntilterminated; RunOnceId: "RemoveFirewallRule"
Filename: "netsh"; Parameters: "advfirewall firewall delete rule name=""PontoLAN (app)"""; Flags: runhidden waituntilterminated; RunOnceId: "RemoveFirewallAppRule"

[Code]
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
      'Sentiremos sua falta!' + #13#10 + #13#10 +
      'Antes de remover o PontoLAN, lembre-se de que ele é 100% gratuito, privado, funciona direto na rede local sem internet e não coleta nenhum dado seu.' + #13#10 + #13#10 +
      'Se algo não funcionou como esperado, vale a pena clicar em "Verificar atualização" nos Ajustes do app antes de desinstalar.' + #13#10 + #13#10 +
      'Tem certeza de que deseja desinstalar o PontoLAN deste computador?',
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
        'O PontoLAN foi removido deste computador e as regras de firewall foram limpas com segurança.' + #13#10 + #13#10 +
        'Sempre que precisar conversar na rede local com privacidade, estaremos por aqui!',
        mbInformation,
        MB_OK
      );
    end;
  end;
end;

