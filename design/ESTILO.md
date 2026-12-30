# Guia de Estilo — PontoLAN

Referência visual para conferir a interface real em relação às telas de `design/telas/`.

## Paleta
Usar exatamente os tokens de [paleta.md](file:///home/alef/PontoLAN/design/paleta.md), com destaque para o verde `#0dbd8b` sobre fundo escuro (`#0b0f14` / `#11161d`).

## Escala de Espaçamento
- `4px` — micro-espaçamento (entre ícone e badge, padding interno fino)
- `8px` — espaçamento compacto (entre itens de lista, botões em barra)
- `12px` — padrão interno de cartões, inputs e bolhas
- `16px` — padding de painéis e cabeçalhos
- `24px` — espaçamento de modais e seções principais

## Tipografia
- Família: `Inter, "Segoe UI", system-ui, -apple-system, sans-serif`
- Títulos de modal / conversa: `18px` (`font-weight: 600`)
- Texto principal (mensagens, contatos): `14px` (`line-height: 1.45`)
- Metadados (horário, IP, status): `12px` (`#9aa8b8` ou `#637282`)

## Raios de Borda
- `6px` — inputs e botões secundários
- `8px` — cartões de arquivo, itens ativos da sidebar
- `12px` — bolhas de mensagem e modais
- `9999px` — indicadores de status (online/offline) e badges

## Estados e Acessibilidade
- **Altura mínima de botão:** `32px` (alvos clicáveis confortáveis).
- **Hover:** fundo `#1e2733` em itens neutros; `#0aa67a` em botões primários (`#0dbd8b`).
- **Foco visível:** contorno `2px solid #0dbd8b` com `outline-offset: 2px`.
- **Desabilitado:** `opacity: 0.45`, `cursor: not-allowed`.
- **Contraste mínimo:** `4.5:1` para texto normal (`#f3f6fa` sobre `#0b0f14`/`#11161d`/`#171e28`; `#0b0f14` sobre `#0dbd8b`).

