#!/usr/bin/env python3
"""Captura prints reais das telas do PontoLAN usando Chrome headless + CDP.

O app é servido a partir de `dist/` (rode `npm run build` antes) e o backend
Tauri é substituído por um mock injetado via `Page.addScriptToEvaluateOnNewDocument`.
Nenhuma dependência externa é necessária além de `google-chrome` e da biblioteca
padrão do Python.

Uso:
    npm run build
    python3 scripts/capture_screenshots.py
    python3 scripts/capture_screenshots.py --only termos,conversas
"""

from __future__ import annotations

import argparse
import base64
import functools
import hashlib
import http.server
import json
import os
import secrets
import shutil
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import time
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / "dist"
OUT_DIR = ROOT / "docs" / "screenshots"
CHROME = shutil.which("google-chrome") or shutil.which("chromium") or shutil.which("chromium-browser")
VIEWPORT = (1180, 760)


# ---------------------------------------------------------------------------
# Servidor HTTP estático para `dist/`
# ---------------------------------------------------------------------------

class QuietHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, format, *args):  # noqa: A003
        pass


def start_static_server():
    handler = functools.partial(QuietHandler, directory=str(DIST))
    httpd = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    port = httpd.server_address[1]
    thread = threading.Thread(target=httpd.serve_forever, daemon=True)
    thread.start()
    return httpd, port


# ---------------------------------------------------------------------------
# Cliente WebSocket mínimo (RFC 6455) — suficiente para o CDP local
# ---------------------------------------------------------------------------

class WebSocket:
    def __init__(self, url: str, timeout: float = 20.0):
        parsed = urllib.parse.urlparse(url)
        host = parsed.hostname or "127.0.0.1"
        port = parsed.port or 80
        path = parsed.path or "/"
        if parsed.query:
            path += "?" + parsed.query
        self.sock = socket.create_connection((host, port), timeout=timeout)
        self.sock.settimeout(timeout)
        key = base64.b64encode(secrets.token_bytes(16)).decode("ascii")
        req = (
            f"GET {path} HTTP/1.1\r\n"
            f"Host: {host}:{port}\r\n"
            "Upgrade: websocket\r\n"
            "Connection: Upgrade\r\n"
            f"Sec-WebSocket-Key: {key}\r\n"
            "Sec-WebSocket-Version: 13\r\n\r\n"
        )
        self.sock.sendall(req.encode("ascii"))
        raw = b""
        while b"\r\n\r\n" not in raw:
            chunk = self.sock.recv(4096)
            if not chunk:
                raise RuntimeError("handshake WebSocket encerrado")
            raw += chunk
        head, _, rest = raw.partition(b"\r\n\r\n")
        if b" 101 " not in head.split(b"\r\n", 1)[0]:
            raise RuntimeError(f"handshake WebSocket falhou: {head[:120]!r}")
        self._buf = bytearray(rest)

    def _recv_exact(self, n: int) -> bytes:
        while len(self._buf) < n:
            chunk = self.sock.recv(max(4096, n - len(self._buf)))
            if not chunk:
                raise RuntimeError("conexão WebSocket encerrada")
            self._buf.extend(chunk)
        out = bytes(self._buf[:n])
        del self._buf[:n]
        return out

    def _send_frame(self, opcode: int, payload: bytes):
        mask = os.urandom(4)
        header = bytearray([0x80 | opcode])
        n = len(payload)
        if n < 126:
            header.append(0x80 | n)
        elif n < 65536:
            header.append(0x80 | 126)
            header.extend(struct.pack(">H", n))
        else:
            header.append(0x80 | 127)
            header.extend(struct.pack(">Q", n))
        header.extend(mask)
        masked = bytes(b ^ mask[i % 4] for i, b in enumerate(payload))
        self.sock.sendall(bytes(header) + masked)

    def send_text(self, text: str):
        self._send_frame(0x1, text.encode("utf-8"))

    def recv_text(self) -> str:
        chunks = bytearray()
        while True:
            b1, b2 = self._recv_exact(2)
            fin = bool(b1 & 0x80)
            opcode = b1 & 0x0F
            masked = bool(b2 & 0x80)
            length = b2 & 0x7F
            if length == 126:
                length = struct.unpack(">H", self._recv_exact(2))[0]
            elif length == 127:
                length = struct.unpack(">Q", self._recv_exact(8))[0]
            mask = self._recv_exact(4) if masked else None
            payload = self._recv_exact(length)
            if mask:
                payload = bytes(b ^ mask[i % 4] for i, b in enumerate(payload))
            if opcode == 0x9:  # ping
                self._send_frame(0xA, payload)
                continue
            if opcode == 0xA:  # pong
                continue
            if opcode == 0x8:  # close
                raise RuntimeError("WebSocket fechado pelo Chrome")
            chunks.extend(payload)
            if fin:
                return chunks.decode("utf-8")

    def close(self):
        try:
            self._send_frame(0x8, b"")
        except Exception:
            pass
        try:
            self.sock.close()
        except Exception:
            pass


