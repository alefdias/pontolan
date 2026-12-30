import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import {
  IDIOMAS,
  IDIOMA_PADRAO,
  CHAVE_IDIOMA,
  idiomaValido,
  normalizarIdioma,
  detectarIdiomaInicial,
  resolverIdiomaInicial,
  traduzir,
  normalizarBusca,
  categoriasEfeitoLocal,
  nomeEfeitoLocal,
  rotuloEfeitoLocal,
  tagsEfeitoLocal,
  filtrarEfeitos
} from '../src/lib/i18n.js'
import { EFEITOS, CATEGORIAS_EFEITO } from '../src/lib/pixelfx/catalogo.js'

const raiz = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')

function arquivosSvelte(dir) {
  return fs.readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    const p = path.join(dir, e.name)
    return e.isDirectory() ? arquivosSvelte(p) : p.endsWith('.svelte') ? [p] : []
  })
}

function chavesUsadasNoApp() {
  const chaves = new Set()
  for (const arquivo of arquivosSvelte(path.join(raiz, 'src'))) {
    const codigo = fs.readFileSync(arquivo, 'utf8')
    for (const m of codigo.matchAll(/\bt\(\s*(['"`])((?:\\.|(?!\1)[^\\])*)\1/g)) {
      chaves.add(m[2].replace(/\\'/g, "'").replace(/\\"/g, '"'))
    }
  }
  return chaves
}

test('oferece pt-BR, inglês e espanhol, com pt-BR como padrão', () => {
  assert.deepEqual(
    IDIOMAS.map((i) => i.id),
    ['pt-BR', 'en', 'es']
  )
  assert.equal(IDIOMA_PADRAO, 'pt-BR')
  assert.equal(CHAVE_IDIOMA, 'pontolan_idioma')
})

test('normaliza idioma inválido ou ausente para pt-BR', () => {
  assert.equal(normalizarIdioma('en'), 'en')
  assert.equal(normalizarIdioma('ES'), 'es')
  assert.equal(normalizarIdioma('pt-BR'), 'pt-BR')
  assert.equal(normalizarIdioma('fr'), 'pt-BR')
  assert.equal(normalizarIdioma(null), 'pt-BR')
  assert.equal(idiomaValido('de'), false)
})

test('traduz textos da interface para inglês e espanhol, mantendo pt-BR intacto', () => {
  assert.equal(traduzir('Cancelar', {}, 'pt-BR'), 'Cancelar')
  assert.equal(traduzir('Cancelar', {}, 'en'), 'Cancel')
  assert.equal(traduzir('Cancelar', {}, 'es'), 'Cancelar')
  assert.equal(traduzir('Fechar', {}, 'en'), 'Close')
  assert.equal(traduzir('Fechar', {}, 'es'), 'Cerrar')
})

test('faz fallback para o texto original quando não há tradução', () => {
  assert.equal(traduzir('Texto sem traduçãoxyz', {}, 'en'), 'Texto sem traduçãoxyz')
  assert.equal(traduzir('Texto sem traduçãoxyz', {}, 'es'), 'Texto sem traduçãoxyz')
})

test('interpola parâmetros na tradução', () => {
  assert.equal(
    traduzir('O computador {nome} quer conversar', { nome: 'farmacia' }, 'en'),
    'The computer farmacia wants to chat'
  )
})

test('normaliza busca sem acentos e em minúsculas', () => {
  assert.equal(normalizarBusca('  Coração  '), 'coracao')
  assert.equal(normalizarBusca('EXPLOSÕES'), 'explosoes')
})

test('categorias e nomes de efeitos são localizados por idioma', () => {
  const pt = Object.fromEntries(categoriasEfeitoLocal('pt-BR').map((c) => [c.id, c.nome]))
  const en = Object.fromEntries(categoriasEfeitoLocal('en').map((c) => [c.id, c.nome]))
  const es = Object.fromEntries(categoriasEfeitoLocal('es').map((c) => [c.id, c.nome]))
  assert.equal(pt.fire, 'Fogo')
  assert.equal(en.fire, 'Fire')
  assert.equal(es.fire, 'Fuego')
  assert.equal(en.weather, 'Weather')
  assert.equal(es.explosions, 'Explosiones')

  assert.equal(nomeEfeitoLocal('fire/fireball', 'pt-BR'), 'Bola de fogo')
  assert.equal(nomeEfeitoLocal('fire/fireball', 'en'), 'Fireball')
  assert.equal(nomeEfeitoLocal('fire/fireball', 'es'), 'Bola de fuego')
  assert.equal(rotuloEfeitoLocal('fx:ui/confetti', 'pt-BR'), '✨ Efeito: Confete')
  assert.equal(rotuloEfeitoLocal('fx:ui/confetti', 'en'), '✨ Effect: Confetti')
})

test('busca em português encontra efeitos por tags pt-BR sem saber o nome em inglês', () => {
  for (const [termo, id] of [
    ['fogo', 'fire/fireball'],
    ['raio', 'lightning/lightning-strike'],
    ['coracao', 'ui/heart-lost'],
    ['explosao', 'explosions/big-explosion'],
    ['chuva', 'weather/rain'],
    ['confete', 'ui/confetti'],
    ['portal', 'arcane/portal'],
    ['neve', 'weather/snow']
  ]) {
    const ids = filtrarEfeitos(termo, 'todos', 'pt-BR').map((e) => e.id)
    assert.ok(ids.includes(id), `pt-BR: "${termo}" deve encontrar ${id}; encontrou ${ids.slice(0, 8)}`)
  }
})

test('busca em inglês e espanhol usa tags do idioma selecionado', () => {
  assert.ok(filtrarEfeitos('fire', 'todos', 'en').some((e) => e.id === 'fire/fireball'))
  assert.ok(filtrarEfeitos('fuego', 'todos', 'es').some((e) => e.id === 'fire/fireball'))
  assert.ok(filtrarEfeitos('lluvia', 'todos', 'es').some((e) => e.id === 'weather/rain'))
  assert.ok(filtrarEfeitos('corazon', 'todos', 'es').some((e) => e.id === 'ui/heart-lost'))
})

test('filtro combina categoria e termo, e cobre todos os 244 efeitos', () => {
  assert.equal(EFEITOS.length, 244)
  assert.equal(CATEGORIAS_EFEITO.length, 21)
  const soFogo = filtrarEfeitos('', 'fire', 'pt-BR')
  assert.ok(soFogo.length > 0)
  assert.ok(soFogo.every((e) => e.categoria === 'fire'))
  assert.equal(filtrarEfeitos('', 'todos', 'pt-BR').length, EFEITOS.length)
})

test('todos os efeitos têm tags de busca localizadas em pt-BR, en e es', () => {
  for (const e of EFEITOS) {
    for (const idioma of ['pt-BR', 'en', 'es']) {
      const tags = tagsEfeitoLocal(e, idioma)
      assert.ok(Array.isArray(tags) && tags.length > 0, `${e.id} sem tags em ${idioma}`)
    }
  }
})

test('todas as strings traduzíveis usadas nos componentes existem em en e es', async () => {
  const chaves = chavesUsadasNoApp()
  assert.ok(chaves.size > 100, `esperava muitas strings traduzíveis, achei ${chaves.size}`)
  const { DICIONARIO_EN } = await import('../src/lib/locales/en.js')
  const { DICIONARIO_ES } = await import('../src/lib/locales/es.js')
  const faltandoEn = [...chaves].filter((c) => !(c in DICIONARIO_EN))
  const faltandoEs = [...chaves].filter((c) => !(c in DICIONARIO_ES))
  assert.deepEqual(faltandoEn, [], `faltam traduções em EN: ${faltandoEn.slice(0, 15).join(' | ')}`)
  assert.deepEqual(faltandoEs, [], `faltam traduções em ES: ${faltandoEs.slice(0, 15).join(' | ')}`)
})

function ambienteFalso({ idiomas = [], timeZone = 'UTC', locale = undefined }) {
  return {
    navigator: { language: idiomas[0] ?? '', languages: idiomas },
    Intl: {
      DateTimeFormat: () => ({
        resolvedOptions: () => ({
          locale: locale ?? idiomas[0] ?? 'en-US',
          timeZone
        })
      })
    }
  }
}

test('detecta idioma inicial pelo sistema: Brasil em português, espanhol e resto do mundo em inglês', () => {
  assert.equal(
    detectarIdiomaInicial(ambienteFalso({ idiomas: ['pt-BR', 'en-US'], timeZone: 'America/Sao_Paulo' })),
    'pt-BR'
  )
  assert.equal(
    detectarIdiomaInicial(ambienteFalso({ idiomas: ['en-US'], timeZone: 'America/Sao_Paulo' })),
    'pt-BR'
  )
  assert.equal(
    detectarIdiomaInicial(ambienteFalso({ idiomas: ['en-US'], timeZone: 'America/New_York' })),
    'en'
  )
  assert.equal(
    detectarIdiomaInicial(ambienteFalso({ idiomas: ['es-ES'], timeZone: 'Europe/Madrid' })),
    'es'
  )
  assert.equal(
    detectarIdiomaInicial(ambienteFalso({ idiomas: ['es-MX'], timeZone: 'America/Mexico_City' })),
    'es'
  )
  assert.equal(
    detectarIdiomaInicial(ambienteFalso({ idiomas: ['fr-FR'], timeZone: 'Europe/Paris' })),
    'en'
  )
})

test('preferência salva pelo usuário tem precedência sobre a detecção automática', () => {
  const ambiente = ambienteFalso({ idiomas: ['en-US'], timeZone: 'America/New_York' })
  assert.equal(resolverIdiomaInicial('pt-BR', ambiente), 'pt-BR')
  assert.equal(resolverIdiomaInicial('es', ambiente), 'es')
  assert.equal(resolverIdiomaInicial(null, ambiente), 'en')
  assert.equal(resolverIdiomaInicial('fr', ambiente), 'en')
})

test('dicionários EN e ES têm paridade de chaves e de placeholders', async () => {
  const { DICIONARIO_EN } = await import('../src/lib/locales/en.js')
  const { DICIONARIO_ES } = await import('../src/lib/locales/es.js')
  const chavesEn = Object.keys(DICIONARIO_EN)
  assert.deepEqual(Object.keys(DICIONARIO_ES).sort(), [...chavesEn].sort())
  assert.ok(chavesEn.length > 500, `esperava dicionários extensos, achei ${chavesEn.length}`)

  const placeholders = (texto) => [...texto.matchAll(/\{([A-Za-z_$][\w$]*)\}/g)].map((m) => m[1]).sort()
  for (const chave of chavesEn) {
    const esperados = placeholders(chave)
    for (const [idioma, valor] of [['en', DICIONARIO_EN[chave]], ['es', DICIONARIO_ES[chave]]]) {
      assert.deepEqual(
        placeholders(valor),
        esperados,
        `placeholders divergem em ${idioma} para ${JSON.stringify(chave)}: ${JSON.stringify(valor)}`
      )
    }
  }
})

test('traduções interpoladas preenchem todos os placeholders', () => {
  const params = { nome: 'farmacia', versao: '0.9.19', erro: 'timeout' }
  assert.equal(
    traduzir('📢 Aviso Geral — {nome}', params, 'en'),
    '📢 Broadcast — farmacia'
  )
  assert.equal(
    traduzir('📢 Aviso Geral — {nome}', params, 'es'),
    '📢 Aviso General — farmacia'
  )
  assert.equal(
    traduzir('Baixando PontoLAN {versao}... O app será reiniciado ao concluir.', params, 'en'),
    'Downloading PontoLAN 0.9.19... The app will restart when finished.'
  )
  assert.equal(
    traduzir('Erro ao atualizar: {erro}', params, 'es'),
    'Error al actualizar: timeout'
  )
})
