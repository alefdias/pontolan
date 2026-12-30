// Nomes, categorias e tags de busca localizados para os 244 efeitos do pixelfx.
// O catálogo original (../pixelfx/catalogo.js) é gerado automaticamente e não é editado.

import { EFEITOS, EFEITOS_POR_ID, CATEGORIAS_EFEITO } from '../pixelfx/catalogo.js'

export function normalizarBusca(texto) {
  return String(texto || '')
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .trim()
}

const CATEGORIAS = {
  'pt-BR': Object.fromEntries(CATEGORIAS_EFEITO.map((c) => [c.id, c.nome])),
  en: {
    moves: 'Moves', fire: 'Fire', explosions: 'Explosions', water: 'Water',
    ice: 'Ice', lightning: 'Lightning', scifi: 'Sci-fi', melee: 'Melee',
    impacts: 'Impacts', projectiles: 'Projectiles', spawn: 'Spawn & vanish',
    arcane: 'Arcane', holy: 'Holy', shadow: 'Shadow', status: 'Status',
    nature: 'Nature', weather: 'Weather', ui: 'Interface', pickups: 'Pickups',
    transitions: 'Transitions', critters: 'Critters'
  },
  es: {
    moves: 'Movimientos', fire: 'Fuego', explosions: 'Explosiones', water: 'Agua',
    ice: 'Hielo', lightning: 'Rayos', scifi: 'Ciencia ficción', melee: 'Cuerpo a cuerpo',
    impacts: 'Impactos', projectiles: 'Proyectiles', spawn: 'Aparecer y desaparecer',
    arcane: 'Arcano', holy: 'Sagrado', shadow: 'Sombra', status: 'Estados',
    nature: 'Naturaleza', weather: 'Clima', ui: 'Interfaz', pickups: 'Objetos',
    transitions: 'Transiciones', critters: 'Criaturas'
  }
}