class CDP:
    def __init__(self, ws: WebSocket):
        self.ws = ws
        self.next_id = 1
        self.events = []

    def call(self, method: str, params: dict | None = None, timeout: float = 20.0):
        msg_id = self.next_id
        self.next_id += 1
        payload = {"id": msg_id, "method": method}
        if params:
            payload["params"] = params
        self.ws.send_text(json.dumps(payload))
        deadline = time.time() + timeout
        while time.time() < deadline:
            msg = json.loads(self.ws.recv_text())
            if msg.get("id") == msg_id:
                if "error" in msg:
                    raise RuntimeError(f"CDP {method} falhou: {msg['error']}")
                return msg.get("result", {})
            self.events.append(msg)
        raise TimeoutError(f"timeout aguardando CDP {method}")

    def evaluate(self, expression: str, await_promise: bool = True):
        res = self.call(
            "Runtime.evaluate",
            {
                "expression": expression,
                "awaitPromise": await_promise,
                "returnByValue": True,
            },
        )
        if "exceptionDetails" in res:
            details = res["exceptionDetails"]
            exc = details.get("exception", {})
            desc = exc.get("description") or details.get("text") or "erro JS"
            raise RuntimeError(f"JS falhou: {desc}")
        return res.get("result", {}).get("value")


# ---------------------------------------------------------------------------
# Mock do backend Tauri (executado antes de qualquer script do app)
# ---------------------------------------------------------------------------

