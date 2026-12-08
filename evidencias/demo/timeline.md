# Demonstracao - linha do tempo das eleicoes

Fonte: `evidencias/demo/logs-nos.jsonl` (46 eventos). Tempos relativos a 2026-12-08T06:19:51.155Z.

## 1. Blocos de lideranca

| # | Lider | Declarou-se em | Nos que passaram a apontar o lider (tempo) |
|---|---|---|---|
| 1 | **no 3** | 06:19:52.315 (+1.160s) | no 1 (+1.161s), no 2 (+1.161s) |
| 2 | **no 4** | 06:19:55.970 (+4.815s) | no 1 (+4.817s), no 2 (+4.817s), no 3 (+4.817s) |

## 2. Eleicoes (quem perguntou, quem respondeu, quem venceu)

| Eleicao | Aberta por | Inicio | Motivo | Perguntou a | Ok de | Sem resposta | Desfecho | Duracao |
|---|---|---|---|---|---|---|---|---|
| 1-1 | no 1 | 06:19:51.911 (+0.756s) | suspeita de falha do lider 4 | 2, 3, 4 | 2, 3 | 4 (tempo-limite de 400 ms) | encerrada ao reconhecer o lider 3 | 405 ms |
| 2-1 | no 2 | 06:19:51.913 (+0.758s) | recebeu Eleicao do no 1 | 3, 4 | 3 | 4 (tempo-limite de 400 ms) | encerrada ao reconhecer o lider 3 | 403 ms |
| 3-1 | no 3 | 06:19:51.913 (+0.758s) | recebeu Eleicao do no 1 | 4 | - | 4 (tempo-limite de 400 ms) | **no 3 venceu** (nenhum maior respondeu Ok) | 402 ms |
| 4-1 | no 4 | 06:19:55.970 (+4.815s) | contesta lideranca do no 3 | (ninguem: e o maior) | - | - | **no 4 venceu** (nao ha nos maiores) | 0 ms |

## 3. Eventos em ordem de tempo