// Vocabulário dos nomes e tags do catálogo: [português, espanhol]
const VOCAB = {
  abduct: ['abdução', 'abducción'], achievement: ['conquista', 'logro'], acid: ['ácido', 'ácido'],
  actor: ['personagem', 'personaje'], alert: ['alerta', 'alerta'], ambient: ['ambiente', 'ambiente'],
  angel: ['anjo', 'ángel'], anger: ['raiva', 'ira'], animal: ['animal', 'animal'],
  anime: ['anime', 'anime'], aoe: ['em área', 'en área'], appear: ['aparecer', 'aparecer'],
  arc: ['arco', 'arco'], arcane: ['arcano', 'arcano'], area: ['área', 'área'],
  arms: ['braços', 'brazos'], arrive: ['chegada', 'llegada'], arrow: ['flecha', 'flecha'],
  ash: ['cinza', 'ceniza'], attack: ['ataque', 'ataque'], aura: ['aura', 'aura'],
  aurora: ['aurora', 'aurora'], automatic: ['automático', 'automático'], autumn: ['outono', 'otoño'],
  away: ['sumir', 'alejarse'], axe: ['machado', 'hacha'], ball: ['bola', 'bola'],
  bands: ['faixas', 'bandas'], banner: ['banner', 'estandarte'], bar: ['barra', 'barra'],
  barrel: ['barril', 'barril'], barrier: ['barreira', 'barrera'], basin: ['bacia', 'cuenca'],
  bat: ['morcego', 'murciélago'], beam: ['feixe', 'rayo'], beast: ['fera', 'bestia'],
  berserk: ['fúria', 'furia'], big: ['grande', 'grande'], bird: ['pássaro', 'pájaro'],
  birds: ['pássaros', 'pájaros'], birth: ['nascimento', 'nacimiento'], black: ['preto', 'negro'],
  blade: ['lâmina', 'hoja'], blast: ['explosão', 'estallido'], bleed: ['sangramento', 'sangrado'],
  bleeding: ['sangrando', 'sangrando'], blessing: ['bênção', 'bendición'], blinds: ['persianas', 'persianas'],
  blink: ['teletransporte', 'destello'], blizzard: ['nevasca', 'ventisca'], block: ['bloqueio', 'bloqueo'],
  blocks: ['blocos', 'bloques'], blood: ['sangue', 'sangre'], bloom: ['florescer', 'florecer'],
  blossom: ['flor', 'flor'], blossoms: ['flores', 'flores'], blunt: ['contundente', 'contundente'],
  bolt: ['raio', 'rayo'], bomb: ['bomba', 'bomba'], bonus: ['bônus', 'bonificación'],
  boulder: ['pedregulho', 'roca'], bow: ['arco', 'arco'], brazier: ['braseiro', 'brasero'],
  break: ['quebrar', 'romper'], breath: ['sopro', 'aliento'], brew: ['poção', 'poción'],
  broken: ['quebrado', 'roto'], bubble: ['bolha', 'burbuja'], bubbles: ['bolhas', 'burbujas'],
  buff: ['bônus', 'mejora'], bullet: ['bala', 'bala'], burn: ['queimar', 'quemar'],
  burning: ['queimando', 'ardiendo'], burst: ['rajada', 'estallido'], butterfly: ['borboleta', 'mariposa'],
  call: ['chamar', 'llamar'], calm: ['calma', 'calma'], campfire: ['fogueira', 'fogata'],
  candle: ['vela', 'vela'], cannon: ['canhão', 'cañón'], cannonball: ['balão de canhão', 'balón de cañón'],
  cartoon: ['desenho', 'dibujo'], cascade: ['cascata', 'cascada'], casing: ['cartucho', 'casing'],
  cast: ['conjuração', 'conjuro'], cave: ['caverna', 'cueva'], celebration: ['comemoração', 'celebración'],
  chain: ['corrente', 'cadena'], character: ['personagem', 'personaje'], charge: ['carga', 'carga'],
  charm: ['encanto', 'encanto'], charmed: ['encantado', 'encantado'], cherry: ['cereja', 'cereza'],
  chest: ['baú', 'cofre'], chill: ['frio', 'escalofrío'], circle: ['círculo', 'círculo'],
  clash: ['choque', 'choque'], claw: ['garra', 'garra'], cleave: ['corte', 'tajo'],
  clock: ['relógio', 'reloj'], close: ['fechar', 'cerrar'], cloud: ['nuvem', 'nube'],
  clouds: ['nuvens', 'nubes'], club: ['clava', 'garrote'], coil: ['espiral', 'bobina'],
  coin: ['moeda', 'moneda'], coins: ['moedas', 'monedas'], cold: ['frio', 'frío'],
  collapse: ['colapso', 'colapso'], collect: ['coletar', 'recoger'], column: ['coluna', 'columna'],
  combat: ['combate', 'combate'], combo: ['combo', 'combo'], comic: ['quadrinhos', 'cómic'],
  complete: ['concluído', 'completado'], cone: ['cone', 'cono'], confetti: ['confete', 'confeti'],
  confused: ['confuso', 'confundido'], confusion: ['confusão', 'confusión'], control: ['controle', 'control'],
  core: ['núcleo', 'núcleo'], corona: ['coroa', 'corona'], corrupt: ['corromper', 'corromper'],
  countdown: ['contagem regressiva', 'cuenta atrás'], counter: ['contador', 'contador'],
  crack: ['rachadura', 'grieta'], crash: ['impacto', 'choque'], crit: ['crítico', 'crítico'],
  critical: ['crítico', 'crítico'], critter: ['criatura', 'criatura'], cross: ['cruz', 'cruz'],
  crowd: ['multidão', 'multitud'], crt: ['CRT', 'CRT'], crystal: ['cristal', 'cristal'],
  curse: ['maldição', 'maldición'], cursed: ['amaldiçoado', 'maldito'], cut: ['corte', 'corte'],
  dagger: ['adaga', 'daga'], damage: ['dano', 'daño'], dark: ['escuro', 'oscuro'],
  dash: ['arrancada', 'impulso'], daze: ['atordoar', 'aturdir'], death: ['morte', 'muerte'],
  debris: ['detritos', 'escombros'], debuff: ['penalidade', 'debuff'], defense: ['defesa', 'defensa'],
  demon: ['demônio', 'demonio'], despawn: ['desaparecer', 'desaparecer'], destroy: ['destruir', 'destruir'],
  diamond: ['diamante', 'diamante'], digital: ['digital', 'digital'], dirt: ['terra', 'tierra'],
  disc: ['disco', 'disco'], disintegrate: ['desintegrar', 'desintegrar'], display: ['exibir', 'mostrar'],
  dissolve: ['dissolver', 'disolver'], divine: ['divino', 'divino'], dizzy: ['tontura', 'mareo'],
  dome: ['cúpula', 'cúpula'], dot: ['ponto', 'punto'], double: ['duplo', 'doble'],
  down: ['abaixo', 'abajo'], dragon: ['dragão', 'dragón'], drain: ['drenar', 'drenar'],
  drip: ['pingar', 'gotear'], drop: ['gota', 'gota'], dungeon: ['masmorra', 'mazmorra'],
  dust: ['poeira', 'polvo'], earth: ['terra', 'tierra'], eclipse: ['eclipse', 'eclipse'],
  egg: ['ovo', 'huevo'], electric: ['elétrico', 'eléctrico'], electrified: ['eletrificado', 'electrificado'],
  embers: ['brasas', 'brasas'], emote: ['emoção', 'emote'], emp: ['PEM', 'PEM'],
  energy: ['energia', 'energía'], eruption: ['erupção', 'erupción'], escape: ['fuga', 'escape'],
  exclamation: ['exclamação', 'exclamación'], experience: ['experiência', 'experiencia'],
  explosion: ['explosão', 'explosión'], eye: ['olho', 'ojo'], eyeball: ['olho', 'ojo'],
  fall: ['queda', 'caída'], falling: ['caindo', 'cayendo'], fast: ['rápido', 'rápido'],
  feather: ['pena', 'pluma'], fi: ['FI', 'FI'], field: ['campo', 'campo'],
  fire: ['fogo', 'fuego'], fireball: ['bola de fogo', 'bola de fuego'], fireflies: ['vagalumes', 'luciérnagas'],
  firework: ['fogo de artifício', 'fuegos artificiales'], fish: ['peixe', 'pez'],
  flame: ['chama', 'llama'], flames: ['chamas', 'llamas'], flamethrower: ['lança-chamas', 'lanzallamas'],
  flare: ['clarão', 'bengala'], flash: ['flash', 'destello'], flask: ['frasco', 'frasco'],
  flight: ['voo', 'vuelo'], float: ['flutuar', 'flotar'], floating: ['flutuante', 'flotante'],
  flower: ['flor', 'flor'], flurry: ['rajada', 'ráfaga'], flying: ['voando', 'volando'],
  foam: ['espuma', 'espuma'], fog: ['neblina', 'niebla'], force: ['força', 'fuerza'],
  fountain: ['fonte', 'fuente'], frame: ['moldura', 'marco'], freeze: ['congelar', 'congelar'],
  frog: ['sapo', 'rana'], frost: ['gelo', 'escarcha'], frozen: ['congelado', 'congelado'],
  funnel: ['funil', 'embudo'], gas: ['gás', 'gas'], gem: ['gema', 'gema'],
  geometric: ['geométrico', 'geométrico'], geyser: ['gêiser', 'géiser'], ghost: ['fantasma', 'fantasma'],
  glass: ['vidro', 'cristal'], glint: ['brilho', 'destello'], glitch: ['glitch', 'fallo'],
  glow: ['brilho', 'brillo'], god: ['divino', 'divino'], gold: ['ouro', 'oro'],
  goo: ['gosma', 'moco'], grab: ['agarra', 'agarre'], grasping: ['agarrando', 'aferrando'],
  gravity: ['gravidade', 'gravedad'], grenade: ['granada', 'granada'], grid: ['grade', 'cuadrícula'],
  ground: ['chão', 'suelo'], gun: ['arma', 'pistola'], halo: ['halo', 'halo'],
  hammer: ['martelo', 'martillo'], hands: ['mãos', 'manos'], haste: ['pressa', 'prisa'],
  hatch: ['chocar', 'eclosionar'], hazard: ['perigo', 'peligro'], haze: ['névoa', 'bruma'],
  heal: ['cura', 'sanar'], healing: ['cura', 'curación'], health: ['vida', 'salud'],
  heart: ['coração', 'corazón'], hearts: ['corações', 'corazones'], heavy: ['pesado', 'pesado'],
  hex: ['hex', 'hex'], hit: ['acerto', 'golpe'], hole: ['buraco', 'agujero'],
  hologram: ['holograma', 'holograma'], holy: ['sagrado', 'sagrado'], homing: ['teleguiado', 'autoguiado'],
  hop: ['pulo', 'salto'], hose: ['mangueira', 'manguera'], hud: ['HUD', 'HUD'],
  hurt: ['ferimento', 'daño'], ice: ['gelo', 'hielo'], icicle: ['estalactite', 'carámbano'],
  impact: ['impacto', 'impacto'], implosion: ['implosão', 'implosión'], in: ['em', 'en'],
  insect: ['inseto', 'insecto'], invincible: ['invencível', 'invencible'], iris: ['íris', 'iris'],
  item: ['item', 'objeto'], jacobs: ['Jacobs', 'Jacobs'], jellyfish: ['água-viva', 'medusa'],
  jet: ['jato', 'chorro'], jetpack: ['mochila a jato', 'jetpack'], jewel: ['joia', 'joya'],
  jump: ['salto', 'salto'], key: ['chave', 'llave'], ladder: ['escada', 'escalera'],
  lamp: ['lâmpada', 'lámpara'], lance: ['lança', 'lanza'], landing: ['aterrissagem', 'aterrizaje'],
  laser: ['laser', 'láser'], lash: ['chicote', 'latigazo'], lattice: ['treliça', 'celosía'],
  launcher: ['lançador', 'lanzador'], leaf: ['folha', 'hoja'], leave: ['deixar', 'dejar'],
  leaves: ['folhas', 'hojas'], level: ['nível', 'nivel'], life: ['vida', 'vida'],
  lift: ['elevar', 'elevar'], light: ['luz', 'luz'], lightning: ['raio', 'rayo'],
  lights: ['luzes', 'luces'], lines: ['linhas', 'líneas'], liquid: ['líquido', 'líquido'],
  loop: ['loop', 'bucle'], loot: ['tesouro', 'botín'], lost: ['perdido', 'perdido'],
  love: ['amor', 'amor'], low: ['baixo', 'bajo'], machine: ['máquina', 'máquina'],
  maelstrom: ['redemoinho', 'remolino'], magic: ['magia', 'magia'], mana: ['mana', 'maná'],
  manga: ['mangá', 'manga'], meadow: ['campo', 'pradera'], medal: ['medalha', 'medalla'],
  medieval: ['medieval', 'medieval'], melee: ['corpo a corpo', 'cuerpo a cuerpo'], metal: ['metal', 'metal'],
  meteor: ['meteoro', 'meteoro'], miasma: ['miasma', 'miasma'], missile: ['míssil', 'misil'],
  missiles: ['mísseis', 'misiles'], mist: ['névoa', 'niebla'], money: ['dinheiro', 'dinero'],
  monster: ['monstro', 'monstruo'], moon: ['lua', 'luna'], move: ['movimento', 'movimiento'],
  movement: ['movimento', 'movimiento'], mushroom: ['cogumelo', 'hongo'], muzzle: ['boca', 'bocacha'],
  nature: ['natureza', 'naturaleza'], necro: ['necromante', 'nigromante'],
  necromancy: ['necromancia', 'nigromancia'], night: ['noite', 'noche'], ninja: ['ninja', 'ninja'],
  northern: ['norte', 'norte'], nova: ['nova', 'nova'], nuke: ['bomba atômica', 'bomba atómica'],
  number: ['número', 'número'], off: ['desligar', 'apagar'], one: ['um', 'uno'],
  open: ['abrir', 'abrir'], orb: ['orbe', 'orbe'], orbit: ['órbita', 'órbita'],
  out: ['fora', 'fuera'], pad: ['plataforma', 'plataforma'], parry: ['defender', 'parar'],
  party: ['festa', 'fiesta'], petals: ['pétalas', 'pétalos'], petrified: ['petrificado', 'petrificado'],
  petrify: ['petrificar', 'petrificar'], pickup: ['coletável', 'objeto'], pierce: ['perfurar', 'perforar'],
  pillar: ['pilar', 'pilar'], pistol: ['pistola', 'pistola'], pixel: ['pixel', 'píxel'],
  pixels: ['pixels', 'píxeles'], plant: ['planta', 'planta'], plasma: ['plasma', 'plasma'],
  plus: ['mais', 'más'], poison: ['veneno', 'veneno'], poisoned: ['envenenado', 'envenenado'],
  polearm: ['arma de haste', 'arma de asta'], pond: ['lagoa', 'estanque'], poof: ['puf', 'puf'],
  pop: ['estourar', 'estallar'], portal: ['portal', 'portal'], potion: ['poção', 'poción'],
  pound: ['martelada', 'golpe'], pow: ['POW', 'POW'], power: ['poder', 'poder'],
  projectile: ['projétil', 'proyectil'], projector: ['projetor', 'proyector'], prop: ['objeto', 'objeto'],
  puddle: ['poça', 'charco'], pulse: ['pulso', 'pulso'], punch: ['soco', 'puñetazo'],
  quake: ['terremoto', 'terremoto'], quest: ['missão', 'misión'], radiant: ['radiante', 'radiante'],
  rage: ['fúria', 'furia'], rain: ['chuva', 'lluvia'], ranged: ['à distância', 'a distancia'],
  rapier: ['rapieira', 'rapiera'], rarity: ['raridade', 'rareza'], ray: ['raio', 'rayo'],
  rays: ['raios', 'rayos'], reactor: ['reator', 'reactor'], reap: ['ceifar', 'segar'],
  relic: ['relíquia', 'relicia'], reptile: ['réptil', 'reptil'], respawn: ['renascer', 'reaparecer'],
  rest: ['descanso', 'descanso'], restore: ['restaurar', 'restaurar'],
  resurrect: ['ressuscitar', 'resucitar'], resurrection: ['ressurreição', 'resurrección'],
  retro: ['retrô', 'retro'], revive: ['reviver', 'revivir'], reward: ['recompensa', 'recompensa'],
  rgb: ['RGB', 'RGB'], ricochet: ['ricochete', 'rebote'], rift: ['fenda', 'grieta'],
  ring: ['anel', 'anillo'], rings: ['anéis', 'anillos'], ripple: ['ondulação', 'ondulación'],
  ripples: ['ondulações', 'ondulaciones'], rise: ['subir', 'subir'], rising: ['subindo', 'subiendo'],
  rock: ['pedra', 'roca'], rocket: ['foguete', 'cohete'], rocks: ['pedras', 'rocas'],
  root: ['raiz', 'raíz'], roots: ['raízes', 'raíces'], rubble: ['escombros', 'escombros'],
  ruby: ['rubi', 'rubí'], rune: ['runa', 'runa'], runes: ['runas', 'runas'],
  saint: ['santo', 'santo'], sakura: ['cerejeira', 'cerezo'], saw: ['serra', 'sierra'],
  scan: ['scanner', 'escaneo'], scanline: ['linha de scan', 'línea de escaneo'],
  scanner: ['scanner', 'escáner'], school: ['cardume', 'banco'], sci: ['ficção', 'ciencia'],
  scifi: ['ficção científica', 'ciencia ficción'], scratch: ['riscar', 'rayar'],
  screen: ['tela', 'pantalla'], scythe: ['foice', 'guadaña'], sea: ['mar', 'mar'],
  security: ['segurança', 'seguridad'], shadow: ['sombra', 'sombra'], shard: ['fragmento', 'fragmento'],
  shards: ['fragmentos', 'fragmentos'], shatter: ['estilhaçar', 'hacer añicos'],
  shell: ['projétil', 'cáscara'], shield: ['escudo', 'escudo'], shock: ['choque', 'impacto'],
  shockwave: ['onda de choque', 'onda expansiva'], shooting: ['disparo', 'disparo'],
  shot: ['tiro', 'disparo'], shotgun: ['escopeta', 'escopeta'], shots: ['tiros', 'disparos'],
  shrapnel: ['estilhaços', 'metralla'], sick: ['doente', 'enfermo'], sigil: ['selo', 'sello'],
  signal: ['sinal', 'señal'], skull: ['caveira', 'calavera'], skulls: ['caveiras', 'calaveras'],
  sky: ['céu', 'cielo'], slam: ['batida', 'porterazo'], slash: ['corte', 'corte'],
  slats: ['ripas', 'listones'], sleep: ['sono', 'sueño'], slime: ['gosma', 'slime'],
  slow: ['lento', 'lento'], slowed: ['desacelerado', 'ralentizado'], sludge: ['lodo', 'lodo'],
  smash: ['esmagar', 'aplastar'], smg: ['SMG', 'SMG'], smite: ['castigo', 'castigo'],
  smoke: ['fumaça', 'humo'], snake: ['cobra', 'serpiente'], snare: ['armadilha', 'trampa'],
  snow: ['neve', 'nieve'], snowflake: ['floco de neve', 'copo de nieve'], soul: ['alma', 'alma'],
  space: ['espaço', 'espacio'], spark: ['faísca', 'chispa'], sparkle: ['brilho', 'brillo'],
  sparks: ['faíscas', 'chispas'], spawn: ['surgir', 'aparecer'], spear: ['lança', 'lanza'],
  spectral: ['espectral', 'espectral'], speed: ['velocidade', 'velocidad'], spell: ['feitiço', 'hechizo'],
  sphere: ['esfera', 'esfera'], spike: ['espinho', 'púa'], spikes: ['espinhos', 'púas'],
  spin: ['giro', 'giro'], spirit: ['espírito', 'espíritu'], splash: ['respingo', 'salpicadura'],
  spooky: ['assustador', 'escalofriante'], spore: ['esporo', 'espora'], spores: ['esporos', 'esporas'],
  spotlight: ['holofote', 'foco'], spray: ['jato', 'rociada'], spring: ['mola', 'resorte'],
  stab: ['estocada', 'puñalada'], star: ['estrela', 'estrella'], stars: ['estrelas', 'estrellas'],
  start: ['início', 'inicio'], status: ['status', 'estado'], steal: ['roubar', 'robar'],
  steam: ['vapor', 'vapor'], stomp: ['pisada', 'pisotón'], stone: ['pedra', 'piedra'],
  stop: ['parar', 'detener'], storm: ['tempestade', 'tormenta'], stream: ['fluxo', 'chorro'],
  strike: ['golpe', 'golpe'], stun: ['atordoar', 'aturdir'], stunned: ['atordoado', 'aturdido'],
  summon: ['invocar', 'invocar'], sun: ['sol', 'sol'], sunbeam: ['raio de sol', 'rayo de sol'],
  sunburst: ['explosão solar', 'estallido solar'], surf: [' superfície', 'superficie'],
  surface: ['superfície', 'superficie'], surprise: ['surpresa', 'sorpresa'], sweep: ['varredura', 'barrido'],
  swim: ['nadar', 'nadar'], swipe: ['deslizar', 'deslizar'], swirl: ['redemoinho', 'remolino'],
  switch: ['alternar', 'cambiar'], sword: ['espada', 'espada'], tar: ['piche', 'alquitrán'],
  target: ['alvo', 'objetivo'], tech: ['tecnologia', 'tecnología'], teleport: ['teletransporte', 'teletransporte'],
  teleporter: ['teletransportador', 'teletransportador'], tendril: ['tentáculo', 'zarcillo'],
  tendrils: ['tentáculos', 'zarcillos'], tentacle: ['tentáculo', 'tentáculo'],
  tesla: ['Tesla', 'Tesla'], text: ['texto', 'texto'], thorns: ['espinhos', 'espinas'],
  throw: ['arremesso', 'lanzamiento'], thrust: ['estocada', 'empujón'], thump: ['batida', 'golpe'],
  thunder: ['trovão', 'trueno'], thunderclap: ['trovão', 'trueno'], time: ['tempo', 'tiempo'],
  timer: ['cronômetro', 'temporizador'], toast: ['aviso', 'aviso'], top: ['topo', 'arriba'],
  torch: ['tocha', 'antorcha'], tornado: ['tornado', 'tornado'], toxic: ['tóxico', 'tóxico'],
  tracer: ['traçante', 'trazador'], tractor: ['trator', 'tractor'], transition: ['transição', 'transición'],
  trap: ['armadilha', 'trampa'], treasure: ['tesouro', 'tesoro'], tv: ['TV', 'TV'],
  ui: ['interface', 'interfaz'], ultimate: ['supremo', 'definitivo'], undead: ['morto-vivo', 'no muerto'],
  underwater: ['subaquático', 'submarino'], unlock: ['desbloquear', 'desbloquear'],
  up: ['acima', 'arriba'], uppercut: ['gancho', 'gancho'], vanish: ['desaparecer', 'desaparecer'],
  vent: ['duto', 'conducto'], vine: ['vinha', 'enredadera'], void: ['vazio', 'vacío'],
  volley: ['saraivada', 'ráfaga'], vortex: ['vórtice', 'vórtice'], wall: ['parede', 'muro'],
  warp: ['dobra', 'salto'], water: ['água', 'agua'], waterfall: ['cachoeira', 'cascada'],
  wave: ['onda', 'ola'], weapon: ['arma', 'arma'], weather: ['clima', 'clima'],
  whip: ['chicote', 'látigo'], whirlpool: ['redemoinho', 'remolino'], wind: ['vento', 'viento'],
  wings: ['asas', 'alas'], winter: ['inverno', 'invierno'], wipe: ['limpar', 'borrar'],
  wireframe: ['malha', 'estructura alámbrica'], wisp: ['fogo-fátuo', 'fuego fatuo'],
  wound: ['ferida', 'herida'], xp: ['XP', 'XP'], zap: ['Descarga', 'Descarga'], zzz: ['ZZZ', 'ZZZ']
}

