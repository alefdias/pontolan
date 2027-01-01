import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import {
  VERSAO_TERMOS,
  CHAVE_TERMOS_ACEITOS,
  limparBom,
  termosAceitos,
  registrarAceite,
  rolouAteOFim
} from '../src/lib/termos.js'

const raiz = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
// Normalizes CRLF to LF: on Windows, Git checkout may convert line
// endings, and text tests must pass the same on any system.
const ler = (p) => fs.readFileSync(path.join(raiz, p), 'utf8').replace(/\r\n/g, '\n')
const lerBuf = (p) => fs.readFileSync(path.join(raiz, p))

function memoriaStorage(inicial = {}) {
  const mapa = new Map(Object.entries(inicial))
  return {
    getItem: (k) => (mapa.has(k) ? mapa.get(k) : null),
    setItem: (k, v) => mapa.set(k, String(v)),
    removeItem: (k) => mapa.delete(k),
    _mapa: mapa
  }
}

test('LICENSE contém o texto integral da GNU AGPL v3', () => {
  const licenca = ler('LICENSE')
  assert.match(licenca, /GNU AFFERO GENERAL PUBLIC LICENSE/)
  assert.match(licenca, /Version 3, 19 November 2007/)
  assert.ok(licenca.length > 33000, `LICENSE curta demais: ${licenca.length}`)
  assert.match(licenca, /TERMS AND CONDITIONS/)
  assert.match(licenca, /END OF TERMS AND CONDITIONS/)
})

test('metadados do projeto declaram AGPL-3.0-or-later e versão 0.9.20', () => {
  const pkg = JSON.parse(ler('package.json'))
  const lock = JSON.parse(ler('package-lock.json'))
  const tauri = JSON.parse(ler('src-tauri/tauri.conf.json'))
  const cargo = ler('src-tauri/Cargo.toml')
  const cargoLock = ler('src-tauri/Cargo.lock')

  assert.equal(pkg.license, 'AGPL-3.0-or-later')
  assert.equal(lock.packages[''].license, 'AGPL-3.0-or-later')
  assert.equal(tauri.bundle.license, 'AGPL-3.0-or-later')
  assert.match(cargo, /^license = "AGPL-3\.0-or-later"$/m)
  assert.equal(pkg.version, '0.9.20')
  assert.equal(lock.version, '0.9.20')
  assert.equal(tauri.version, '0.9.20')
  assert.match(cargo, /^version = "0\.9\.20"$/m)
  assert.match(cargoLock, /name = "pontolan"\nversion = "0\.9\.20"/)
})

