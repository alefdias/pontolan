# Changelog — Cais Messenger

## [0.9.18] — 2026-12-30

### Adicionado
- Efeitos pixel do projeto `patch-gg/pixelfx` (244 efeitos, licença MIT) no chat: botão ✨ no compositor, catálogo com categorias e busca, prévia animada e envio para a conversa.
- Efeitos enviados aparecem como cartão animado para os dois lados (`[fx:<id>]`) e podem ser repetidos ou pausados.
- Seletor de emojis ampliado de 20 para 629 emojis em 9 categorias, com busca em português e catálogo local (funciona offline).
- Atribuição da licença do pixelfx em `src/lib/pixelfx/LICENSE` e `src/lib/pixelfx/NOTICE.md`.

### Alterado
- Prévia das conversas, busca no histórico e notificações mostram o nome do efeito (ex.: `✨ Efeito: confetti`) em vez do código `[fx:...]`.

## [0.9.17] — 2026-12-30

### Corrigido
- Reações não aparecem mais como código no histórico: a prévia da conversa mostra o emoji da reação (ex.: `🙏 Reação`) em vez de `[react:...]`.
- Edições, exclusões, votos e confirmações internas deixam de poluir a prévia das conversas e os resultados da busca no histórico.

## [0.9.16] — 2026-12-30

### Alterado
- Filtros da lista de conversas voltam ao formato de botões (Todos, Online, Não lidas e ⭐ Favoritos), mantendo o menu `+` e as demais mudanças da 0.9.15.

## [0.9.15] — 2026-12-30

### Alterado
- Interface simplificada: barra lateral com apenas 4 abas principais (Conversas, Chamadas, Agenda e Ajustes).
- Descobrir na rede, Salas/Grupos, Broadcast, Notas e Chamada em grupo agora ficam no menu `+` dentro de Conversas; Notas também aparece no cabeçalho do chat e a busca no histórico continua em `Ctrl+K`.
- Ajustes reorganizados em 3 seções: Conta (perfil, nome, tema e cor), Privacidade e Rede e Sistema.
- Filtros da lista de conversas viraram um único botão com menu (Todas, Online, Não lidas e Favoritas).

## [0.9.14] — 2026-12-30

### Corrigido
- Reprodução de áudios e imagens direto no chat: habilitado o protocolo `asset` do Tauri e liberado o acesso à pasta interna `cais-messenger` (áudios em `sistema`), a `Downloads` e aos áudios temporários antigos.

## [0.9.13] — 2026-12-30

### Corrigido
- Áudios (mensagens de voz) agora ficam em `%APPDATA%\cais-messenger\sistema\` (Linux: `~/.config/cais-messenger/sistema/`), com migração automática dos áudios antigos em `Downloads`/temporários.
- Ordem de texto e áudio corrigida: o áudio recebido preserva o horário original do remetente.
- Áudios e arquivos enviados para contato offline ficam pendentes e são entregues automaticamente quando ele conectar (inclusive após reiniciar o app).
- Verificação de atualização ao abrir e a cada 1 hora, com notificação nativa do sistema.

## [1.0.0] — 2026-12-10

### Adicionado
- Chat P2P em rede local (LAN), sem contas e sem servidor central, usando porta `47800/TCP`.
- Identificação por nome da máquina na primeira execução.
- Agenda de IPs para conexão rápida pelo nome do computador.
- Envio de arquivos via arrastar e soltar ou botão de anexo.
- Fila de saída automática para mensagens enviadas com a máquina de destino offline.
- Verificação de fingerprint (TOFU) com alerta de segurança em caso de alteração.
- Tema escuro com acento verde (`#0dbd8b`).
- Instalador Windows (`Cais-Messenger-Setup-1.0.0.exe`) via Inno Setup 6 com regra automática no Firewall do Windows.
- Workflow de build automático para Windows no GitHub Actions.

