# Segurança e Privacidade — PontoLAN

Este documento explica, em linguagem direta, o que o **PontoLAN** protege e quais são os cuidados necessários no dia a dia.

---

## O que é cifrado e o que não é

- **Em trânsito (na rede):** todas as mensagens de texto e arquivos trafegam cifrados entre as duas máquinas pela porta `47800/TCP`. Quem estiver apenas observando o cabo de rede não consegue ler o conteúdo.
- **No disco (no computador):** o histórico de conversas salvo localmente fica legível para quem tiver acesso à conta de usuário daquela máquina.

---

## O que é Fingerprint e TOFU

- **Fingerprint** é a "impressão digital" criptográfica única de cada máquina.
- **TOFU (Trust On First Use — Confiar no Primeiro Uso)** significa que, na primeira vez que você conversa com um computador, o PontoLAN guarda a fingerprint dele.
- Se um dia a fingerprint mudar, o aplicativo exibe um **alerta de segurança**. Isso pode acontecer se o Windows foi formatado, se o app foi reinstalado do zero ou se outro equipamento assumiu o mesmo IP. **Confirme com o colega** antes de aceitar a nova chave.

---

## Por que não existe conta nem senha

- O PontoLAN foi feito para funcionar **sem servidor central** em rede local.
- Cada máquina se identifica pelo nome configurado e pela sua chave local.
- **Implicação:** quem estiver sentado diante do computador desbloqueado consegue usar o app daquela estação. Use senha de bloqueio de tela no Windows.

---

## Limites de proteção e recomendações

- O aplicativo **não** protege contra um computador já infectado por vírus/malware nem contra uma rede hostil com invasores ativos.
- **Recomendações:**
  - Use em **rede cabeada confiável** (perfil Privado/Domínio no Windows).
  - Mantenha o **Windows atualizado** e com antivírus ativo.

---

## Nota sobre LGPD

Todos os dados (mensagens, arquivos recebidos e agenda de IPs) ficam armazenados **apenas nas próprias máquinas** da rede local, sem envio para nuvem ou servidores externos.