```text
06:19:51.155   +0.000s  no 4  lider=4  processo recebeu sinal de parada [sinal de parada recebido]
06:19:51.911   +0.756s  no 1  lider=4  suspeita de falha do lider (silencio) (de/sobre no 4) [lider 4 em silencio por 917 ms]
06:19:51.911   +0.756s  no 1  lider=4  abre eleicao [motivo=suspeita de falha do lider 4; pergunta aos maiores [2, 3, 4]] [1-1]
06:19:51.911   +0.756s  no 1  lider=4  envia Eleicao -> no 2 [1-1]
06:19:51.911   +0.756s  no 1  lider=4  envia Eleicao -> no 3 [1-1]
06:19:51.911   +0.756s  no 1  lider=4  envia Eleicao -> no 4 [1-1]
06:19:51.913   +0.758s  no 2  lider=4  recebe Eleicao (de/sobre no 1) [1-1]
06:19:51.913   +0.758s  no 2  lider=4  responde Ok -> no 1 [1-1]
06:19:51.913   +0.758s  no 2  lider=4  abre eleicao [motivo=recebeu Eleicao do no 1; pergunta aos maiores [3, 4]] [2-1]
06:19:51.913   +0.758s  no 2  lider=4  envia Eleicao -> no 3 [2-1]
06:19:51.913   +0.758s  no 2  lider=4  envia Eleicao -> no 4 [2-1]
06:19:51.913   +0.758s  no 3  lider=4  recebe Eleicao (de/sobre no 1) [1-1]
06:19:51.913   +0.758s  no 3  lider=4  responde Ok -> no 1 [1-1]
06:19:51.913   +0.758s  no 3  lider=4  abre eleicao [motivo=recebeu Eleicao do no 1; pergunta aos maiores [4]] [3-1]
06:19:51.913   +0.758s  no 3  lider=4  envia Eleicao -> no 4 [3-1]
06:19:51.914   +0.759s  no 3  lider=4  recebe Eleicao (de/sobre no 2) [2-1]
06:19:51.914   +0.759s  no 3  lider=4  responde Ok -> no 2 [2-1]
06:19:52.312   +1.157s  no 1  lider=4  recebe Ok (de/sobre no 2) [1-1]
06:19:52.312   +1.157s  no 1  lider=4  recebe Ok (de/sobre no 3) [1-1]
06:19:52.312   +1.157s  no 1  lider=4  sem resposta (de/sobre no 4) [tempo-limite de 400 ms] [1-1]
06:19:52.312   +1.157s  no 1  lider=4  desiste e aguarda Coordenador [Ok de [2, 3]] [1-1]
06:19:52.314   +1.159s  no 2  lider=4  recebe Ok (de/sobre no 3) [2-1]
06:19:52.314   +1.159s  no 2  lider=4  sem resposta (de/sobre no 4) [tempo-limite de 400 ms] [2-1]
06:19:52.314   +1.159s  no 2  lider=4  desiste e aguarda Coordenador [Ok de [3]] [2-1]
06:19:52.315   +1.160s  no 3  lider=4  sem resposta (de/sobre no 4) [tempo-limite de 400 ms] [3-1]
06:19:52.315   +1.160s  no 3  lider=3  VENCE: declara-se lider [nenhum maior respondeu Ok] [3-1]
06:19:52.316   +1.161s  no 1  lider=4  recebe Coordenador (de/sobre no 3) [3-1]
06:19:52.316   +1.161s  no 1  lider=3  passa a apontar o lider (de/sobre no 3) [via Coordenador; anterior=Some(4)] [1-1]
06:19:52.316   +1.161s  no 2  lider=4  recebe Coordenador (de/sobre no 3) [3-1]
06:19:52.316   +1.161s  no 2  lider=3  passa a apontar o lider (de/sobre no 3) [via Coordenador; anterior=Some(4)] [2-1]
06:19:52.316   +1.161s  no 3  lider=3  envia Coordenador -> no 2 [3-1]
06:19:52.317   +1.162s  no 3  lider=3  envia Coordenador -> no 1 [3-1]
06:19:52.716   +1.561s  no 3  lider=3  Coordenador nao entregue -> no 4 [tempo-limite de 400 ms] [3-1]
06:19:55.942   +4.787s  no 4  lider=-  processo iniciou [pares=[1, 2, 3] heartbeat_ms=250 leader_timeout_ms=900 ok_wait_ms=400 coord_wait_ms=1500]
06:19:55.970   +4.815s  no 4  lider=-  contesta lider menor (de/sobre no 3) [no 3 se apresenta como lider, mas 4 e maior e esta vivo]
06:19:55.970   +4.815s  no 4  lider=-  abre eleicao [motivo=contesta lideranca do no 3; pergunta aos maiores []] [4-1]
06:19:55.970   +4.815s  no 4  lider=4  VENCE: declara-se lider [nao ha nos maiores] [4-1]
06:19:55.972   +4.817s  no 1  lider=3  recebe Coordenador (de/sobre no 4) [4-1]
06:19:55.972   +4.817s  no 1  lider=4  passa a apontar o lider (de/sobre no 4) [via Coordenador; anterior=Some(3)]
06:19:55.972   +4.817s  no 2  lider=3  recebe Coordenador (de/sobre no 4) [4-1]
06:19:55.972   +4.817s  no 2  lider=4  passa a apontar o lider (de/sobre no 4) [via Coordenador; anterior=Some(3)]
06:19:55.972   +4.817s  no 3  lider=3  recebe Coordenador (de/sobre no 4) [4-1]
06:19:55.972   +4.817s  no 3  lider=4  passa a apontar o lider (de/sobre no 4) [via Coordenador; anterior=Some(3)]
06:19:55.972   +4.817s  no 4  lider=4  envia Coordenador -> no 1 [4-1]
06:19:55.972   +4.817s  no 4  lider=4  envia Coordenador -> no 3 [4-1]
06:19:55.972   +4.817s  no 4  lider=4  envia Coordenador -> no 2 [4-1]
```
