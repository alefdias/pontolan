// Reactive app language state (Svelte 5 runes).
// Any component calling t() reacts when the language changes.

import { CHAVE_IDIOMA, normalizarIdioma, resolverIdiomaInicial, traduzir } from './i18n.js'

function lerIdiomaSalvo() {
  let salvo = null
  if (typeof localStorage !== 'undefined') {
    try {
      salvo = localStorage.getItem(CHAVE_IDIOMA)
    } catch {
      salvo = null
    }
  }
  return resolverIdiomaInicial(salvo)
}

function atualizarAtributoLang(idioma) {
  if (typeof document !== 'undefined') {
    document.documentElement.lang = idioma
  }
}

const idiomaInicial = lerIdiomaSalvo()
let idiomaAtual = $state(idiomaInicial)
atualizarAtributoLang(idiomaInicial)

export function obterIdioma() {
  return idiomaAtual
}

export function definirIdioma(id) {
  const normalizado = normalizarIdioma(id)
  idiomaAtual = normalizado
  atualizarAtributoLang(normalizado)
  try {
    localStorage.setItem(CHAVE_IDIOMA, normalizado)
  } catch {
    // Storage unavailable (e.g. private mode); language lasts for the session.
  }
  return normalizado
}

export function t(texto, params = {}) {
  return traduzir(texto, params, idiomaAtual)
}
