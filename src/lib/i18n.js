// Tradução de interface e busca localizada de efeitos pixel.
// Módulo puro (sem runes) para poder ser testado com node --test.

import { DICIONARIO_EN } from './locales/en.js'
import { DICIONARIO_ES } from './locales/es.js'
import {
  normalizarBusca,
  categoriasEfeitoLocal,
  nomeEfeitoLocal,
  rotuloEfeitoLocal,
  tagsEfeitoLocal,
  filtrarEfeitos
} from './locales/efeitos.js'

export const IDIOMAS = [
  { id: 'pt-BR', nome: 'Português (BR)', bandeira: '🇧🇷' },
  { id: 'en', nome: 'English', bandeira: '🇬🇧' },
  { id: 'es', nome: 'Español', bandeira: '🇪🇸' }
]

export const IDIOMA_PADRAO = 'pt-BR'
export const CHAVE_IDIOMA = 'pontolan_idioma'

const DICIONARIOS = {
  'pt-BR': null,
  en: DICIONARIO_EN,
  es: DICIONARIO_ES
}

export function idiomaValido(id) {
  return IDIOMAS.some((item) => item.id === id)
}

function normalizarIdiomaOuNulo(id) {
  if (typeof id !== 'string') return null
  const v = id.trim().toLowerCase()
  if (v === 'pt-br' || v === 'pt_br' || v === 'pt') return 'pt-BR'
  if (v === 'en' || v.startsWith('en-')) return 'en'
  if (v === 'es' || v.startsWith('es-')) return 'es'
  return null
}

export function normalizarIdioma(id) {
  return normalizarIdiomaOuNulo(id) ?? IDIOMA_PADRAO
}

// Fuso horários do Brasil para reconhecer o país mesmo quando o sistema
// está configurado em outro idioma (ex.: en-US com America/Sao_Paulo).
const FUSO_BRASIL = /^America\/(Sao_Paulo|Manaus|Fortaleza|Recife|Bahia|Belem|Cuiaba|Campo_Grande|Rio_Branco|Noronha|Porto_Velho|Boa_Vista|Maceio|Araguaina|Santarem|Eirunepe|Jipelago)$/i

function opcoesIntl(ambiente) {
  try {
    return ambiente?.Intl?.DateTimeFormat?.().resolvedOptions?.() ?? {}
  } catch {
    return {}
  }
}

export function detectarIdiomaInicial(ambiente = globalThis) {
  const idiomas = []
  const nav = ambiente?.navigator
  if (Array.isArray(nav?.languages)) idiomas.push(...nav.languages)
  if (typeof nav?.language === 'string') idiomas.push(nav.language)
  const { locale, timeZone } = opcoesIntl(ambiente)
  if (typeof locale === 'string') idiomas.push(locale)

  // Brasil (idioma pt ou fuso brasileiro) sempre abre em português.
  if (idiomas.some((id) => normalizarIdiomaOuNulo(id) === 'pt-BR') || FUSO_BRASIL.test(timeZone || '')) {
    return 'pt-BR'
  }
  for (const id of idiomas) {
    const normalizado = normalizarIdiomaOuNulo(id)
    if (normalizado === 'es' || normalizado === 'en') return normalizado
  }
  return 'en'
}

export function resolverIdiomaInicial(salvo, ambiente = globalThis) {
  return normalizarIdiomaOuNulo(salvo) ?? detectarIdiomaInicial(ambiente)
}

export function traduzir(texto, params = {}, idioma = IDIOMA_PADRAO) {
  const chave = String(texto ?? '')
  const dicionario = DICIONARIOS[normalizarIdioma(idioma)]
  let resultado = dicionario?.[chave] ?? chave
  if (params && typeof params === 'object' && Object.keys(params).length > 0) {
    resultado = resultado.replace(/\{(\w+)\}/g, (_, nome) =>
      Object.hasOwn(params, nome) ? String(params[nome]) : `{${nome}}`
    )
  }
  return resultado
}

export {
  normalizarBusca,
  categoriasEfeitoLocal,
  nomeEfeitoLocal,
  rotuloEfeitoLocal,
  tagsEfeitoLocal,
  filtrarEfeitos
}
