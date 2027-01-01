# Checklist de Testes (QA) — PontoLAN

Roteiro manual para validação em **3 máquinas** na mesma rede local cabeada (porta `47800/TCP`):

| Máquina | Nome configurado | IP fixo |
| --- | --- | --- |
| Máquina A | `farmacia` | `192.168.1.66` |
| Máquina B | `manutenção` | `192.168.1.68` |
| Máquina C | `cozinha` | `192.168.1.70` |

---

## Pré-requisitos
- [ ] PontoLAN instalado e aberto nas 3 máquinas.
- [ ] Regra de firewall liberando `47800/TCP` ativa nas 3 máquinas.
- [ ] Agenda de IPs preenchida em cada máquina com os outros dois pares.

---

## Casos de Teste

### 1. Descoberta na rede
- [ ] Abrir o app em `farmacia`, `manutenção` e `cozinha`.
- [ ] **Esperado:** Cada máquina exibe as outras duas como online na lista/agenda após alguns segundos.

### 2. Conexão por nome
- [ ] Em `farmacia`, digitar `cozinha` no campo de busca/conexão e selecionar.
- [ ] **Esperado:** A conversa com `cozinha` (`192.168.1.70`) abre sem pedir IP manualmente.

### 3. Envio de texto nos dois sentidos
- [ ] Enviar uma mensagem de `farmacia` para `manutenção`.
- [ ] Responder de `manutenção` para `farmacia`.
- [ ] **Esperado:** Ambas as mensagens aparecem imediatamente nos dois lados, com horário e ordem corretos.

### 4. Envio de arquivo (pequeno e grande)
- [ ] Enviar um arquivo pequeno (ex.: `.txt` ou `.png` < 1 MB) de `farmacia` para `cozinha` usando arrastar e soltar.
- [ ] Enviar um arquivo grande (ex.: `.zip` ou `.pdf` > 50 MB) de `cozinha` para `farmacia` usando o botão de anexo.
- [ ] **Esperado:** Progresso exibido corretamente, arquivos recebidos íntegros (mesmo tamanho/conteúdo).

### 5. Máquina offline → fila → entrega ao religar
- [ ] Fechar o PontoLAN (ou desconectar a rede) em `cozinha`.
- [ ] Em `farmacia`, enviar 3 mensagens de texto para `cozinha`.
- [ ] **Esperado (offline):** As 3 mensagens ficam marcadas na fila de saída.
- [ ] Reabrir o PontoLAN (ou reconectar a rede) em `cozinha`.
- [ ] **Esperado (online):** As 3 mensagens são entregues automaticamente em ordem e o status atualiza para enviado/entregue.

### 6. Reinício do app com histórico preservado
- [ ] Fechar completamente o PontoLAN em `farmacia` e `manutenção`.
- [ ] Reabrir o aplicativo nas duas máquinas.
- [ ] **Esperado:** Todo o histórico de mensagens anteriores e a Agenda de IPs continuam salvos.

### 7. IP errado na agenda
- [ ] Em `farmacia`, alterar temporariamente o IP de `cozinha` para um IP inexistente (ex.: `192.168.1.250`).
- [ ] Tentar enviar mensagem.
- [ ] **Esperado:** A máquina aparece como offline/inalcançável e a mensagem vai para a fila (sem travar o app). Ao corrigir para `192.168.1.70`, a conexão e entrega voltam ao normal.

### 8. Firewall fechado
- [ ] Bloquear temporariamente a porta `47800/TCP` em `manutenção`.
- [ ] Tentar enviar mensagem de `farmacia` para `manutenção`.
- [ ] **Esperado:** Falha de conexão tratada com feedback claro (sem crash), mensagem enfileirada até a porta ser liberada novamente.

### 9. Fingerprint alterado (alerta de segurança TOFU)
- [ ] Limpar/resetar a identidade criptográfica em `cozinha` (ou simular outro host no mesmo IP `192.168.1.70`).
- [ ] Em `farmacia`, tentar se comunicar com `cozinha`.
- [ ] **Esperado:** O PontoLAN exibe um **alerta de segurança** informando que a fingerprint da máquina mudou, bloqueando o envio automático até confirmação explícita do usuário.