const CONECTORES_PT = new Set(['de', 'do', 'da', 'dos', 'das', 'em', 'no', 'na', 'com', 'e', 'para', 'a', 'o'])
const CONECTORES_ES = new Set(['de', 'del', 'la', 'las', 'el', 'los', 'en', 'con', 'y', 'a', 'o', 'al'])

const ESPECIAIS = {
  'fire/fireball': ['Bola de fogo', 'Bola de fuego'],
  'ui/confetti': ['Confete', 'Confeti'],
  'ui/heart-lost': ['Coração perdido', 'Corazón perdido'],
  'explosions/big-explosion': ['Grande explosão', 'Gran explosión'],
  'lightning/lightning-strike': ['Raio', 'Rayo'],
  'weather/rain': ['Chuva', 'Lluvia'],
  'weather/snow': ['Neve', 'Nieve'],
  'arcane/portal': ['Portal', 'Portal'],
  'ui/level-up': ['Subir de nível', 'Subir de nivel'],
  'ui/quest-complete': ['Missão concluída', 'Misión completada'],
  'ui/coin-collect': ['Coletar moeda', 'Recoger moneda'],
  'ui/damage-number': ['Número de dano', 'Número de daño'],
  'ui/crit-number': ['Número crítico', 'Número crítico'],
  'ui/health-bar-hit': ['Acerto na barra de vida', 'Golpe en la barra de salud'],
  'ui/combo-counter': ['Contador de combo', 'Contador de combo'],
  'ui/countdown': ['Contagem regressiva', 'Cuenta atrás'],
  'ui/achievement': ['Conquista', 'Logro'],
  'ui/exclamation': ['Exclamação', 'Exclamación'],
  'weather/cherry-blossoms': ['Flores de cerejeira', 'Flores de cerezo'],
  'weather/falling-leaves': ['Folhas caindo', 'Hojas cayendo'],
  'weather/shooting-stars': ['Estrelas cadentes', 'Estrellas fugaces'],
  'weather/fireflies': ['Vagalumes', 'Luciérnagas'],
  'weather/god-rays': ['Raios de luz', 'Rayos de luz'],
  'explosions/cartoon-pow': ['POW de quadrinhos', 'POW de cómic'],
  'explosions/firework-burst': ['Explosão de fogos', 'Explosión de fuegos artificiales'],
  'explosions/firework-rocket': ['Foguete de festa', 'Cohete de fuegos artificiales']
}

