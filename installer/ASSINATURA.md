# Assinatura de Código — PontoLAN

Este guia explica como funciona a assinatura digital de executáveis no Windows e quais opções existem para o **PontoLAN**.

---

## Por que o Windows mostra "Editor desconhecido" (SmartScreen)?

Quando um arquivo `.exe` não possui assinatura digital emitida por uma Autoridade Certificadora (CA) reconhecida pela Microsoft, o **Windows Defender SmartScreen** exibe um aviso de "O Windows protegeu o computador" ou "Editor desconhecido".

- Isso **não** indica vírus ou malware.
- Indica apenas que o arquivo ainda não tem reputação acumulada nem certificado comercial associado.
- Em redes locais internas, o usuário pode clicar em **"Mais informações" → "Executar assim mesmo"** para prosseguir.

---

## Opções de Certificado

1. **OV / EV Code Signing (Certificado Comercial)**
   - Compra anual junto a uma Autoridade Certificadora (ex.: DigiCert, Sectigo, GlobalSign).
   - Exige token USB físico ou HSM em nuvem.
   - Reduz (ou elimina, no caso de EV/reputação) os avisos do SmartScreen.

2. **Azure Trusted Signing**
   - Serviço de assinatura em nuvem da Microsoft.
   - Exige cadastro e histórico verificável de empresa/organização.
   - Integra bem com pipelines de CI/CD.

3. **Sem Certificado (distribuição interna)**
   - Viável para uso em rede local controlada (ex.: `farmacia`, `manutenção`, `cozinha`).
   - Basta orientar quem instala a aceitar o aviso inicial do SmartScreen.

---

## Regra de Segurança do Repositório

- O repositório **nunca** armazena arquivos `.pfx`, chaves privadas nem senhas.
- Em automações (GitHub Actions), o certificado e a senha devem ficar exclusivamente em **Secrets** (`WIN_CERT_BASE64` e `WIN_CERT_PASSWORD`).

