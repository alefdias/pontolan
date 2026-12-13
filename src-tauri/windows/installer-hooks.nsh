; Hooks do instalador/desinstalador NSIS do PontoLAN (Tauri v2)
; Mantém o desinstalador do Inno Setup como principal quando presente e
; evita janelas de console/PowerShell ou duplicação no Painel de Controle.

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
  ; mensagem amigável em PT-BR antes de remover.
  IfSilent +3 0
    MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 \
      "Sentiremos sua falta!$\r$\n$\r$\nAntes de remover o PontoLAN, lembre-se de que ele é 100% gratuito, privado, funciona direto na rede local sem internet e não coleta nenhum dado seu.$\r$\n$\r$\nSe algo não funcionou como esperado, experimente atualizar para a versão mais recente dentro do próprio app.$\r$\n$\r$\nDeseja realmente desinstalar o PontoLAN deste computador?" \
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

