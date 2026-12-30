# Política de Segurança — PontoLAN

## Como relatar uma vulnerabilidade
Se você encontrar uma falha de segurança, **não abra uma issue pública**.
Entre em contato diretamente com o mantenedor por canal privado, descrevendo:
- Passos para reproduzir o problema;
- Versão do PontoLAN afetada;
- Impacto observado.

## Escopo
Estão no escopo de análise:
- Protocolo de comunicação na porta `47800/TCP`;
- Handshake criptográfico e verificação de fingerprint (TOFU);
- Armazenamento local de mensagens e contatos;
- Transferência de arquivos e validação de hash.

## Fora do escopo
- Rede local hostil ou comprometida por invasores ativos;
- Máquina já infectada por malware;
- Sistema operacional Windows desatualizado ou sem proteção básica.

## Compromissos
- O PontoLAN **não coleta telemetria** nem envia dados para fora da rede local.
- Chaves privadas, certificados `.pfx` e senhas **nunca** são versionados neste repositório.