MOCK_JS = r"""
(() => {
  const now = Date.now();
  const min = (m) => now - m * 60 * 1000;
  const yesterday = now - 24 * 60 * 60 * 1000;

  const callbacks = new Map();
  const listeners = {};
  let nextCb = 1;

  const status = {
    nome: 'recepcao',
    host: '192.168.1.10',
    porta: 47800,
    fingerprint: 'a7f3c9d1e2b4f6a8c0d2e4f6a8b0c2d4e6f8a0b2c4d6e8f0a2b4c6d8e0f2a4b6',
    ips: ['192.168.1.10'],
    dados: 'C:\\Users\\Alef\\AppData\\Roaming\\br.com.pontolan',
    versao: '0.9.20',
    online: 4,
    chamadas_perdidas: 2,
    invisivel: false
  };

  const contatos = [
    { nome: 'farmacia', host: '192.168.1.21', porta: 47800, mac: '3C:52:82:1A:4B:10', online: true },
    { nome: 'cozinha', host: '192.168.1.22', porta: 47800, mac: '8C:16:45:2B:7C:21', online: true },
    { nome: 'manutencao', host: '192.168.1.23', porta: 47800, mac: 'A4:5E:60:3D:9F:32', online: false },
    { nome: 'estoque', host: '192.168.1.24', porta: 47800, mac: 'D8:BB:C1:4E:0A:43', online: true },
    { nome: 'escritorio', host: '192.168.1.25', porta: 47800, mac: '70:85:C2:5F:1B:54', online: true }
  ];

  const conversas = [
    { nome: 'farmacia', online: true, nao_lidas: 0, previa: 'Pedido #482 confirmado, pode separar', ts: min(2) },
    { nome: 'cozinha', online: true, nao_lidas: 2, previa: 'O almoço sai às 11:30 hoje', ts: min(8) },
    { nome: 'estoque', online: true, nao_lidas: 1, previa: 'Chegou a caixa de luvas', ts: min(25) },
    { nome: 'manutencao', online: false, nao_lidas: 0, previa: 'Vou trocar o cabo do corredor', ts: min(70) },
    { nome: 'escritorio', online: true, nao_lidas: 0, previa: 'Nota fiscal enviada', ts: min(125) }
  ];

  const descobertos = [
    { nome: 'oficina', host: '192.168.1.31', porta: 47800 },
    { nome: 'almoxarifado', host: '192.168.1.32', porta: 47800 },
    { nome: 'laboratorio', host: '192.168.1.33', porta: 47800 }
  ];

  const msgsFarmacia = [
    { id: 'm1', contato: 'farmacia', direcao: 'recebida', texto: 'Bom dia! Já separou o pedido da clínica?', ts: yesterday + 9 * 3600 * 1000 + 12 * 60000, status: 'lida' },
    { id: 'm2', contato: 'farmacia', direcao: 'enviada', texto: 'Bom dia, sim! Estou conferindo os itens agora.', ts: yesterday + 9 * 3600 * 1000 + 13 * 60000, status: 'lida' },
    { id: 'm3', contato: 'farmacia', direcao: 'recebida', texto: 'Perfeito. O pedido #482 tem 12 caixas de dipirona e 8 de soro.', ts: min(48), status: 'lida' },
    { id: 'm4', contato: 'farmacia', direcao: 'enviada', texto: 'Anotado. Vou embalar com etiqueta de urgência.', ts: min(45), status: 'lida' },
    { id: 'm5', contato: 'farmacia', direcao: 'recebida', texto: 'Obrigado! Pode deixar na recepção que eu passo aí.', ts: min(41), status: 'lida' },
    { id: 'm6', contato: 'farmacia', direcao: 'enviada', tipo: 'arquivo', texto: '', ts: min(38), status: 'lida', arquivo: { nome: 'pedido-482.pdf', tamanho: 184320, sha256: '9f2a4c7b1d3e5f60' } },
    { id: 'm7', contato: 'farmacia', direcao: 'enviada', texto: 'Combinado, aviso quando estiver pronto.', ts: min(36), status: 'entregue' },
    { id: 'm8', contato: 'farmacia', direcao: 'recebida', texto: 'Pedido #482 confirmado, pode separar', ts: min(2), status: 'lida' }
  ];

  const mensagensPorContato = {
    farmacia: msgsFarmacia,
    cozinha: [
      { id: 'c1', contato: 'cozinha', direcao: 'recebida', texto: 'O almoço sai às 11:30 hoje', ts: min(8), status: 'lida' }
    ],
    estoque: [
      { id: 'e1', contato: 'estoque', direcao: 'recebida', texto: 'Chegou a caixa de luvas', ts: min(25), status: 'lida' }
    ],
    manutencao: [
      { id: 'mn1', contato: 'manutencao', direcao: 'enviada', texto: 'Vou trocar o cabo do corredor', ts: min(70), status: 'entregue' }
    ],
    escritorio: [
      { id: 'es1', contato: 'escritorio', direcao: 'enviada', texto: 'Nota fiscal enviada', ts: min(125), status: 'lida' }
    ]
  };

  const resultadosBusca = [
    { id: 'm8', contato: 'farmacia', texto: 'Pedido #482 confirmado, pode separar', ts: min(2), tipo: 'texto' },
    { id: 'e2', contato: 'estoque', texto: 'Chegou o pedido de embalagens da semana', ts: min(18), tipo: 'texto' },
    { id: 'm1', contato: 'farmacia', texto: 'Bom dia! Já separou o pedido da clínica?', ts: yesterday + 9 * 3600 * 1000 + 12 * 60000, tipo: 'texto' },
    { id: 'c2', contato: 'cozinha', texto: 'O pedido de gás foi aprovado pelo escritório', ts: min(55), tipo: 'texto' },
    { id: 'mn2', contato: 'manutencao', texto: 'Pedido de compra do cabo enviado ao fornecedor', ts: min(95), tipo: 'texto' }
  ];

  const chamadas = [
    { id: 'ch1', contato: 'farmacia', video: false, direcao: 'recebida', status: 'perdida', inicio: min(12), duracao: 0 },
    { id: 'ch2', contato: 'cozinha', video: true, direcao: 'enviada', status: 'atendida', inicio: min(35), duracao: 184 },
    { id: 'ch3', contato: 'manutencao', video: false, direcao: 'enviada', status: 'falhou', inicio: min(62), duracao: 0 },
    { id: 'ch4', contato: 'estoque', video: false, direcao: 'recebida', status: 'atendida', inicio: min(180), duracao: 42 },
    { id: 'ch5', contato: 'farmacia', video: false, direcao: 'enviada', status: 'recusada', inicio: yesterday, duracao: 0 },
    { id: 'ch6', contato: 'escritorio', video: true, direcao: 'enviada', status: 'atendida', inicio: yesterday - 3600 * 1000, duracao: 623 },
    { id: 'ch7', contato: 'cozinha', video: false, direcao: 'recebida', status: 'perdida', inicio: yesterday - 7200 * 1000, duracao: 0 }
  ];

  function mockInvoke(cmd, args = {}) {
    const fresh = localStorage.getItem('__mock_fresh') === '1';
    switch (cmd) {
      case 'status': return fresh
        ? { ...status, nome: '', online: 0, chamadas_perdidas: 0 }
        : status;
      case 'list_contacts': return fresh ? [] : contatos;
      case 'list_conversations': return fresh ? [] : conversas;
      case 'discovered': return fresh ? [] : descobertos;
      case 'list_messages': return fresh ? [] : (mensagensPorContato[args.nome] || []);
      case 'search_messages': {
        if (fresh) return [];
        const termo = String(args.termo || '').toLowerCase();
        return resultadosBusca.filter((m) => !termo || m.texto.toLowerCase().includes(termo));
      }
      case 'list_calls': return fresh ? [] : chamadas;
      case 'mark_read':
      case 'mark_calls_seen':
      case 'set_presence':
      case 'log_call':
      case 'call_signal':
      case 'remote_signal':
      case 'remote_input':
      case 'send_message':
      case 'send_file':
      case 'send_path':
      case 'typing':
      case 'accept_file':
      case 'reject_file':
      case 'cancel_file':
      case 'clear_conversation':
      case 'remove_contact':
      case 'add_contact':
      case 'update_contact':
      case 'set_contact_mac':
      case 'set_privacy':
      case 'update_settings':
      case 'wake_on_lan':
      case 'discover_now':
      case 'open_file':
      case 'open_folder':
      case 'show_toast_popup':
        return null;
      case 'connect': return { ok: true, nome: args.nome || 'farmacia' };
      case 'diagnose': return args.nome === 'manutencao'
        ? { ok: false, mensagem: 'sem resposta' }
        : { ok: true, latencia_ms: 12 };
      case 'request_peer_by_ip': return { status: 'pendente' };
      case 'respond_pair_request': return null;
      case 'export_contacts': return { caminho: 'C:\\Users\\Alef\\Documents\\agenda-pontolan.json' };
      case 'import_contacts': return { importados: 5 };
      case 'plugin:event|listen': {
        const h = args.handler;
        if (!listeners[args.event]) listeners[args.event] = [];
        listeners[args.event].push(h);
        return h;
      }
      case 'plugin:event|unlisten': {
        const arr = listeners[args.event] || [];
        listeners[args.event] = arr.filter((h) => h !== args.eventId);
        return null;
      }
      case 'plugin:event|emit':
      case 'plugin:event|emit_to':
        return null;
      case 'plugin:window|is_focused': return true;
      case 'plugin:window|is_visible': return true;
      case 'plugin:window|is_maximized': return false;
      case 'plugin:window|is_minimized': return false;
      case 'plugin:window|is_fullscreen': return false;
      case 'plugin:window|is_decorated': return true;
      case 'plugin:window|is_resizable': return true;
      case 'plugin:window|theme': return 'light';
      case 'plugin:window|scale_factor': return 1;
      case 'plugin:window|inner_size': return { width: 1180, height: 760 };
      case 'plugin:window|outer_size': return { width: 1180, height: 760 };
      case 'plugin:window|inner_position': return { x: 0, y: 0 };
      case 'plugin:window|outer_position': return { x: 0, y: 0 };
      case 'plugin:window|title': return 'PontoLAN';
      case 'plugin:image|new': return 1;
      case 'plugin:updater|check': return null;
      case 'plugin:updater|download_and_install': return null;
      case 'plugin:notification|is_permission_granted': return false;
      case 'plugin:notification|request_permission': return 'denied';
      case 'plugin:dialog|open': return null;
      case 'plugin:process|restart': return null;
      default: return null;
    }
  }

  window.__TAURI_INTERNALS__ = {
    metadata: {
      currentWindow: { label: 'main' },
      currentWebview: { label: 'main', windowLabel: 'main' }
    },
    transformCallback(callback, once = false) {
      const id = nextCb++;
      callbacks.set(id, (data) => {
        if (once) callbacks.delete(id);
        if (typeof callback === 'function') callback(data);
      });
      return id;
    },
    unregisterCallback(id) { callbacks.delete(id); },
    convertFileSrc(path) { return path; },
    invoke(cmd, args) {
      try {
        return Promise.resolve(mockInvoke(cmd, args || {}));
      } catch (err) {
        return Promise.reject(err);
      }
    }
  };

  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = {
    unregisterListener(event, id) {
      listeners[event] = (listeners[event] || []).filter((h) => h !== id);
    }
  };

  window.__mockListeners = listeners;
  window.__emitMock = (event, payload) => {
    for (const h of [...(listeners[event] || [])]) {
      const cb = callbacks.get(h);
      if (cb) {
        try { cb({ event, id: h, payload }); } catch (err) { console.error('mock emit', err); }
      }
    }
  };
})();
"""


