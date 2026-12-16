# Referência de segurança — o que o Element/Matrix faz e como aplicar no PontoLAN

> Documento de apoio ao `SECURITY-PLANO.md`. Não é código nem promessa de conformidade com o Matrix:
> é um catálogo das proteções reais usadas pelo Element/Matrix, o princípio por trás de cada uma,
> e a tradução para o modelo do PontoLAN (P2P em LAN, sem conta, sem servidor).
>
> Levantado em 13/12/2026 a partir de fontes oficiais (spec.matrix.org v1.19, matrix.org/docs,
> docs.element.io). Nada aqui foi copiado de código-fonte do Element.

---

## 1. Resumo em uma página

O Element não protege a conversa "escondendo o servidor". Ele parte de três premissas:

1. **A chave é a identidade.** Não existe "senha da sala"; existe um par de chaves por dispositivo
   e um conjunto de chaves de identidade do usuário (cross-signing).
2. **Confiança tem de ser provada fora da rede.** Toda verificação é *out-of-band* (presencial ou por
   outro canal). Nada que chegue pela própria conexão é aceito como prova de identidade.
3. **Dispositivo não verificado não conversa.** O padrão do Matrix caminha para bloquear, não apenas
   avisar. O Element X já exige verificação no login.

Traduzindo para o PontoLAN: o que falta não é criptografia melhor — é **decisão de confiança explícita**
e **recusa em continuar** quando a identidade muda. É exatamente o buraco de C1, C2 e H1.

---

## 2. As proteções, uma por uma

### 2.1 Verificação de dispositivo por SAS (emoji ou decimal)

**O que é.** Dois dispositivos estabelecem um canal cifrado e derivam um código curto que o humano
compara presencialmente. Se os códigos batem, não há MITM — um atacante no meio geraria códigos
diferentes nos dois lados.

**Números exatos (spec CS API v1.19):**
- Emoji: 6 bytes via HKDF, dos quais **42 bits** viram **7 grupos de 6 bits** → 7 emojis de uma tabela
  fixa de 64 (🐶 🐱 🦁 …), ~42 bits de segurança.
- Decimal: 5 bytes → **3 números entre 1000 e 9191**, ~39 bits.

**Por que 7 emojis e não mais.** O limite é humano: 7 símbolos é o máximo que se compara sem erro.
A força vem de a comparação ser presencial, não de o número ser grande.

**No PontoLAN.** É a peça que falta em H1. Hoje o app detecta fingerprint novo, mostra um alerta e
**segue conectando**. O equivalente ao SAS aqui é o "código de segurança" que os dois lados leem em voz
alta e confirmam antes de a sessão valer.

---

### 2.2 Cross-signing (MSK / USK / SSK)

**O que é.** Em vez de verificar cada dispositivo contra cada dispositivo (N×N), o usuário tem três
chaves ed25519:
- **MSK** (master signing key) — a identidade do usuário; assina USK e SSK.
- **USK** (user-signing key) — assina a MSK de *outros* usuários.
- **SSK** (self-signing key) — assina os próprios dispositivos.

Verificar uma vez (a MSK) passa a valer para todos os dispositivos daquele usuário.

**Regra dura da spec.** Se o cliente vê que **outro usuário trocou a master key**, ele **deve notificar
o usuário antes de permitir que a comunicação continue** (CS API, "Key and signature security"). Não é
aviso passivo: é bloqueio até reconhecimento.

**No PontoLAN.** Não temos conta, então não há MSK de "usuário". Mas o desenho é transplantável:
uma **chave de identidade local** que assina a **lista de contatos confiáveis**. Verificação de um
contato feita uma vez vale para os próximos encontros; se a chave de identidade mudar, o app para e
pede reconfirmação — em vez de só pintar um ícone amarelo.

---

### 2.3 Dispositivo não verificado é bloqueado (não só sinalizado)

**O que é.** Comportamento recomendado oficialmente (spec v1.18+, "Recommended client behaviour") e já
política de produto no Element: dispositivos não verificados deixam de poder enviar e receber.

**Por que isso importa para nós.** É a diferença entre "segurança teatral" e segurança. Um alerta que o
usuário pode ignorar em 2 segundos não impede MITM. O Matrix escolheu o caminho impopular: **negar
serviço até verificar**.

**No PontoLAN.** Sustenta a correção de H1: fingerprint novo ⇒ **conexão recusada** até confirmação
explícita (e a confirmação precisa de um canal que não seja o próprio socket).

---

### 2.4 Chave privada de identidade em armazenamento seguro do SO

**O que é.** A spec é explícita: se o cliente **não tem** um meio seguro de guardar a chave privada
da MSK (keystore do SO), então **não deve guardá-la**.

