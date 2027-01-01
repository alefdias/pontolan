# Changelog

Todas as mudanças notáveis deste projeto serão documentadas neste arquivo.

O formato é baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/),
e este projeto adere ao [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [0.9.20] - 2026-12-30

### Adicionado
- Licença do projeto alterada para **AGPL-3.0-or-later** em `LICENSE`, metadados (`package.json`, `Cargo.toml`, `tauri.conf.json`) e artefatos de instalador, com oferta do código-fonte em https://github.com/alefdias/pontolan.
- Termos de Uso e Política de Privacidade em `pt-BR`, `English` e `Español` (`legal/`), exibidos no primeiro uso do app e no instalador; o aceite só é liberado depois de o usuário rolar o texto até o fim e marcar a caixa, e a versão aceita fica registrada localmente.
- Página obrigatória de Termos de Uso e Política de Privacidade no instalador Inno Setup, com seletor de idioma (`pt-BR`, `English`, `Español`), textos localizados e validação do aceite.
- Instaladores NSIS e MSI configurados com os três idiomas e `legal/termos-e-privacidade-instalador.txt`.
- README com prints reais de todas as telas do aplicativo em `docs/screenshots/`.
- Fonte **Noto Color Emoji** embarcada em `src/assets/fonts/` (licença OFL) como fallback global para os emojis aparecerem iguais em qualquer Windows.
- Botão **Criar conversa** na Agenda para abrir o chat direto com um contato cadastrado.

### Alterado
- Desinstalador NSIS com mensagem localizada nos três idiomas e aviso sobre o código-fonte livre.
- Agenda simplificada: cadastro/remoção de contatos, teste de conexão e criação de conversa; removidos edição e Wake-on-LAN pela interface.

### Corrigido
- Instalador **MSI (WiX)** falhava no `light.exe` (`LGHT0311`, code page 1252) por causa do BOM UTF-8 em `legal/termos-e-privacidade-instalador.txt`; o arquivo combinado agora fica sem BOM (o NSIS recebe BOM próprio do Tauri).

## [0.9.19] - 2026-12-30

### Adicionado
- Busca de efeitos pixel em português (`fogo`, `raio`, `coração`, `explosão`, `chuva`) com nomes, categorias e tags localizadas em pt-BR, EN e ES para todos os 244 efeitos.
- Seletor de idioma em Configurações (`pt-BR`, `en`, `es`) que troca imediatamente interface, menus, botões, toasts, notificações, busca e efeitos pixel, sem reiniciar o aplicativo.
- Detecção automática do idioma do sistema no primeiro install (pt-BR em português ou fuso do Brasil, es em espanhol, en nos demais), sempre alterável manualmente.

## [0.9.12] - 2026-12-28

### Corrigido
- **Notificação de mensagens de áudio e arquivos:** mensagens de voz recebidas (`audio-*`) agora são aceitas automaticamente em segundo plano e disparam som, balão de notificação (`🎙️ Mensagem de voz`) e destaque na barra de tarefas assim como mensagens de texto. Ofertas de arquivos comuns também passam a tocar som e exibir notificação ao chegar.

## [0.9.11] - 2026-12-22

### Corrigido
- **Aba Sistema em Configurações:** corrigido erro de digitação (`secao === 'sistema'` → `secao = 'sistema'`) em [Settings.svelte](file:///home/alef/PontoLAN/src/lib/components/Settings.svelte) que impedia abrir a aba Sistema ao clicar.
- **Campo de texto compacto no chat:** altura inicial fixada em `40px` alinhada aos botões e placeholder encurtado em [Chat.svelte](file:///home/alef/PontoLAN/src/lib/components/Chat.svelte) e [app.css](file:///home/alef/PontoLAN/src/app.css).
- **Balão único em tema claro:** exibido apenas o balão interno quando o app está aberto/em foco (em outra conversa) e apenas o balão flutuante claro no canto inferior direito quando minimizado/em segundo plano, sem duplicar com a notificação nativa do Windows.
- **Chat responsivo durante chamada de vídeo:** botões e cabeçalho da gaveta lateral `.call-chat-drawer` adaptados para caber sem cortar e quebrar para baixo em janelas até `1050px`.

## [0.9.10] - 2026-12-22

### Corrigido
- **Travamento total e balão branco ao receber mensagem no Windows:** `show_toast_popup` e `open_from_popup` agora são comandos assíncronos (`async fn`), evitando o deadlock do WebView2 na thread principal ao criar a janela do balão no Windows. Além disso, o balão agora reutiliza a janela oculta (`hide`/`show`) com cor de fundo `#0f172a` para nunca piscar branco nem travar o sistema.

## [0.9.9] - 2026-12-22

### Adicionado
- **Balão flutuante no canto inferior direito:** ao receber mensagem ou aviso com o PontoLAN minimizado ou em segundo plano, sobe um balão próprio no canto inferior direito da tela mostrando quem enviou e o texto para ler sem precisar abrir o app (fecha sozinho após 8,5s ou abre a conversa ao clicar).

### Melhorado
- **Áudio em WAV compatível com Windows e player limpo no chat:** mensagens de voz gravadas agora são convertidas para `.wav` (100% nativo no Windows) e exibem apenas o player de áudio direto na conversa, sem mostrar cartão de arquivo para abrir pasta.

## [0.9.8] - 2026-12-22

### Adicionado
- **Apagar conversa na lista lateral:** clique com o botão direito ou no ícone `⋮` em qualquer conversa para **Favoritar**, **Limpar mensagens** ou **Apagar conversa**. Conversas apagadas somem da lista e não são re-adicionadas automaticamente pelo radar da rede até você adicioná-las novamente em **Descobrir na Rede** ou na **Agenda**.

### Corrigido
- **Arquivo enviado aparece na hora no chat:** corrigido `oferecer_arquivo` em [net.rs](file:///home/alef/PontoLAN/src-tauri/src/net.rs) (agora emite o evento `mensagem`) e `enviarArquivo` em [App.svelte](file:///home/alef/PontoLAN/src/App.svelte) para exibir o card do arquivo imediatamente após enviar, sem precisar fechar e reabrir o aplicativo.

## [0.9.7] - 2026-12-22

### Melhorado
- **Volume máximo nos sons de notificação e chamada:** [sound.js](file:///home/alef/PontoLAN/src/lib/sound.js) agora usa compressor de áudio (`DynamicsCompressorNode`), ondas combinadas (`triangle` + `square`) e ganho máximo (`0.95`–`1.0`) para que mensagens, avisos gerais, alertas urgentes e chamadas toquem bem alto e nítido.

## [0.9.6] - 2026-12-22

### Adicionado
- **Chamada em grupo integrada na tela da conversa:** a chamada em grupo ativa agora preenche a área da conversa (igual à chamada individual), com botão **💬 Chat** para abrir e fechar o painel lateral responsivo durante a chamada.
- **Toque alto e sobreposição total em chamadas:** ao receber uma chamada de voz ou vídeo (individual ou em grupo), o PontoLAN toca um aviso sonoro mais alto e contínuo, sai da bandeja/minimizado e fica sobreposto a qualquer janela aberta (`always_on_top`) até você atender ou recusar (mensagens comuns continuam apenas notificando).

## [0.9.5] - 2026-12-22

### Adicionado
- **Apagar para todos ou apenas para mim:** ao clicar na lixeira de uma mensagem, é possível escolher **Apagar para todos** (nas mensagens enviadas) ou **Apagar apenas para mim** (em qualquer mensagem).
- **Botões rápidos no Aviso Geral:** adicionados **Marcar todos** e **Desmarcar todos** na seleção de destinatários.

### Corrigido
- **Sons, notificações e badge na barra de tarefas (minimizado):** corrigido o formato do payload no listener de mensagens (`e.payload.mensagem`) que impedia tocar o som, alertar avisos gerais e chamar atenção quando minimizado; adicionados toque contínuo para ligações recebidas (`iniciarToqueChamada`/`pararToqueChamada`), desbloqueio seguro de `AudioContext` no WebView2, notificações quando a janela está minimizada ou sem foco, e contagem de não lidas preservada enquanto minimizado para exibir o balão vermelho com o número no ícone da barra de tarefas.
- **Seleção de destinatários no Aviso Geral:** corrigido `$effect` que resetava as caixas marcadas a cada atualização em segundo plano.
- **Nome inicial do computador:** corrigido `$effect` no onboarding que repreenchia o nome antigo ao apagar todos os caracteres do campo.

## [0.9.4] - 2026-12-16

### Corrigido
- **Travamento ao abrir no Windows e Linux ("não está respondendo"):** eliminado deadlock no mutex do banco de dados (`state.db()`) dentro de `commands::status` (onde `chamadas_perdidas` e `invisivel` disputavam o mesmo lock na thread principal), além de outros dois deadlocks semelhantes em `net.rs` (`negociar_partes` no modo invisível e `preparar_contato` ao renomear por fingerprint). Com isso, todos os contatos e conversas antigas do banco `pontolan.db` carregam imediatamente ao iniciar.

## [0.9.0] - 2026-12-14

### Adicionado
- **Privacidade & Modo Invisível (Fora da Rede):** escolha já na instalação ou em **Configurações → Privacidade** deixar o computador oculto da descoberta automática da rede local.
- **Busca e Solicitação por IP com Aceite Mútuo:** em **Descobrir na Rede**, procure um computador escondido pelo IP; a máquina destino salta na tela com pedido de aprovação e só aparece para conversar após clicar em **Aceitar e aparecer**.
- **Configurações Profissionais por Abas:** organizadas em **Conta**, **Privacidade**, **Aparência**, **Rede & Backup** e **Sistema**.
- **Transferência de Arquivos dentro do Acesso Remoto (X ↔ Y):** botões **Enviar arquivo** / **Enviar pasta**, arrastar-e-soltar na tela remota e aceite direto de arquivos recebidos sem sair da sessão remota.

## [0.8.9] - 2026-12-14

### Melhorado
- Troca de `reg.exe` pela API nativa `winreg` e `SolidCompression=no` no Inno Setup para reduzir falsos positivos em antivírus.

## [0.8.8] - 2026-12-14

### Adicionado
- Vídeo da chamada ocupando toda a área da conversa com gaveta lateral responsiva de chat.
- Captura nativa da tela inteira no acesso remoto do Windows (`xcap`), sem janela de seleção de tela, e foco automático ao receber chamada ou pedido remoto.

## [0.8.7] - 2026-12-13

### Adicionado
- Proteção antivírus em 3 camadas nas transferências: varredura via Windows Defender (`MpCmdRun.exe`), bloqueio de extensão dupla disfarçada e gravação de `Zone.Identifier`.

## [0.8.6] - 2026-12-12

### Corrigido
- Início automático duplicado no Windows: o PontoLAN agora usa **instância única**, então abrir de novo (logon, atalho ou atualização) apenas traz a janela existente para a frente em vez de iniciar um segundo processo.
- Instaladores (Inno Setup e NSIS) deixam de gravar `HKLM\...\Run\PontoLAN` e passam a remover essa entrada antiga; o app mantém uma única entrada em `HKCU\...\Run`, recriada a cada inicialização.
- `CHANGELOG.md` atualizado com o histórico completo de versões (0.3.0 a 0.8.6).

## [0.8.5] - 2026-12-12

### Adicionado
- Computadores descobertos na rede são adicionados e conectados automaticamente às conversas.

## [0.8.4] - 2026-12-12

### Adicionado
- Início automático obrigatório junto com o Windows.

### Corrigido
- A janela principal abre visível, desminimizada e em foco após o logon.

## [0.8.3] - 2026-12-12

### Corrigido
- Alteração do nome da máquina sincronizada em tempo real e na reconexão com os vizinhos.

## [0.8.2] - 2026-12-12

### Adicionado
- Badge numérico vermelho de mensagens não lidas no ícone da barra de tarefas do Windows e no menu Conversas, no estilo WhatsApp.

## [0.8.1] - 2026-12-12

### Alterado
- Desinstalador unificado no Inno Setup, com mensagens amigáveis em PT-BR e sem duplicação no Painel de Controle; o NSIS apenas limpa entradas antigas.

## [0.8.0] - 2026-12-12

### Adicionado
- Áudio rápido no chat, filtros na barra lateral e editor de rabisco em prints.
- Confirmação de leitura nas mensagens de Broadcast.

## [0.7.10] - 2026-12-12

### Corrigido
- Pasta do auto-updater NSIS alinhada ao instalador Inno Setup (`Program Files\PontoLAN`).

## [0.7.9] - 2026-12-12

### Alterado
- Abas do menu lateral integradas diretamente à tela principal, sem popup sobreposto.

## [0.7.8] - 2026-12-12

### Corrigido
- Tema Azul (`#2563eb`) definido como padrão global, com migração da cor antiga salva.

## [0.7.7] - 2026-12-12

### Adicionado
- Modo Escuro Carbono Neutro com alternador Claro/Escuro no menu lateral.

## [0.7.6] - 2026-12-12

### Alterado
- Foto de perfil movida para o topo dos Ajustes.
- Removido o gradiente verde antigo dos botões.

## [0.7.5] - 2026-12-12

### Corrigido
- Barra lateral ajustada ao mockup: Conversas e Buscar contatos no topo, perfil no rodapé.

## [0.7.4] - 2026-12-12

### Corrigido
- Barra lateral branca com o layout do mockup aprovado.

## [0.7.3] - 2026-12-12

### Alterado
- Logo PontoLAN movida para o topo do menu esquerdo (NavRail).

## [0.7.2] - 2026-12-12

### Corrigido
- Removidos verdes residuais, botão "+ Rede" duplicado e rodapé redundante da barra lateral.

## [0.7.1] - 2026-12-12

### Corrigido
- Arquivos recebidos são salvos diretamente na pasta Downloads.

## [0.7.0] - 2026-12-12

### Alterado
- Redesign Azul Royal/Indigo com ícones SVG minimalistas e novo ícone oficial.

## [0.6.1] - 2026-12-12

### Adicionado
- Aba Descobrir na Rede para adicionar amigos, com busca limpa na barra lateral.

## [0.6.0] - 2026-12-12

### Adicionado
- Troca de foto de perfil ao clicar no avatar, incluindo captura pela webcam.

## [0.5.9] - 2026-12-12

### Adicionado
- Votação interativa em enquetes e confirmação de presença em eventos.

## [0.5.8] - 2026-12-12

### Alterado
- Botão "+" unificado com menu para arquivo, pasta, enquete e evento.

## [0.5.7] - 2026-12-12

### Corrigido
- Barra de ações da mensagem alinhada para não cortar na borda esquerda.

## [0.5.6] - 2026-12-12

### Adicionado
- Abertura de arquivo e pasta em um clique, checks visuais estilo WhatsApp e limpeza de conversa.

## [0.5.5] - 2026-12-12

### Adicionado
- Reconexão automática em segundo plano, mantendo contatos online mesmo minimizado ou na bandeja.

## [0.5.4] - 2026-12-12

### Corrigido
- Seletor de arquivos e pastas abre diretamente na Área de Trabalho.

## [0.5.3] - 2026-12-12

### Adicionado
- Banner de auto-update, notificação clicável de mensagem e sincronização de avatar P2P.
- Prints do site atualizados.

## [0.5.2] - 2026-12-12

### Adicionado
- Logo e nomes acompanham a cor do tema, foto de perfil e ícone oficial no atalho do Windows.

## [0.5.1] - 2026-12-12

### Adicionado
- Vídeo da chamada encaixado no chat e suporte a todos os tipos de arquivo.

## [0.5.0] - 2026-12-11

### Adicionado
- Favoritos, encaminhar mensagens, auto-resposta, cores de tema e busca rápida com Ctrl+K.

## [0.4.0] - 2026-12-11

### Adicionado
- Grupos de chat, editar/apagar mensagens, emojis, galeria de arquivos e arrastar contatos.
- Broadcast, colar print com Ctrl+V, preview de imagens, resposta citada, reações e respostas rápidas.
- Alerta urgente, compartilhamento de tela em chamadas, mensagem fixada, notas e lembretes.
- Chamada de vídeo em grupo P2P na LAN.
- Onboarding de primeiro acesso, backup/restauração e auto-update integrado.

## [0.3.0] - 2026-12-10

### Adicionado
- Presença online, busca de mensagens, Wake-on-LAN e envio de pastas.
- Auto-update Tauri integrado.
- Acesso remoto P2P completo e modo claro.
- Rebranding completo para PontoLAN, com novo ícone e primeiro acesso.
- Sons ao enviar e receber mensagens, NavRail lateral com ícones e campo de senha de acesso remoto.
- Status do setor, notificações nativas, busca com Ctrl+F e modo compacto flutuante (260x460).
- Início automático com o Windows.

### Corrigido
- Atendimento de chamadas: ICE do chamador deixou de ser descartado e erro de mídia virou aviso.

## [0.2.0] - 2026-12-10

### Adicionado
- Chamadas de voz e vídeo P2P na LAN via WebRTC direto (`iceServers: []`).
- Sinalização de chamada pelo canal cifrado existente (`47800/TCP`).
- Botões de chamada de voz e vídeo no cabeçalho da conversa.
- Tela de chamada recebida com **Atender** e **Recusar**.
- Controles durante a chamada: **Silenciar** e **Desligar câmera**.

## [0.1.0] - 2026-12-10

### Adicionado
- Mensagens de texto P2P em rede local (porta `47800/TCP`), sem contas e sem servidor.
- Envio e recebimento de arquivos na rede local.
- Agenda de IPs para conectar pelo nome da máquina.
- Bandeja do sistema (system tray) no Windows.
- Fila de saída local quando a máquina de destino está offline.
- Verificação de fingerprint (TOFU) com alerta de segurança.
- Instalador Windows (`PontoLAN-Setup-0.1.0.exe`) via Inno Setup 6.
