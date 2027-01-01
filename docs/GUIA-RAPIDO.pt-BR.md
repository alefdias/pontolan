# Guia Rápido (1 Página A4) — PontoLAN

1. **Instalar o `.exe`**
   Execute `PontoLAN-Setup-0.2.0.exe`. Se o Windows mostrar aviso de editor desconhecido, clique em **Mais informações → Executar assim mesmo**.
2. **Definir o nome da máquina**
   Ao abrir pela primeira vez, digite o nome desta estação (ex.: `farmacia`, `manutenção` ou `cozinha`).
3. **Preencher a Agenda de IPs**
   Anote abaixo os IPs fixos das estações e cadastre na **Agenda de IPs**:

   | Nome da máquina | IP Fixo |
   | --- | --- |
   | _______________________ | `___.___.___.___` |
   | _______________________ | `___.___.___.___` |
   | _______________________ | `___.___.___.___` |

4. **Testar a conexão**
   Na Agenda de IPs, clique no botão **Testar** para confirmar que a máquina responde na porta `47800/TCP`.
5. **Enviar a primeira mensagem**
   Selecione o contato na lista lateral, digite a mensagem e pressione **Enter**.
6. **Testar chamada (voz/vídeo)**
   Com o contato online, clique no ícone de **telefone** ou **câmera** no topo da conversa (as duas máquinas precisam estar na mesma rede local).

---

## Se não conectar (Checklist de 4 itens)
- [ ] **IP:** o endereço IP na Agenda confere com o IP atual da outra máquina?
- [ ] **Porta:** ambas as máquinas estão usando a porta `47800/TCP`?
- [ ] **Firewall:** a regra de entrada `"PontoLAN"` (`47800/TCP`) está ativa no Windows?
- [ ] **App aberto:** o PontoLAN está aberto nos dois computadores?
