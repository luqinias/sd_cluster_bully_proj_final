# Demonstracao - linha do tempo das eleicoes

Fonte: `evidencias/demo/logs-nos.jsonl` (47 eventos). Tempos relativos a 2026-12-08T06:42:29.502Z.

## 1. Blocos de lideranca

| # | Lider | Declarou-se em | Nos que passaram a apontar o lider (tempo) |
|---|---|---|---|
| 0 | **no 4** | antes da janela (lider inicial, todos o apontavam) | todos |
| 1 | **no 3** | 06:42:30.717 (+1.215s) | no 1 (+1.217s), no 2 (+1.217s) |
| 2 | **no 4** | 06:42:34.168 (+4.666s) | no 3 (+4.667s), no 1 (+4.667s), no 2 (+4.667s) |

## 2. Eleicoes (quem perguntou, quem respondeu, quem venceu)

| Eleicao | Aberta por | Inicio | Motivo | Perguntou a | Ok de | Sem resposta | Desfecho | Duracao |
|---|---|---|---|---|---|---|---|---|
| 2-1 | no 2 | 06:42:30.315 (+0.813s) | suspeita de falha do lider 4 | 3, 4 | 3 | 4 (tempo-limite de 400 ms) | encerrada ao reconhecer o lider 3 | 404 ms |
| 3-1 | no 3 | 06:42:30.316 (+0.814s) | suspeita de falha do lider 4 | 4 | - | 4 (tempo-limite de 400 ms) | **no 3 venceu** (nenhum maior respondeu Ok) | 401 ms |
| 1-1 | no 1 | 06:42:30.342 (+0.840s) | suspeita de falha do lider 4 | 2, 3, 4 | 2, 3 | 4 (tempo-limite de 400 ms) | encerrada ao reconhecer o lider 3 | 377 ms |
| 4-1 | no 4 | 06:42:34.168 (+4.666s) | contesta lideranca do no 3 | (ninguem: e o maior) | - | - | **no 4 venceu** (nao ha nos maiores) | 0 ms |

## 3. Eventos em ordem de tempo

