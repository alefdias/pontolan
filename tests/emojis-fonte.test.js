import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { EMOJIS } from '../src/lib/emojis.js'

const raiz = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const ler = (p) => fs.readFileSync(path.join(raiz, p), 'utf8').replace(/\r\n/g, '\n')

test('fonte de emojis própria está embarcada com licença OFL', () => {
  const fonte = fs.readFileSync(path.join(raiz, 'src/assets/fonts/NotoColorEmoji.ttf'))
  assert.ok(fonte.length > 1_000_000, `fonte de emoji pequena demais: ${fonte.length}`)
  // Assinatura TrueType/OpenType.
  assert.ok(['00010000', '4f54544f', '74727565'].includes(fonte.subarray(0, 4).toString('hex')))
  const licenca = ler('src/assets/fonts/OFL.txt')
  assert.match(licenca, /SIL OPEN FONT LICENSE/)
  const aviso = ler('src/assets/fonts/NOTICE.md')
  assert.match(aviso, /Noto Color Emoji/)
  assert.match(aviso, /OFL\.txt/)
})

test('CSS usa a fonte de emojis como fallback global sem perder a fonte do sistema', () => {
  const css = ler('src/app.css')
  assert.match(css, /@font-face\s*\{[^}]*font-family:\s*'PontoLAN Emoji'/s)
  assert.match(css, /src:\s*url\(['"]?\.\/assets\/fonts\/NotoColorEmoji\.ttf['"]?\)/)
  assert.match(css, /font-family:[^;]*'PontoLAN Emoji'[^;]*;/)
  const popup = ler('src/lib/components/PopupNotif.svelte')
  assert.match(popup, /font-family:[^;]*'PontoLAN Emoji'[^;]*;/)
})

test('catálogo de emojis continua amplo e inclui os gestos corrigidos', () => {
  assert.ok(EMOJIS.length >= 600)
  const todos = new Set(EMOJIS.map((item) => item.e))
  for (const emoji of ['🥸', '🫱', '🫲', '🫳', '🫴', '🤌', '🫰', '🫶', '🫵']) {
    assert.ok(todos.has(emoji), `emoji ausente do catálogo: ${emoji}`)
  }
})
