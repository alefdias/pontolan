# Chamadas de Voz e Vídeo — PontoLAN

O **PontoLAN** permite fazer chamadas de **voz e vídeo** diretamente entre dois computadores da mesma rede local (LAN).

---

## Como funciona
- As duas máquinas conversam **diretamente entre si** via WebRTC P2P (`iceServers: []`).
- O áudio e o vídeo **não passam por nenhum servidor** e **não são gravados**.

## O que é preciso
- As duas máquinas devem estar na **mesma rede local** (mesmo roteador ou switch).
- O **PontoLAN** precisa estar aberto dos dois lados.
- O contato precisa estar **online**.

---

## Limites reais
- **Não funciona pela internet** nem entre redes diferentes (não existe servidor relay).
- Redes com **isolamento de cliente** (ex.: Wi-Fi de hotel ou rede de visitantes) bloqueiam a chamada.
- **VPN** e **VLANs separadas** normalmente impedem a conexão direta.
- Na primeira chamada, é necessário **permitir o uso de microfone e câmera** no aviso do Windows.
- A qualidade da chamada depende apenas da **rede local** (cabo ou Wi-Fi interno), não da internet.
- **Não há chamada em grupo** nesta versão (apenas 1-para-1).

---

## Privacidade
- Toda a mídia (áudio e vídeo) é cifrada de ponta a ponta pelo próprio WebRTC (**DTLS-SRTP**) entre as duas máquinas.
- **Nada fica salvo em disco.**

---

## Se não houver áudio (Checklist rápido)
- [ ] **Permissão do Windows:** o microfone está liberado para aplicativos no Windows?
- [ ] **Mudo:** o botão **Silenciar** está ativado na janela da chamada?
- [ ] **Dispositivo padrão:** o microfone e o alto-falante corretos estão selecionados como padrão no Windows?
- [ ] **Firewall:** a regra do **PontoLAN** está ativa para rede privada/domínio?
- [ ] **Mesma sub-rede:** as duas máquinas estão realmente na mesma rede local (sem VPN)?