# ---------------------------------------------------------------------------
# Dados auxiliares por cenário (localStorage)
# ---------------------------------------------------------------------------

TERMOS_ACEITOS = json.dumps(
    {"versao": "1.0", "aceito": True, "aceitoEm": "2026-12-30T12:00:00.000Z"},
    separators=(",", ":"),
)

BASE_STORAGE = {
    "pontolan_nome_definido": "1",
    "pontolan_termos_aceitos": TERMOS_ACEITOS,
    "pontolan_idioma": "pt-BR",
    "pontolan_theme": "light",
    "pontolan_status": "disponivel",
    "pontolan_favoritos": json.dumps(["farmacia"]),
    "pontolan_notas": json.dumps(
        [
            {"id": 3, "texto": "Pedido #482 separado e etiquetado", "data": "10:38"},
            {"id": 2, "texto": "Ligar para fornecedor de embalagens — ramal 204", "data": "10:15"},
            {"id": 1, "texto": "Conferir validade dos itens da prateleira B", "data": "09:40"},
        ],
        ensure_ascii=False,
    ),
    "pontolan_lembretes": json.dumps(
        [{"id": 101, "texto": "Conferir entrega da farmácia", "disparaEm": int(time.time() * 1000) + 15 * 60 * 1000}],
        ensure_ascii=False,
    ),
    "pontolan_grupos": json.dumps(
        [
            {"id": "geral", "nome": "Geral", "membros": ["farmacia", "cozinha", "estoque"]},
            {"id": "plantao", "nome": "Plantão", "membros": ["farmacia", "manutencao", "recepcao"]},
        ],
        ensure_ascii=False,
    ),
    "pontolan_grupo_msgs": json.dumps(
        [
            {"id": "g1", "grupo": "Geral", "de": "farmacia", "texto": "Bom dia a todos! O pedido #482 já está separado.", "hora": "09:20", "eu": False},
            {"id": "g2", "grupo": "Geral", "de": "cozinha", "texto": "Obrigada! Aviso quando o almoço estiver pronto.", "hora": "09:24", "eu": False},
            {"id": "g3", "grupo": "Geral", "de": "recepcao", "texto": "Vou buscar as caixas na recepção às 11h.", "hora": "09:31", "eu": True},
        ],
        ensure_ascii=False,
    ),
    "pontolan_broadcasts": json.dumps(
        [
            {
                "id": "av-1",
                "texto": "Reunião geral às 15h na sala de treinamento.",
                "hora": "08:45",
                "alvos": ["farmacia", "cozinha", "manutencao", "estoque", "escritorio"],
                "confirmados": ["farmacia", "cozinha", "estoque"],
            }
        ],
        ensure_ascii=False,
    ),
}


