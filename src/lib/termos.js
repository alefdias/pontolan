// Termos de Uso e Política de Privacidade: controle de aceite e rolagem.
// Módulo puro (sem runes) para poder ser testado com node --test.

export const VERSAO_TERMOS = '1.0'
export const CHAVE_TERMOS_ACEITOS = 'pontolan_termos_aceitos'
export const TOLERANCIA_FIM_PX = 12

export function limparBom(texto) {
  if (typeof texto !== 'string') return ''
  return texto.replace(/^\uFEFF/, '')
}

export function termosAceitos(versao = VERSAO_TERMOS, storage = globalThis.localStorage) {
  try {
    const bruto = storage?.getItem?.(CHAVE_TERMOS_ACEITOS)
    if (!bruto) return false
    const registro = JSON.parse(bruto)
    return !!registro && registro.aceito === true && registro.versao === versao
  } catch {
    return false
  }
}

export function registrarAceite(
  versao = VERSAO_TERMOS,
  storage = globalThis.localStorage,
  agora = new Date()
) {
  const registro = {
    versao,
    aceito: true,
    aceitoEm: agora instanceof Date ? agora.toISOString() : String(agora)
  }
  try {
    if (!storage?.setItem) return false
    storage.setItem(CHAVE_TERMOS_ACEITOS, JSON.stringify(registro))
    return true
  } catch {
    return false
  }
}

export function rolouAteOFim({
  scrollTop = 0,
  scrollHeight = 0,
  clientHeight = 0,
  tolerancia = TOLERANCIA_FIM_PX
} = {}) {
  const maximo = Math.max(0, scrollHeight - clientHeight)
  if (maximo <= tolerancia) return true
  return scrollTop + clientHeight >= scrollHeight - tolerancia
}