test('instaladores incluem os três idiomas e o arquivo de termos', () => {
  const tauri = JSON.parse(ler('src-tauri/tauri.conf.json'))
  const nsis = tauri.bundle.windows.nsis
  const wix = tauri.bundle.windows.wix
  assert.deepEqual(nsis.languages, ['PortugueseBR', 'English', 'Spanish'])
  assert.equal(nsis.displayLanguageSelector, true)
  assert.deepEqual(wix.language, ['pt-BR', 'en-US', 'es-ES'])
  assert.match(tauri.bundle.licenseFile, /termos-e-privacidade-instalador\.txt$/)

  const iss = ler('installer/pontolan.iss')
  assert.match(iss, /Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\\BrazilianPortuguese\.isl"/)
  assert.match(iss, /Name: "english"; MessagesFile: "compiler:Default\.isl"/)
  assert.match(iss, /Name: "spanish"; MessagesFile: "compiler:Languages\\Spanish\.isl"/)
  assert.match(iss, /MyAppVersion "0\.9\.20"/)
  assert.doesNotMatch(iss, /^InfoBeforeFile=/m)
  assert.doesNotMatch(iss, /^InfoAfterFile=/m)
  assert.match(iss, /ShowLanguageDialog=auto/)
  assert.match(iss, /CreateCustomPage\(wpWelcome/)
  assert.match(iss, /termos-e-privacidade\.pt-BR\.txt/)
  assert.match(iss, /termos-e-privacidade\.en\.txt/)
  assert.match(iss, /termos-e-privacidade\.es\.txt/)
  assert.match(iss, /dontcopy/)
})

test('termos legais existem em pt-BR, en e es com conteúdo e oferta de código-fonte', () => {
  const arquivos = {
    'pt-BR': 'legal/termos-e-privacidade.pt-BR.txt',
    en: 'legal/termos-e-privacidade.en.txt',
    es: 'legal/termos-e-privacidade.es.txt'
  }
  for (const [idioma, arquivo] of Object.entries(arquivos)) {
    const bytes = lerBuf(arquivo)
    assert.deepEqual([...bytes.subarray(0, 3)], [0xef, 0xbb, 0xbf], `${idioma} deve ter BOM UTF-8`)
    const texto = limparBom(bytes.toString('utf8'))
    assert.ok(texto.length > 3000, `${idioma} curto demais (${texto.length})`)
    assert.match(texto, /AGPL-3\.0-or-later/, `${idioma} deve citar AGPL-3.0-or-later`)
    assert.match(texto, /https:\/\/github\.com\/alefdias\/pontolan/, `${idioma} deve ofertar o código-fonte`)
    assert.match(texto, /pixelfx/, `${idioma} deve manter atribuição do pixelfx`)
    assert.match(texto, /MIT/, `${idioma} deve citar a licença MIT do pixelfx`)
    assert.match(texto, /47800/, `${idioma} deve explicar a porta e o firewall`)
    assert.match(texto, /AS IS/, `${idioma} deve conter isenção de garantias`)
    assert.ok(/\n\s*\n/.test(texto), `${idioma} deve ter parágrafos`)
  }
  const pt = ler('legal/termos-e-privacidade.pt-BR.txt')
  assert.match(pt, /não restringe/i)
  assert.match(pt, /uso.*comercial/i)
})

test('arquivo combinado do instalador reúne os três idiomas e está pronto para NSIS/MSI', () => {
  const bytes = lerBuf('legal/termos-e-privacidade-instalador.txt')
  // No BOM: Tauri converts the file to cp1252 RTF for WiX, and U+FEFF
  // breaks light.exe (LGHT0311). NSIS gets its own BOM from Tauri.
  assert.notDeepEqual([...bytes.subarray(0, 3)], [0xef, 0xbb, 0xbf])
  const texto = bytes.toString('utf8')
  assert.ok(!texto.includes('\uFEFF'), 'o RTF do WiX não aceita BOM (U+FEFF)')
  assert.match(texto, /TERMOS DE USO E POLÍTICA DE PRIVACIDADE DO PONTOLAN/)
  assert.match(texto, /PONTOLAN TERMS OF USE AND PRIVACY POLICY/)
  assert.match(texto, /TÉRMINOS DE USO Y POLÍTICA DE PRIVACIDAD DE PONTOLAN/)
  assert.ok((texto.match(/AGPL-3\.0-or-later/g) || []).length >= 6)
  assert.ok(texto.includes('\r\n'), 'NSIS espera quebras CRLF')
})

test('limparBom remove BOM UTF-8 sem alterar o restante do texto', () => {
  assert.equal(limparBom('\uFEFFTermos'), 'Termos')
  assert.equal(limparBom('Termos'), 'Termos')
  assert.equal(limparBom(null), '')
})

test('termosAceitos só aceita a versão vigente registrada como aceita', () => {
  assert.equal(VERSAO_TERMOS, '1.0')
  assert.equal(CHAVE_TERMOS_ACEITOS, 'pontolan_termos_aceitos')
  const vazio = memoriaStorage()
  assert.equal(termosAceitos(VERSAO_TERMOS, vazio), false)
  assert.equal(termosAceitos(VERSAO_TERMOS, memoriaStorage({ [CHAVE_TERMOS_ACEITOS]: 'não-json' })), false)
  assert.equal(
    termosAceitos(VERSAO_TERMOS, memoriaStorage({ [CHAVE_TERMOS_ACEITOS]: JSON.stringify({ versao: '0.9', aceito: true }) })),
    false
  )
  assert.equal(
    termosAceitos(VERSAO_TERMOS, memoriaStorage({ [CHAVE_TERMOS_ACEITOS]: JSON.stringify({ versao: VERSAO_TERMOS, aceito: false }) })),
    false
  )
  assert.equal(
    termosAceitos(VERSAO_TERMOS, memoriaStorage({ [CHAVE_TERMOS_ACEITOS]: JSON.stringify({ versao: VERSAO_TERMOS, aceito: true }) })),
    true
  )
  assert.equal(termosAceitos(VERSAO_TERMOS, null), false)
})

test('registrarAceite grava versão, data e aceite no armazenamento', () => {
  const storage = memoriaStorage()
  const data = new Date('2026-12-30T12:00:00.000Z')
  assert.equal(registrarAceite(VERSAO_TERMOS, storage, data), true)
  const salvo = JSON.parse(storage.getItem(CHAVE_TERMOS_ACEITOS))
  assert.deepEqual(salvo, { versao: VERSAO_TERMOS, aceito: true, aceitoEm: '2026-12-30T12:00:00.000Z' })
  assert.equal(termosAceitos(VERSAO_TERMOS, storage), true)
  const quebrado = { getItem: () => null, setItem: () => { throw new Error('cheio') } }
  assert.equal(registrarAceite(VERSAO_TERMOS, quebrado, data), false)
})

test('rolouAteOFim exige rolagem até o final, com margem de tolerância', () => {
  assert.equal(rolouAteOFim({ scrollTop: 0, scrollHeight: 2000, clientHeight: 400 }), false)
  assert.equal(rolouAteOFim({ scrollTop: 1400, scrollHeight: 2000, clientHeight: 400 }), false)
  assert.equal(rolouAteOFim({ scrollTop: 1590, scrollHeight: 2000, clientHeight: 400 }), true)
  assert.equal(rolouAteOFim({ scrollTop: 1600, scrollHeight: 2000, clientHeight: 400 }), true)
  // Entire content already visible: considered read to the end.
  assert.equal(rolouAteOFim({ scrollTop: 0, scrollHeight: 380, clientHeight: 400 }), true)
  assert.equal(rolouAteOFim(), true)
})

test('README documenta licença AGPL, termos e telas do aplicativo', () => {
  const readme = ler('README.md')
  assert.match(readme, /AGPL-3\.0-or-later/)
  assert.match(readme, /https:\/\/github\.com\/alefdias\/pontolan/)
  assert.match(readme, /Terms of Use/)
  assert.match(readme, /Privacy Policy/)
  assert.doesNotMatch(readme, /Uso interno\. Consulte/)
  const prints = [...readme.matchAll(/docs\/screenshots\/([A-Za-z0-9._-]+\.png)/g)].map((m) => m[1])
  assert.ok(prints.length >= 8, `esperava ao menos 8 prints no README, achei ${prints.length}`)
  for (const nome of new Set(prints)) {
    assert.ok(fs.existsSync(path.join(raiz, 'docs/screenshots', nome)), `print ausente: ${nome}`)
  }

  const ptBr = ler('README.pt-BR.md')
  assert.match(ptBr, /Termos de Uso/)
  assert.match(ptBr, /Política de Privacidade/)
  assert.match(ptBr, /\[English\]\(README\.md\)/)
})

test('workflow e documentação de release refletem três idiomas e termos', () => {
  const wf = ler('.github/workflows/build-windows.yml')
  assert.match(wf, /pt-BR/)
  assert.match(wf, /English/)
  assert.match(wf, /Español/)
  assert.match(wf, /Termos de Uso/)
  const release = ler('docs/RELEASE.md')
  assert.match(release, /AGPL-3\.0-or-later/)
  const changelog = ler('CHANGELOG.md')
  assert.match(changelog, /## \[0\.9\.20\]/)
})
