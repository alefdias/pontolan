import { mount } from 'svelte'
import './app.css'
import App from './App.svelte'
import PopupNotif from './lib/components/PopupNotif.svelte'

function mostrarErroFatal(titulo, err) {
  const el = document.getElementById('app')
  if (!el) return
  const msg = err?.message || String(err || 'Erro desconhecido')
  const stack = err?.stack || ''
  el.innerHTML = `<div style="padding:24px;font-family:system-ui,sans-serif;color:#0f172a;background:#f8fafc;min-height:100vh">
    <h2 style="color:#dc2626;margin:0 0 8px">${titulo}</h2>
    <pre style="padding:14px;background:#fff;border:1px solid #e2e8f0;border-radius:8px;color:#dc2626;white-space:pre-wrap;font-size:12px">${msg}\n${stack}</pre>
    <button onclick="location.reload()" style="margin-top:12px;padding:8px 16px;border-radius:8px;border:none;background:#2563eb;color:#fff;font-weight:600;cursor:pointer">Recarregar</button>
  </div>`
}

window.addEventListener('error', (e) => {
  const el = document.getElementById('app')
  if (el && !el.innerHTML.trim()) {
    mostrarErroFatal('Erro ao iniciar o PontoLAN', e.error || e)
  }
})

window.addEventListener('unhandledrejection', (e) => {
  const el = document.getElementById('app')
  if (el && !el.innerHTML.trim()) {
    mostrarErroFatal('Erro inesperado ao iniciar o PontoLAN', e.reason)
  }
})

try {
  const ehPopup = new URLSearchParams(window.location.search).get('popup') === '1'
  mount(ehPopup ? PopupNotif : App, { target: document.getElementById('app') })
} catch (e) {
  mostrarErroFatal('Erro ao iniciar o PontoLAN', e)
}
