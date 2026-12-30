; Hooks do instalador/desinstalador NSIS do PontoLAN (Tauri v2)
; Mantém o desinstalador do Inno Setup como principal quando presente e
; evita janelas de console/PowerShell ou duplicação no Painel de Controle.
; Textos do desinstalador em pt-BR (1046), English (1033) e Español (1034).

LangString PontoLANUninstallQuestion 1046 "Sentiremos sua falta!$\r$\n$\r$\nAntes de remover o PontoLAN, lembre-se de que ele é gratuito, livre, privado, funciona direto na rede local sem internet e não coleta dados seus. Se algo não funcionou como esperado, experimente verificar atualizações nos Ajustes do app antes de desinstalar.$\r$\n$\r$\nTem certeza de que deseja desinstalar o PontoLAN deste computador?"
LangString PontoLANUninstallQuestion 1033 "We will miss you!$\r$\n$\r$\nBefore removing PontoLAN, remember that it is free, libre, private, runs directly on your local network without internet and does not collect any of your data. If something did not work as expected, check for updates in the app Settings before uninstalling.$\r$\n$\r$\nAre you sure you want to uninstall PontoLAN from this computer?"
LangString PontoLANUninstallQuestion 1034 "¡Te extrañaremos!$\r$\n$\r$\nAntes de quitar PontoLAN, recuerde que es gratuito, libre, privado, funciona directamente en la red local sin internet y no recopila sus datos. Si algo no funcionó como esperado, compruebe si hay actualizaciones en los Ajustes de la aplicación antes de desinstalar.$\r$\n$\r$\n¿Está seguro de que desea desinstalar PontoLAN de este equipo?"

!macro NSIS_HOOK_POSTINSTALL
  ; A partir da 0.8.6 o app registra o início automático em HKCU ao abrir,
  ; garantindo uma única entrada. Remove a entrada HKLM criada por versões
  ; antigas do instalador para não iniciar dois processos no logon.
  DeleteRegValue HKLM "Software\Microsoft\Windows\CurrentVersion\Run" "PontoLAN"

  ; Se já existe o desinstalador do Inno Setup (unins000.exe), evita duplicar
  ; a entrada do PontoLAN em "Programas e Recursos" e deixa o Inno Setup no comando.
  IfFileExists "$INSTDIR\unins000.exe" 0 +3
    DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\PontoLAN"
    DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PontoLAN"
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; Se o desinstalador do NSIS for aberto diretamente (interativo), exibe
  ; mensagem amigável no idioma selecionado antes de remover.
  IfSilent +3 0
    MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 \
      "$(PontoLANUninstallQuestion)" \
      IDYES +2
    Abort
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; Remove inicialização automática e regras de firewall silenciosamente
  DeleteRegValue HKLM "Software\Microsoft\Windows\CurrentVersion\Run" "PontoLAN"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "PontoLAN"
  nsExec::Exec 'netsh advfirewall firewall delete rule name="PontoLAN"'
  nsExec::Exec 'netsh advfirewall firewall delete rule name="PontoLAN (app)"'
!macroend