**No PontoLAN.** Hoje a identidade fica em `identity.json` em base64, sem ACL no Windows (M4). Base64
não é proteção. As opções reais, em ordem de esforço:
1. DPAPI (`CryptProtectData`) no Windows + Keychain/secret-service nas outras plataformas.
2. ACL restritiva no arquivo + aviso claro de que a chave está em claro.
3. Não persistir a chave e gerar identidade por sessão — pior UX, mas honesto (é a opção que a spec
   aceitaria).

---

### 2.5 Backup de chaves + SSSS/4S + recovery key

**O que é.** O Matrix separa **backup de sessões** (room keys, cifradas com uma chave de backup) de
**armazenamento de segredos** (SSSS/"4S", algoritmo `m.secret_storage.v1.aes-hmac-sha2`, com
`iv`/`mac` para permitir verificar se a chave digitada está certa). O usuário recebe uma **recovery key**
e não precisa resetar a identidade ao trocar de máquina.

**Por que existe.** Reset de identidade é o pior cenário de segurança: o usuário perde tudo, se
acostuma a "só clicar em resetar", e o atacante ganha um caminho trivial de re-identificação.

**No PontoLAN.** Adaptação mínima: exportar/importar a identidade com uma frase-senha (Argon2 + AEAD) e
uma "chave de recuperação" mostrada uma única vez. Sem isso, qualquer troca de PC vira fingerprint novo
— e, com H1 corrigido, vira todo mundo bloqueado.

---

### 2.6 Mídia autenticada (MSC3916 / authenticated media)

**O que é.** Acesso a arquivos/mídia deixa de ser por URL pública e passa a exigir credencial e
autorização por recurso. Antes, quem tinha o link tinha o arquivo.

**No PontoLAN.** O análogo não é token de servidor (não temos servidor), mas o princípio: **nenhum
arquivo é aceito fora do escopo negociado**. Concretamente, H2:
- o receptor **não escreve mais bytes do que o tamanho ofertado** (hoje não há esse limite);
- `file-end` carrega **SHA-256** e o arquivo é descartado se não bater;
- ofertas **expiram** (TTL) e são vinculadas à sessão que as originou;
- caminho de destino é escolhido pelo receptor, nunca pelo remetente (M2).

---

### 2.7 Limites conhecidos do Megolm — e o que eles ensinam

O Megolm é o ratchet de grupo do Matrix. A própria documentação lista o que ele **não** garante:

| Limitação | Consequência prática |
|---|---|
| Sem *backward secrecy* | Quem compromete a sessão **lê o passado** daquela sessão. |
| *Forward secrecy* só parcial | Comprometer a sessão compromete mensagens futuras dela. |
| Replay | Protegido por `message_index` por sessão — sem esse índice, replay passa. |
| Remoção de membro | Não "desfaz" o que a pessoa já recebeu; exige **rotacionar a sessão**. |

**No PontoLAN.** Duas lições diretas:
- Replay/ordenação: o protocolo precisa de contador por sessão e rejeição de índice repetido ou salto
  grande (hoje `ler_json` não limita nada — H3).
- Rotação: ao remover um contato/PC do grupo, a chave de grupo tem de ser trocada. Sem isso, o ex-membro
  continua lendo.

---

### 2.8 Gestão de dispositivos e metadados

- Deletar um dispositivo **invalida o access token** dele → o servidor deve exigir reautenticação,
  senão um atacante pode ficar "deslogando" o dono (spec, Device Management). Tradução: **toda ação
  destrutiva de confiança exige confirmação local**, não só um clique que a rede pode disparar.
- Nomes de dispositivos são **públicos** → o cliente deve avisar. Tradução: nome de máquina e apelido
  de contato vazam para a LAN; não colocar dado sensível ali.

---

## 3. Mapa: proteção do Element → achado do PontoLAN → fase do plano

| # | Proteção (Element/Matrix) | Princípio | Achado | Fase |
|---|---|---|---|---|
| 1 | SAS emoji/decimal presencial | Prova de identidade out-of-band | H1 | Fase 3 |
| 2 | Cross-signing (MSK/USK/SSK) | Verificar uma vez, vale para todos | H1 | Fase 3 |
| 3 | Dispositivo não verificado é bloqueado | Negar serviço até verificar | H1, C2 | Fases 2–3 |
| 4 | Troca de chave ⇒ notificar **e parar** | Mudança de identidade é evento, não detalhe | H1 | Fase 3 |
| 5 | Chave privada em keystore do SO (ou não persistir) | Segredo não fica em claro | M4 | Fase 7 |
| 6 | Backup + recovery key (4S) | Evitar reset de identidade como rotina | H1, M4 | Fase 3/7 |
| 7 | Mídia autenticada | Nada fora do escopo negociado | H2, M2 | Fases 4 e 6 |
| 8 | Limites do Megolm (índice, rotação) | Replay e ex-membro são reais | H3, grupos | Fase 4 |
| 9 | Ações destrutivas exigem reautenticação | Rede não decide confiança sozinha | C1, C2 | Fases 1–2 |
| 10 | Metadados (nomes) são públicos | Não meter segredo em campo visível | baixos | Fase 8 |