// Palavras-chave adicionais de busca por conceito (sem acentos; normalizarBusca remove acentos)
const CONCEITOS = {
  'pt-BR': {
    fire: ['fogo', 'chamas', 'incendio', 'queimar', 'brasas'],
    fireball: ['bola de fogo', 'fogo'],
    flame: ['fogo', 'chama'],
    flames: ['fogo', 'chama'],
    flamethrower: ['fogo', 'chama'],
    campfire: ['fogo', 'fogueira'],
    lightning: ['raio', 'relampago', 'eletricidade', 'trovao'],
    electric: ['raio', 'eletricidade'],
    zap: ['raio', 'descarga'],
    thunder: ['raio', 'trovao'],
    heart: ['coracao', 'amor', 'vida'],
    hearts: ['coracao', 'amor'],
    health: ['vida', 'cura', 'coracao'],
    heal: ['cura', 'vida', 'coracao'],
    healing: ['cura', 'vida'],
    love: ['coracao', 'amor'],
    explosion: ['explosao', 'estouro', 'bomba', 'detonacao'],
    blast: ['explosao', 'estouro'],
    burst: ['explosao', 'rajada'],
    bomb: ['explosao', 'bomba'],
    grenade: ['explosao', 'bomba', 'granada'],
    nuke: ['explosao', 'bomba'],
    rain: ['chuva', 'agua', 'tempestade'],
    water: ['agua', 'chuva'],
    storm: ['chuva', 'tempestade', 'raio'],
    snow: ['neve', 'frio', 'inverno'],
    snowflake: ['neve', 'floco'],
    blizzard: ['neve', 'nevasca', 'frio'],
    ice: ['gelo', 'frio'],
    frost: ['gelo', 'frio'],
    frozen: ['gelo', 'frio'],
    icicle: ['gelo'],
    confetti: ['confete', 'festa', 'comemoracao'],
    celebration: ['confete', 'festa', 'comemoracao'],
    party: ['confete', 'festa'],
    firework: ['fogo de artificio', 'festa', 'comemoracao'],
    portal: ['portal', 'teleporte'],
    teleport: ['portal', 'teleporte'],
    rift: ['portal', 'fenda'],
    warp: ['portal', 'teleporte'],
    ghost: ['fantasma', 'assustador'],
    skull: ['caveira', 'assustador'],
    magic: ['magia', 'feitico'],
    arcane: ['magia', 'feitico'],
    rune: ['magia', 'runa'],
    star: ['estrela'],
    stars: ['estrela'],
    wind: ['vento'],
    leaf: ['folha', 'natureza'],
    leaves: ['folha', 'natureza']
  },
  es: {
    fire: ['fuego', 'llamas', 'incendio', 'quemar', 'brasas'],
    fireball: ['bola de fuego', 'fuego'],
    flame: ['fuego', 'llama'],
    flames: ['fuego', 'llama'],
    flamethrower: ['fuego', 'llama'],
    campfire: ['fuego', 'fogata'],
    lightning: ['rayo', 'relámpago', 'electricidad', 'trueno'],
    electric: ['rayo', 'electricidad'],
    zap: ['rayo', 'descarga'],
    thunder: ['rayo', 'trueno'],
    heart: ['corazón', 'amor', 'vida'],
    hearts: ['corazón', 'amor'],
    health: ['vida', 'curación', 'corazón'],
    heal: ['curación', 'vida', 'corazón'],
    healing: ['curación', 'vida'],
    love: ['corazón', 'amor'],
    explosion: ['explosión', 'estallido', 'bomba', 'detonación'],
    blast: ['explosión', 'estallido'],
    burst: ['explosión', 'ráfaga'],
    bomb: ['explosión', 'bomba'],
    grenade: ['explosión', 'bomba', 'granada'],
    nuke: ['explosión', 'bomba'],
    rain: ['lluvia', 'agua', 'tormenta'],
    water: ['agua', 'lluvia'],
    storm: ['lluvia', 'tormenta', 'rayo'],
    snow: ['nieve', 'frío', 'invierno'],
    snowflake: ['nieve', 'copo'],
    blizzard: ['nieve', 'ventisca', 'frío'],
    ice: ['hielo', 'frío'],
    frost: ['hielo', 'frío'],
    frozen: ['hielo', 'frío'],
    icicle: ['hielo'],
    confetti: ['confeti', 'fiesta', 'celebración'],
    celebration: ['confeti', 'fiesta', 'celebración'],
    party: ['confeti', 'fiesta'],
    firework: ['fuegos artificiales', 'fiesta', 'celebración'],
    portal: ['portal', 'teletransporte'],
    teleport: ['portal', 'teletransporte'],
    rift: ['portal', 'grieta'],
    warp: ['portal', 'teletransporte'],
    ghost: ['fantasma', 'escalofriante'],
    skull: ['calavera', 'escalofriante'],
    magic: ['magia', 'hechizo'],
    arcane: ['magia', 'hechizo'],
    rune: ['magia', 'runa'],
    star: ['estrella'],
    stars: ['estrella'],
    wind: ['viento'],
    leaf: ['hoja', 'naturaleza'],
    leaves: ['hoja', 'naturaleza']
  }
}