# ---------------------------------------------------------------------------
# Navegação / ações na página
# ---------------------------------------------------------------------------

class Page:
    def __init__(self, cdp: CDP, url: str):
        self.cdp = cdp
        self.url = url

    def wait_js(self, expression: str, timeout: float = 10.0, label: str | None = None):
        deadline = time.time() + timeout
        last_err = None
        while time.time() < deadline:
            try:
                if self.cdp.evaluate(expression):
                    return
            except Exception as err:  # página recarregando etc.
                last_err = err
            time.sleep(0.08)
        raise TimeoutError(f"timeout aguardando: {label or expression} ({last_err or 'falso'})")

    def wait_ms(self, ms: int):
        time.sleep(ms / 1000.0)

    def boot(self, storage: dict[str, str | None], wait_selector: str = ".app"):
        merged = {**BASE_STORAGE, **storage}
        data = json.dumps({k: v for k, v in merged.items() if v is not None})
        self.cdp.evaluate(
            f"""(() => {{
                localStorage.clear();
                const items = {data};
                for (const [k, v] of Object.entries(items)) localStorage.setItem(k, v);
            }})()"""
        )
        self.cdp.call("Page.reload", {"ignoreCache": True})
        self.wait_js("document.readyState === 'complete'", label="documento pronto")
        self.wait_js(f"!!document.querySelector({json.dumps(wait_selector)})", label=wait_selector)
        self.wait_ms(450)

    def click_title(self, title: str):
        ok = self.cdp.evaluate(
            f"""(() => {{
                const el = [...document.querySelectorAll('[title]')].find(
                    (e) => e.getAttribute('title') === {json.dumps(title)}
                );
                if (!el) return false;
                el.click();
                return true;
            }})()"""
        )
        if not ok:
            raise RuntimeError(f"elemento com title={title!r} não encontrado")

    def click_text(self, selector: str, text: str, exact: bool = False):
        ok = self.cdp.evaluate(
            f"""(() => {{
                const els = [...document.querySelectorAll({json.dumps(selector)})];
                const el = els.find((e) => {{
                    const t = (e.textContent || '').replace(/\\s+/g, ' ').trim();
                    return {json.dumps(exact)} ? t === {json.dumps(text)} : t.includes({json.dumps(text)});
                }});
                if (!el) return false;
                el.click();
                return true;
            }})()"""
        )
        if not ok:
            raise RuntimeError(f"elemento {selector} com texto {text!r} não encontrado")

    def click_conv(self, nome: str):
        ok = self.cdp.evaluate(
            f"""(() => {{
                const btn = [...document.querySelectorAll('.conv')].find(
                    (b) => (b.querySelector('.conv-nome')?.textContent || '').trim() === {json.dumps(nome)}
                );
                if (!btn) return false;
                btn.click();
                return true;
            }})()"""
        )
        if not ok:
            raise RuntimeError(f"conversa {nome!r} não encontrada")

    def screenshot(self, path: Path):
        res = self.cdp.call("Page.captureScreenshot", {"format": "png", "fromSurface": True})
        path.write_bytes(base64.b64decode(res["data"]))
        print(f"  ✓ {path.relative_to(ROOT)}")