---

## 4. O que **não** se aplica ao PontoLAN (e por quê)

Evita copiar complexidade sem benefício:

- **Federação / homeserver / S2S API** — não existe servidor no PontoLAN. Nada de `/_matrix/...`,
  assinatura de servidor, `server_name`, DNS delegation.
- **Olm (1:1 ratchet)** — já temos X25519/ChaCha ou equivalente; o ganho seria double ratchet com
  forward secrecy real, mas é reescrita de protocolo, não correção de falha. Fica para 0.9.0+.
- **Key requests entre dispositivos** — pressupõe múltiplos dispositivos da mesma conta online.
- **UIA / OAuth / login** — não há conta. O "login" do PontoLAN é o pareamento local.
- **Room versions, state resolution, E2EE por sala** — escala de servidor, não de LAN.

Regra prática: **copiar o comportamento de confiança, não a arquitetura.**

---

## 5. Como simular cross-signing sem conta (desenho sugerido)

Se quiser o efeito do cross-signing sem servidor:

1. Cada instalação tem uma **chave de identidade** (Ed25519) — é a "MSK" local.
2. Ao verificar um contato por SAS, o app grava um **registro assinado**: `{device_id, fingerprint,
   apelido, data}` assinado pela chave de identidade **dos dois lados** (confirmação mútua).
3. O conjunto desses registros é a **lista de confiança** — o análogo da SSK assinando dispositivos.
4. Se qualquer fingerprint na lista mudar: **bloquear** aquele contato, marcar os demais como
   "não verificados" até nova confirmação, e mostrar o evento no histórico (não um toast que some).
5. Exportar/importar a chave de identidade com frase-senha = o análogo do 4S + recovery key.

Custo: ~1 tela de UI (código de 7 emojis ou 3 números), 1 tabela local, 1 verificação de assinatura no
handshake. É bem menor do que parece — e resolve H1 de verdade, não de fachada.

---

## 6. Mínimo para o beta (se não quiser mexer em tudo agora)

Em ordem de retorno por esforço, sem tocar em criptografia:

1. **C1** — acesso remoto desligado por padrão (ou só com aceite no backend, não na UI).
2. **C2** — mDNS descobre, mas **não** adiciona nem disca sozinho.
3. **H1** — fingerprint novo = **recusa**, com opção explícita "confiar neste dispositivo" mostrando o
   código para conferência presencial.
4. **H2/H3** — limite de tamanho e de frame (números fixos já resolvem a maior parte).

Isso é o "espírito do Element" com o mínimo de código: identidade importa, mudança bloqueia, rede não
decide sozinha.

---

## 7. Fontes consultadas

- Matrix Spec v1.19 — Client-Server API, "End-to-End Encryption" → "Recommended client behaviour"
  (inclui bloqueio de dispositivos não verificados): https://spec.matrix.org/v1.19/client-server-api/#end-to-end-encryption
- Matrix Spec v1.19 — "Device verification" e SAS (emoji/decimal):
  https://spec.matrix.org/v1.19/client-server-api/#device-verification
- Matrix Spec v1.19 — "Cross-signing" (MSK/USK/SSK) e "Key and signature security":
  https://spec.matrix.org/v1.19/client-server-api/#cross-signing
- Matrix Spec v1.19 — "Server-side key backups":
  https://spec.matrix.org/v1.19/client-server-api/#server-side-key-backups
- Matrix Spec v1.19 — "Secrets" / SSSS / `m.secret_storage.v1.aes-hmac-sha2`:
  https://spec.matrix.org/v1.19/client-server-api/#secrets
- Matrix Spec v1.19 — Megolm (limitações e ratchet de grupo):
  https://spec.matrix.org/v1.19/olm-megolm/megolm/
- Matrix.org — guia de E2EE para usuários: https://matrix.org/docs/matrix-concepts/end-to-end-encryption/
- Matrix.org — mídia autenticada: https://matrix.org/docs/spec-guides/authed-media-servers/
- Element Docs — verificação de dispositivos:
  https://docs.element.io/latest/element-support/device-verification/how-to-verify-devices/
- Element Docs — recovery key:
  https://docs.element.io/latest/element-support/device-verification/how-to-ensure-you-have-a-recovery-key/
- Element Docs — sessões e configurações de segurança/privacidade:
  https://docs.element.io/latest/element-support/element-webdesktop-client-settings/sessions/

> Observação: os links do spec.matrix.org apontam para a versão v1.19 (a atual no momento da consulta);
> a numeração de seções muda entre versões, então cite por título ("Cross-signing"), não por número.