```text
06:42:29.502   +0.000s  no 4  lider=4  processo recebeu sinal de parada [sinal de parada recebido]
06:42:30.315   +0.813s  no 2  lider=4  suspeita de falha do lider (silencio) (de/sobre no 4) [lider 4 em silencio por 913 ms]
06:42:30.315   +0.813s  no 2  lider=4  abre eleicao [motivo=suspeita de falha do lider 4; pergunta aos maiores [3, 4]] [2-1]
06:42:30.315   +0.813s  no 2  lider=4  envia Eleicao -> no 3 [2-1]
06:42:30.315   +0.813s  no 2  lider=4  envia Eleicao -> no 4 [2-1]
06:42:30.316   +0.814s  no 3  lider=4  suspeita de falha do lider (silencio) (de/sobre no 4) [lider 4 em silencio por 914 ms]
06:42:30.316   +0.814s  no 3  lider=4  abre eleicao [motivo=suspeita de falha do lider 4; pergunta aos maiores [4]] [3-1]
06:42:30.316   +0.814s  no 3  lider=4  envia Eleicao -> no 4 [3-1]
06:42:30.316   +0.814s  no 3  lider=4  recebe Eleicao (de/sobre no 2) [2-1]
06:42:30.316   +0.814s  no 3  lider=4  responde Ok -> no 2 [2-1]
06:42:30.342   +0.840s  no 1  lider=4  suspeita de falha do lider (silencio) (de/sobre no 4) [lider 4 em silencio por 941 ms]
06:42:30.342   +0.840s  no 1  lider=4  abre eleicao [motivo=suspeita de falha do lider 4; pergunta aos maiores [2, 3, 4]] [1-1]
06:42:30.342   +0.840s  no 1  lider=4  envia Eleicao -> no 2 [1-1]
06:42:30.342   +0.840s  no 1  lider=4  envia Eleicao -> no 3 [1-1]
06:42:30.342   +0.840s  no 1  lider=4  envia Eleicao -> no 4 [1-1]
06:42:30.344   +0.842s  no 3  lider=4  recebe Eleicao (de/sobre no 1) [1-1]
06:42:30.344   +0.842s  no 3  lider=4  responde Ok -> no 1 [1-1]
06:42:30.344   +0.842s  no 2  lider=4  recebe Eleicao (de/sobre no 1) [1-1]
06:42:30.344   +0.842s  no 2  lider=4  responde Ok -> no 1 [1-1]
06:42:30.715   +1.213s  no 2  lider=4  recebe Ok (de/sobre no 3) [2-1]
06:42:30.715   +1.213s  no 2  lider=4  sem resposta (de/sobre no 4) [tempo-limite de 400 ms] [2-1]
06:42:30.715   +1.213s  no 2  lider=4  desiste e aguarda Coordenador [Ok de [3]] [2-1]
06:42:30.717   +1.215s  no 3  lider=4  sem resposta (de/sobre no 4) [tempo-limite de 400 ms] [3-1]
06:42:30.717   +1.215s  no 3  lider=3  VENCE: declara-se lider [nenhum maior respondeu Ok] [3-1]
06:42:30.719   +1.217s  no 1  lider=4  recebe Coordenador (de/sobre no 3) [3-1]
06:42:30.719   +1.217s  no 1  lider=3  passa a apontar o lider (de/sobre no 3) [via Coordenador; anterior=Some(4)] [1-1]
06:42:30.719   +1.217s  no 2  lider=4  recebe Coordenador (de/sobre no 3) [3-1]
06:42:30.719   +1.217s  no 2  lider=3  passa a apontar o lider (de/sobre no 3) [via Coordenador; anterior=Some(4)] [2-1]
06:42:30.719   +1.217s  no 3  lider=3  envia Coordenador -> no 1 [3-1]
06:42:30.719   +1.217s  no 3  lider=3  envia Coordenador -> no 2 [3-1]
06:42:30.743   +1.241s  no 1  lider=3  recebe Ok (de/sobre no 2) [1-1]
06:42:30.743   +1.241s  no 1  lider=3  recebe Ok (de/sobre no 3) [1-1]
06:42:30.743   +1.241s  no 1  lider=3  sem resposta (de/sobre no 4) [tempo-limite de 400 ms] [1-1]
06:42:31.118   +1.616s  no 3  lider=3  Coordenador nao entregue -> no 4 [tempo-limite de 400 ms] [3-1]
06:42:33.898   +4.396s  no 4  lider=-  processo iniciou [pares=[1, 2, 3] heartbeat_ms=250 leader_timeout_ms=900 ok_wait_ms=400 coord_wait_ms=1500]
06:42:34.167   +4.665s  no 4  lider=-  contesta lider menor (de/sobre no 3) [no 3 se apresenta como lider, mas 4 e maior e esta vivo]
06:42:34.168   +4.666s  no 4  lider=-  abre eleicao [motivo=contesta lideranca do no 3; pergunta aos maiores []] [4-1]
06:42:34.168   +4.666s  no 4  lider=4  VENCE: declara-se lider [nao ha nos maiores] [4-1]
06:42:34.169   +4.667s  no 3  lider=3  recebe Coordenador (de/sobre no 4) [4-1]
06:42:34.169   +4.667s  no 3  lider=4  passa a apontar o lider (de/sobre no 4) [via Coordenador; anterior=Some(3)]
06:42:34.169   +4.667s  no 1  lider=3  recebe Coordenador (de/sobre no 4) [4-1]
06:42:34.169   +4.667s  no 2  lider=3  recebe Coordenador (de/sobre no 4) [4-1]
06:42:34.169   +4.667s  no 1  lider=4  passa a apontar o lider (de/sobre no 4) [via Coordenador; anterior=Some(3)]
06:42:34.169   +4.667s  no 2  lider=4  passa a apontar o lider (de/sobre no 4) [via Coordenador; anterior=Some(3)]
06:42:34.169   +4.667s  no 4  lider=4  envia Coordenador -> no 3 [4-1]
06:42:34.169   +4.667s  no 4  lider=4  envia Coordenador -> no 2 [4-1]
06:42:34.169   +4.667s  no 4  lider=4  envia Coordenador -> no 1 [4-1]
```