def open_conversation(page: Page, nome: str = "farmacia"):
    page.click_conv(nome)
    page.wait_js("document.querySelectorAll('.bubble').length > 0", label="mensagens carregadas")
    page.wait_ms(250)


def open_menu_item(page: Page, texto: str):
    page.click_text(".btn-mais", "+")
    page.wait_js("!!document.querySelector('.menu-mais-item')", label="menu +")
    page.click_text(".menu-mais-item", texto)
    page.wait_ms(250)


# ---------------------------------------------------------------------------
# Cenários
# ---------------------------------------------------------------------------

def shot_termos(page: Page):
    page.boot({"pontolan_termos_aceitos": None}, wait_selector=".termos-modal")
    page.wait_js("!!document.querySelector('.termos-texto')", label="texto dos termos")
    page.wait_ms(300)
    page.screenshot(OUT_DIR / "01-termos.png")


def shot_termos_fim(page: Page):
    page.boot({"pontolan_termos_aceitos": None}, wait_selector=".termos-modal")
    page.wait_js("!!document.querySelector('.termos-texto')", label="texto dos termos")
    page.cdp.evaluate(
        """(() => {
            const el = document.querySelector('.termos-texto');
            el.scrollTop = el.scrollHeight;
            el.dispatchEvent(new Event('scroll'));
        })()"""
    )
    page.wait_js("!!document.querySelector('.termos-status.ok')", label="fim dos termos")
    page.cdp.evaluate("document.querySelector('.termos-check input').click()")
    page.wait_js("!document.querySelector('.termos-acoes button').disabled", label="aceite liberado")
    page.wait_ms(200)
    page.screenshot(OUT_DIR / "02-termos-fim.png")


def shot_onboarding(page: Page):
    page.boot(
        {
            "__mock_fresh": "1",
            "pontolan_nome_definido": None,
            "pontolan_favoritos": None,
            "pontolan_notas": None,
            "pontolan_lembretes": None,
            "pontolan_grupos": None,
            "pontolan_grupo_msgs": None,
            "pontolan_broadcasts": None,
        },
        wait_selector=".onb-card",
    )
    page.wait_ms(300)
    page.screenshot(OUT_DIR / "03-onboarding.png")


def shot_conversas(page: Page):
    page.boot({})
    open_conversation(page, "farmacia")
    page.wait_js(
        "document.querySelectorAll('.bubble').length >= 8",
        label="conversa completa",
    )
    page.wait_ms(300)
    page.screenshot(OUT_DIR / "04-conversas.png")


def shot_agenda(page: Page):
    page.boot({})
    page.click_title("Agenda de IPs")
    page.wait_js("!!document.querySelector('.agenda-lista .agenda-item')", label="agenda")
    page.wait_ms(250)
    # Testa o primeiro contato para exibir o diagnóstico (latência) na lista.
    page.cdp.evaluate(
        """(() => {
            const item = [...document.querySelectorAll('.agenda-item')].find(
                (i) => (i.querySelector('strong')?.textContent || '').trim() === 'farmacia'
            );
            if (!item) return;
            const btn = [...item.querySelectorAll('button')].find(
                (b) => (b.textContent || '').trim() === 'Testar'
            );
            if (btn) btn.click();
        })()"""
    )
    page.wait_js("!!document.querySelector('.agenda-item .tag.ok')", label="diagnóstico")
    # O diagnóstico exibe um toast por ~4 s; aguarda sumir para não cobrir os botões.
    page.wait_js("!document.querySelector('.toast')", timeout=8, label="toast do diagnóstico")
    page.wait_ms(200)
    page.screenshot(OUT_DIR / "05-agenda.png")


