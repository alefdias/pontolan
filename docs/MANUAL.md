# Manual do Usuário — PontoLAN

O **PontoLAN** é um aplicativo de mensagens e envio de arquivos para rede local (LAN), **sem contas, sem senhas e sem servidor central**. As máquinas conversam diretamente entre si pela porta **47800/TCP**.

---

## 1. Instalação

### Windows (principal)
1. Execute o instalador do **PontoLAN** (`.exe`).
2. Siga as etapas na tela. O instalador copia o aplicativo para `Arquivos de Programas\PontoLAN`, cria atalhos no Menu Iniciar e na Área de Trabalho e libera automaticamente a porta **47800/TCP** no Firewall do Windows.
3. Ao final, marque a opção para iniciar o **PontoLAN**.

### Linux (observação)
No Linux (como Fedora, Ubuntu ou Debian), o aplicativo pode ser executado a partir do binário compilado para Linux ou pacote local, mas **você precisa liberar manualmente a porta 47800/TCP** no firewall (veja a seção 6).

---

## 2. Primeira execução: definir o nome da máquina

Na primeira vez que abrir o PontoLAN:
1. Será solicitado um **nome para esta máquina** (por exemplo: `farmacia`, `manutenção` ou `cozinha`).
2. Esse nome identifica o computador na rede local e aparece para os colegas.
3. Escolha um nome curto, fácil de digitar e sem ambiguidade.

---

## 3. Agenda de IPs

Em redes cabeadas com IPs fixos, você pode cadastrar os computadores da equipe na **Agenda de IPs** para conectar rapidamente pelo nome.

Exemplo real de configuração:

| Nome da máquina | Endereço IP |
| --- | --- |
| `farmacia` | `192.168.1.66` |
| `manutenção` | `192.168.1.68` |
| `cozinha` | `192.168.1.70` |

**Como cadastrar:**
1. Abra a **Agenda de IPs** no painel lateral.
2. Clique em **Adicionar contato / máquina**.
3. Informe o **nome** (ex.: `farmacia`) e o **IP** (ex.: `192.168.1.66`).
4. Salve. A partir daí, o PontoLAN passa a exibir o status da máquina na lista.

---

## 4. Conectar digitando o nome do computador

1. Na barra de busca ou no campo **Conectar**, digite o nome da máquina cadastrada (ex.: `cozinha`).
2. Selecione o resultado na lista para abrir a conversa.
3. Digite sua mensagem e pressione **Enter** para enviar.

> **Dica:** Você também pode clicar diretamente em uma máquina que já esteja na lista da Agenda de IPs.

---

## 5. Enviar arquivos

Você pode enviar documentos, imagens, planilhas e outros arquivos diretamente pela rede local:

- **Arrastar e soltar:** arraste o arquivo do Explorador de Arquivos (ou gerenciador de arquivos) e solte dentro da janela da conversa.
- **Botão de anexo:** clique no ícone de clipe/anexo ao lado da caixa de mensagem, escolha o arquivo e confirme o envio.

O destinatário recebe o arquivo diretamente da sua máquina, sem passar pela internet.

---

## 6. Chamadas de voz e vídeo

Você pode fazer chamadas de voz ou vídeo diretamente pela rede local (1-para-1):

1. Abra a conversa com a máquina que está **online**.
2. Clique no botão de **telefone** (voz) ou de **câmera** (vídeo) no topo da conversa.
3. O outro lado recebe o aviso e clica em **Atender** ou **Recusar**.
4. Durante a chamada, use os controles **Silenciar**, **Desligar câmera** e **Encerrar**.

> **Observação:** Na primeira chamada, permita o acesso ao microfone e à câmera quando o Windows solicitar. Veja mais detalhes em [CHAMADAS.md](file:///home/alef/PontoLAN/docs/CHAMADAS.md).

---

## 7. Firewall (porta 47800/TCP)

Para que outras máquinas consigam enviar mensagens e arquivos para você, a porta **47800/TCP** precisa estar aberta para conexões de entrada.

### Windows
O instalador já cria essa regra automaticamente. Caso precise criar manualmente (no **Prompt de Comando** ou **PowerShell** como Administrador):

```bat
netsh advfirewall firewall add rule name="PontoLAN" dir=in action=allow protocol=TCP localport=47800
```

### Fedora (Linux)
Execute no terminal:

```bash
sudo firewall-cmd --permanent --add-port=47800/tcp
sudo firewall-cmd --reload
```

---

## 7. Mensagens com a máquina desligada (fila de saída)

Se você enviar uma mensagem quando o computador de destino estiver desligado ou fora da rede:
- A mensagem não é perdida: ela entra na **fila de saída** local (marcada como pendente/na fila).
- Assim que a outra máquina voltar a ficar online na rede, o PontoLAN entrega as mensagens pendentes automaticamente na ordem em que foram enviadas.

---

## 8. O que fazer quando um IP muda

Se um computador trocar de endereço IP (por exemplo, de `192.168.1.70` para `192.168.1.75`):
1. Abra a **Agenda de IPs**.
2. Edite o cadastro da máquina correspondente e atualize para o novo IP.
3. Salve a alteração e aguarde alguns segundos para a reconexão.

---

## 9. Fingerprint e segurança (TOFU)

O PontoLAN usa o modelo **TOFU (Trust On First Use — Confiar no Primeiro Uso)**:
- Na primeira conexão com uma máquina, o aplicativo registra a **fingerprint** (impressão digital criptográfica) daquele computador.
- Se em uma conexão futura a fingerprint mudar inesperadamente, o PontoLAN exibe um **alerta de segurança**.
- **Quando isso acontece?** Pode ser porque o sistema foi reinstalado, os dados do app foram apagados ou outro equipamento assumiu o mesmo IP. Confirme com o colega antes de aceitar a nova fingerprint.

---

## 10. Perguntas frequentes (FAQ)

**Preciso de internet para usar o PontoLAN?**
Não. Ele funciona 100% na rede local (cabo ou Wi-Fi interno).

**Preciso criar conta ou senha?**
Não. Basta definir o nome da máquina na primeira execução.

**As mensagens ficam salvas se eu fechar o aplicativo?**
Sim. O histórico local é preservado no computador ao reiniciar o aplicativo.

**Por que uma máquina aparece como offline mesmo ligada?**
Verifique se o PontoLAN está aberto nela, se o IP na Agenda está correto e se a porta `47800/TCP` está liberada no firewall.

---

## 12. Limitações da versão atual

- Funciona **apenas em rede local** (não funciona pela internet).
- **Sem grupos** (apenas conversas e chamadas individuais 1-para-1 entre máquinas).

