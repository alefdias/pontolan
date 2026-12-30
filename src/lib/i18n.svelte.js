// Estado reativo do idioma do aplicativo (runes do Svelte 5).
// Qualquer componente que chamar t() passa a reagir quando o idioma muda.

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
    // Armazenamento indisponível (ex.: modo privado); idioma vale pela sessão.
  }
  return normalizado
}

export function t(texto, params = {}) {
  return traduzir(texto, params, idiomaAtual)
}