def shot_chamadas(page: Page):
    page.boot({})
    page.click_title("Histórico de chamadas")
    page.wait_js("document.querySelectorAll('.lista .item').length >= 5", label="chamadas")
    page.wait_ms(300)
    page.screenshot(OUT_DIR / "06-chamadas.png")


def shot_busca(page: Page):
    page.boot({})
    open_menu_item(page, "Buscar no histórico")
    page.wait_js("!!document.querySelector('.campo')", label="campo de busca")
    page.wait_ms(250)
    page.cdp.evaluate(
        """(() => {
            const inp = document.querySelector('.campo');
            const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
            setter.call(inp, 'pedido');
            inp.dispatchEvent(new Event('input', { bubbles: true }));
        })()"""
    )
    page.wait_js("document.querySelectorAll('.lista .item').length >= 3", label="resultados da busca")
    page.wait_ms(300)
    page.screenshot(OUT_DIR / "07-busca.png")


def shot_ajustes_conta(page: Page):
    page.boot({})
    page.click_title("Ajustes do sistema")
    page.wait_js("!!document.querySelector('.set-tabs')", label="ajustes")
    page.wait_ms(350)
    page.screenshot(OUT_DIR / "08-ajustes-conta.png")


def shot_ajustes_privacidade(page: Page):
    page.boot({})
    page.click_title("Ajustes do sistema")
    page.wait_js("!!document.querySelector('.set-tabs')", label="ajustes")
    page.click_text(".set-tab", "Privacidade")
    page.wait_js("!!document.querySelector('.set-priv-card')", label="privacidade")
    page.wait_ms(300)
    page.screenshot(OUT_DIR / "09-ajustes-privacidade.png")


def shot_ajustes_sistema(page: Page):
    page.boot({})
    page.click_title("Ajustes do sistema")
    page.wait_js("!!document.querySelector('.set-tabs')", label="ajustes")
    page.click_text(".set-tab", "Sistema")
    page.wait_js("!!document.querySelector('.set-idiomas')", label="sistema")
    page.wait_ms(300)
    page.screenshot(OUT_DIR / "10-ajustes-sistema.png")


def shot_descobrir(page: Page):
    page.boot({})
    open_menu_item(page, "Descobrir na rede")
    page.wait_js("document.querySelectorAll('.desc-item').length >= 3", label="descobertos")
    page.wait_ms(300)
    page.screenshot(OUT_DIR / "11-descobrir.png")


def shot_grupos(page: Page):
    page.boot({})
    open_menu_item(page, "Novo grupo (Salas)")
    page.wait_js("document.querySelectorAll('.grp-msg').length >= 2", label="grupo")
    page.wait_ms(300)
    page.screenshot(OUT_DIR / "12-grupos.png")


def shot_broadcast(page: Page):
    page.boot({})
    open_menu_item(page, "Enviar aviso para todos")
    page.wait_js("!!document.querySelector('.bc-form textarea')", label="broadcast")
    page.cdp.evaluate(
        """(() => {
            const ta = document.querySelector('.bc-form textarea');
            const setter = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value').set;
            setter.call(ta, 'Lembrar todos: inventário na sexta-feira às 16h.');
            ta.dispatchEvent(new Event('input', { bubbles: true }));
        })()"""
    )
    page.wait_ms(300)
    page.screenshot(OUT_DIR / "13-broadcast.png")


def shot_notas(page: Page):
    page.boot({})
    open_menu_item(page, "Notas e lembretes")
    page.wait_js("document.querySelectorAll('.nota-item').length >= 2", label="notas")
    page.wait_ms(300)
    page.screenshot(OUT_DIR / "14-notas.png")


def shot_chamada(page: Page):
    page.boot({})
    open_conversation(page, "farmacia")
    page.wait_js(
        "window.__mockListeners && window.__mockListeners['chamada-sinal'] && window.__mockListeners['chamada-sinal'].length > 0",
        label="listener de chamada",
    )
    page.cdp.evaluate(
        """window.__emitMock('chamada-sinal', {
            nome: 'cozinha',
            sinal: {
                tipo: 'offer',
                video: true,
                sdp: 'v=0\\r\\no=- 4611731400430051336 2 IN IP4 127.0.0.1\\r\\ns=-\\r\\nt=0 0\\r\\na=group:BUNDLE 0 1\\r\\nm=video 9 UDP/TLS/RTP/SAVPF 96\\r\\nc=IN IP4 0.0.0.0\\r\\n'
            }
        })"""
    )
    page.wait_js("!!document.querySelector('.call-card')", label="chamada recebida")
    page.wait_ms(350)
    page.screenshot(OUT_DIR / "15-chamada.png")