function capitalizar(texto, conectores) {
  return texto
    .split(/(\s+|-)/)
    .map((parte) => {
      if (!parte || /^[\s-]+$/.test(parte)) return parte
      const baixa = parte.toLowerCase()
      if (conectores.has(baixa)) return baixa
      return baixa.charAt(0).toUpperCase() + baixa.slice(1)
    })
    .join('')
}

function traduzirPalavras(texto, indice) {
  return String(texto || '')
    .toLowerCase()
    .replace(/[^a-z0-9\s-]/g, ' ')
    .split(/[\s-]+/)
    .filter(Boolean)
    .map((p) => VOCAB[p]?.[indice] ?? p)
    .join(' ')
}

function nomeLocal(efeito, idioma) {
  if (!efeito) return ''
  if (idioma === 'en') return efeito.nome
  const especial = ESPECIAIS[efeito.id]
  if (especial) return especial[idioma === 'es' ? 1 : 0]
  const indice = idioma === 'es' ? 1 : 0
  return capitalizar(traduzirPalavras(efeito.nome, indice), idioma === 'es' ? CONECTORES_ES : CONECTORES_PT)
}

export function categoriasEfeitoLocal(idioma = 'pt-BR') {
  const mapa = CATEGORIAS[idioma] ?? CATEGORIAS['pt-BR']
  return CATEGORIAS_EFEITO.map((c) => ({ ...c, nome: mapa[c.id] ?? c.nome }))
}

