#!/usr/bin/env bash
# Abre a porta do PontoLAN no firewall do Linux.
# Uso: sudo bash scripts/firewall.sh [--remover]
#
# O app escuta em 47800/TCP. Chamadas de voz/vídeo usam WebRTC (UDP de alta porta)
# entre as máquinas da LAN; em redes domésticas/privadas isso normalmente já é
# permitido. Este script cuida apenas da porta de mensagens.

set -euo pipefail

PORTA="${PONTOLAN_PORTA:-47800}"
PROTO="tcp"
REMOVER=0

for arg in "$@"; do
  case "$arg" in
    --remover|--remove|-r) REMOVER=1 ;;
    --porta=*) PORTA="${arg#*=}" ;;
    -h|--help)
      cat <<'AJUDA'
Uso: sudo bash scripts/firewall.sh [--remover] [--porta=N]

  --remover   fecha a porta em vez de abrir
  --porta=N   porta TCP (padrão: 47800, ou $PONTOLAN_PORTA)

Detecta ufw ou firewalld automaticamente. Se nenhum estiver ativo,
apenas informa que não há firewall configurado.
AJUDA
      exit 0
      ;;
  esac
done

if [[ "$(id -u)" -ne 0 ]]; then
  echo "execute com sudo: sudo bash scripts/firewall.sh $*" >&2
  exit 1
fi

if ! [[ "$PORTA" =~ ^[0-9]+$ ]] || (( PORTA < 1 || PORTA > 65535 )); then
  echo "porta invalida: $PORTA" >&2
  exit 1
fi

acao() {
  if (( REMOVER )); then echo "fechando $1"; else echo "abrindo $1"; fi
}

aplicar_ufw() {
  acao "porta ${PORTA}/${PROTO} no ufw"
  if (( REMOVER )); then
    ufw delete allow "${PORTA}/${PROTO}" >/dev/null 2>&1 || true
    echo "regra removida (se existia)."
  else
    ufw allow "${PORTA}/${PROTO}" comment 'PontoLAN' >/dev/null
    echo "regra criada: ${PORTA}/${PROTO} (comentario: PontoLAN)"
  fi
  ufw status | sed -n '1,12p' || true
}

aplicar_firewalld() {
  local zona
  zona="$(firewall-cmd --get-default-zone 2>/dev/null || echo public)"
  acao "porta ${PORTA}/${PROTO} na zona ${zona} do firewalld"
  if (( REMOVER )); then
    firewall-cmd --permanent --zone="$zona" --remove-port="${PORTA}/${PROTO}" >/dev/null
  else
    firewall-cmd --permanent --zone="$zona" --add-port="${PORTA}/${PROTO}" >/dev/null
  fi
  firewall-cmd --reload >/dev/null
  echo "ok. porta ${PORTA}/${PROTO} $( (( REMOVER )) && echo fechada || echo aberta ) na zona ${zona}."
}

if command -v ufw >/dev/null 2>&1 && ufw status 2>/dev/null | grep -qi '^Status: active'; then
  aplicar_ufw
elif command -v firewall-cmd >/dev/null 2>&1 && firewall-cmd --state >/dev/null 2>&1; then
  aplicar_firewalld
elif command -v ufw >/dev/null 2>&1; then
  echo "ufw instalado mas inativo — nada a fazer."
  echo "para ativar: ufw enable && sudo bash scripts/firewall.sh"
else
  echo "nenhum firewall ativo detectado (ufw/firewalld) — a porta ${PORTA}/${PROTO} ja esta livre."
fi
