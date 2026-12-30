# Solução de Problemas — PontoLAN

| Sintoma | Causa provável | O que fazer |
| --- | --- | --- |
| **"Não conecta"** | IP errado na agenda, app fechado do outro lado ou porta `47800/TCP` bloqueada | Confira o IP na Agenda, verifique se o app está aberto na outra máquina e confira a regra de firewall. |
| **"Conecta e cai"** | Outra conexão simultânea venceu a disputa (o app mantém apenas uma conexão por máquina) | Aguarde alguns segundos; se persistir, feche e reabra o app em apenas uma das pontas. |
| **Mensagem fica "pendente"** | Destinatário offline | Normal: a mensagem fica na fila de saída e será entregue automaticamente quando a máquina voltar. |
| **"Relógio fora da tolerância"** | Diferença de mais de **10 minutos** entre os relógios das máquinas | Acerte a data e hora do Windows nas duas máquinas (ou ative a sincronização automática). |
| **Alerta de "fingerprint mudou"** | A identidade da outra máquina foi recriada (formatação ou pasta de dados apagada) | Confirme com o colega por outro canal (telefone/pessoalmente) antes de aceitar a nova fingerprint. |
| **Arquivo recusado / "hash não confere"** | Transferência corrompida durante o envio | Peça para enviar o arquivo novamente. |
| **Chamada sem áudio** | Microfone bloqueado no Windows, botão mudo ativo ou dispositivo padrão errado | Libere o microfone nas configurações do Windows, verifique se **Silenciar** não está ativo e confira o dispositivo padrão. |
| **Chamada não completa** | Máquinas em redes diferentes, VLAN/VPN ou Wi-Fi de visitantes com isolamento | Conecte as duas máquinas na mesma rede local (preferencialmente cabeada) e desative VPNs. |

---

## Como pedir ajuda

Se precisar de suporte técnico, anote e informe:
- **Versão do PontoLAN** (ex.: `0.2.0`)
- **IP** das duas máquinas envolvidas
- **Porta** configurada (padrão `47800/TCP`)
- **Fingerprint** exibida nos Ajustes
- **Horário aproximado** em que o problema ocorreu