export function nomeEfeitoLocal(id, idioma = 'pt-BR') {
  const idLimpo = String(id || '').replace(/^fx:/, '')
  const efeito = EFEITOS_POR_ID[idLimpo]
  return efeito ? nomeLocal(efeito, idioma) : idLimpo
}

export function rotuloEfeitoLocal(id, idioma = 'pt-BR') {
  const prefixo = idioma === 'en' ? '✨ Effect: ' : idioma === 'es' ? '✨ Efecto: ' : '✨ Efeito: '
  return `${prefixo}${nomeEfeitoLocal(id, idioma)}`
}

export function tagsEfeitoLocal(efeito, idioma = 'pt-BR') {
  if (!efeito) return []
  const indice = idioma === 'es' ? 1 : 0
  const categoria = (CATEGORIAS[idioma] ?? CATEGORIAS['pt-BR'])[efeito.categoria] ?? ''
  const base = [efeito.nome, ...(efeito.tags || []), categoria]
  const traduzidas = base.flatMap((termo) => {
    const palavras = String(termo || '')
      .toLowerCase()
      .replace(/[^a-z0-9\s-]/g, ' ')
      .split(/[\s-]+/)
      .filter(Boolean)
    return [String(termo || ''), traduzirPalavras(termo, indice), ...palavras.map((p) => VOCAB[p]?.[indice] ?? p)]
  })
  const conceitos = (efeito.tags || []).flatMap((tag) => CONCEITOS[idioma]?.[tag] ?? [])
  return [...new Set([nomeLocal(efeito, idioma), categoria, ...traduzidas, ...conceitos, efeito.id].filter(Boolean))]
}

export function filtrarEfeitos(termo = '', categoria = 'todos', idioma = 'pt-BR') {
  const q = normalizarBusca(termo)
  const cats = CATEGORIAS[idioma] ?? CATEGORIAS['pt-BR']
  return EFEITOS.filter((e) => {
    if (categoria !== 'todos' && e.categoria !== categoria) return false
    if (!q) return true
    const alvo = normalizarBusca(
      [nomeLocal(e, idioma), e.id, cats[e.categoria] ?? '', e.desc || '', ...tagsEfeitoLocal(e, idioma)].join(' ')
    )
    return alvo.includes(q)
  })
}