def shot_efeitos(page: Page):
    page.boot({})
    open_conversation(page, "farmacia")
    page.click_title("Efeitos pixel")
    page.wait_js("!!document.querySelector('.fx-picker')", label="efeitos pixel")
    page.wait_ms(900)
    page.screenshot(OUT_DIR / "16-efeitos.png")


SCENARIOS = [
    ("termos", shot_termos),
    ("termos-fim", shot_termos_fim),
    ("onboarding", shot_onboarding),
    ("conversas", shot_conversas),
    ("agenda", shot_agenda),
    ("chamadas", shot_chamadas),
    ("busca", shot_busca),
    ("ajustes-conta", shot_ajustes_conta),
    ("ajustes-privacidade", shot_ajustes_privacidade),
    ("ajustes-sistema", shot_ajustes_sistema),
    ("descobrir", shot_descobrir),
    ("grupos", shot_grupos),
    ("broadcast", shot_broadcast),
    ("notas", shot_notas),
    ("chamada", shot_chamada),
    ("efeitos", shot_efeitos),
]


# ---------------------------------------------------------------------------
# Bootstrap do Chrome + CDP
# ---------------------------------------------------------------------------

def free_port() -> int:
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def wait_devtools(port: int, timeout: float = 20.0):
    deadline = time.time() + timeout
    url = f"http://127.0.0.1:{port}/json/list"
    while time.time() < deadline:
        try:
            with urllib.request.urlopen(url, timeout=1) as resp:
                data = json.loads(resp.read().decode("utf-8"))
                for target in data:
                    if target.get("type") == "page" and target.get("webSocketDebuggerUrl"):
                        return target["webSocketDebuggerUrl"]
        except Exception:
            pass
        time.sleep(0.15)
    raise TimeoutError("DevTools do Chrome não respondeu")


def main():
    parser = argparse.ArgumentParser(description="Captura prints do PontoLAN")
    parser.add_argument(
        "--only",
        help="lista separada por vírgulas de cenários (ex.: termos,conversas)",
        default=None,
    )
    args = parser.parse_args()

    if not CHROME:
        raise SystemExit("google-chrome/chromium não encontrado")
    if not (DIST / "index.html").exists():
        raise SystemExit("dist/index.html ausente — rode `npm run build` antes")
    OUT_DIR.mkdir(parents=True, exist_ok=True)

    selected = dict(SCENARIOS)
    names = [n.strip() for n in args.only.split(",")] if args.only else [n for n, _ in SCENARIOS]
    for n in names:
        if n not in selected:
            raise SystemExit(f"cenário desconhecido: {n}")

    httpd, http_port = start_static_server()
    profile = tempfile.mkdtemp(prefix="pontolan-shots-")
    debug_port = free_port()
    chrome = subprocess.Popen(
        [
            CHROME,
            "--headless=new",
            f"--remote-debugging-port={debug_port}",
            f"--user-data-dir={profile}",
            "--no-sandbox",
            "--disable-gpu",
            "--disable-dev-shm-usage",
            "--disable-extensions",
            "--disable-sync",
            "--disable-translate",
            "--disable-background-networking",
            "--no-first-run",
            "--no-default-browser-check",
            "--mute-audio",
            "--hide-scrollbars",
            "--force-device-scale-factor=1",
            f"--window-size={VIEWPORT[0]},{VIEWPORT[1]}",
            "about:blank",
        ],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    ws = None
    try:
        ws_url = wait_devtools(debug_port)
        ws = WebSocket(ws_url)
        cdp = CDP(ws)
        cdp.call("Page.enable")
        cdp.call("Runtime.enable")
        cdp.call(
            "Emulation.setDeviceMetricsOverride",
            {
                "width": VIEWPORT[0],
                "height": VIEWPORT[1],
                "deviceScaleFactor": 1,
                "mobile": False,
            },
        )
        cdp.call("Page.addScriptToEvaluateOnNewDocument", {"source": MOCK_JS})

        url = f"http://127.0.0.1:{http_port}/"
        cdp.call("Page.navigate", {"url": url})
        time.sleep(0.8)

        page = Page(cdp, url)
        print(f"Capturando {len(names)} tela(s) em {OUT_DIR} ...")
        for name in names:
            print(f"— {name}")
            selected[name](page)
        print("Concluído.")
    finally:
        if ws:
            ws.close()
        chrome.terminate()
        try:
            chrome.wait(timeout=5)
        except subprocess.TimeoutExpired:
            chrome.kill()
        httpd.shutdown()
        shutil.rmtree(profile, ignore_errors=True)


if __name__ == "__main__":
    main()
