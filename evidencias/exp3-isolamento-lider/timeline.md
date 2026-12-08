# Experimento 3 - Isolamento do lider (particao de rede)

Fonte: `evidencias/exp3-isolamento-lider/logs-nos.jsonl` (43 eventos). Tempos relativos a 2026-12-08T06:43:36.784Z.

## 1. Blocos de lideranca

| # | Lider | Declarou-se em | Nos que passaram a apontar o lider (tempo) |
|---|---|---|---|
| 0 | **no 4** | antes da janela (lider inicial, todos o apontavam) | todos |
| 1 | **no 3** | 06:43:37.186 (+0.402s) | no 2 (+0.403s), no 1 (+0.403s) |
| 2 | **no 4** | 06:43:47.335 (+10.551s) | no 2 (+10.552s), no 1 (+10.552s), no 3 (+10.552s) |

## 2. Eleicoes (quem perguntou, quem respondeu, quem venceu)

| Eleicao | Aberta por | Inicio | Motivo | Perguntou a | Ok de | Sem resposta | Desfecho | Duracao |
|---|---|---|---|---|---|---|---|---|
| 3-2 | no 3 | 06:43:36.784 (+0.000s) | suspeita de falha do lider 4 | 4 | - | 4 (tempo-limite de 400 ms) | **no 3 venceu** (nenhum maior respondeu Ok) | 402 ms |
| 1-10 | no 1 | 06:43:36.795 (+0.011s) | suspeita de falha do lider 4 | 2, 3, 4 | 2, 3 | 4 (tempo-limite de 400 ms) | encerrada ao reconhecer o lider 3 | 392 ms |
| 2-10 | no 2 | 06:43:36.796 (+0.012s) | recebeu Eleicao do no 1 | 3, 4 | 3 | 4 (tempo-limite de 400 ms) | encerrada ao reconhecer o lider 3 | 391 ms |
| 4-3 | no 4 | 06:43:47.335 (+10.551s) | contesta lideranca do no 3 | (ninguem: e o maior) | - | - | **no 4 venceu** (nao ha nos maiores) | 0 ms |

## 3. Eventos em ordem de tempo

```text
06:43:36.784   +0.000s  no 3  lider=4  suspeita de falha do lider (silencio) (de/sobre no 4) [lider 4 em silencio por 907 ms]
06:43:36.784   +0.000s  no 3  lider=4  abre eleicao [motivo=suspeita de falha do lider 4; pergunta aos maiores [4]] [3-2]
06:43:36.784   +0.000s  no 3  lider=4  envia Eleicao -> no 4 [3-2]
06:43:36.795   +0.011s  no 1  lider=4  suspeita de falha do lider (silencio) (de/sobre no 4) [lider 4 em silencio por 917 ms]
06:43:36.795   +0.011s  no 1  lider=4  abre eleicao [motivo=suspeita de falha do lider 4; pergunta aos maiores [2, 3, 4]] [1-10]
06:43:36.795   +0.011s  no 1  lider=4  envia Eleicao -> no 2 [1-10]
06:43:36.795   +0.011s  no 1  lider=4  envia Eleicao -> no 3 [1-10]
06:43:36.795   +0.011s  no 1  lider=4  envia Eleicao -> no 4 [1-10]
06:43:36.796   +0.012s  no 3  lider=4  recebe Eleicao (de/sobre no 1) [1-10]
06:43:36.796   +0.012s  no 3  lider=4  responde Ok -> no 1 [1-10]
06:43:36.796   +0.012s  no 2  lider=4  recebe Eleicao (de/sobre no 1) [1-10]
06:43:36.796   +0.012s  no 2  lider=4  responde Ok -> no 1 [1-10]
06:43:36.796   +0.012s  no 2  lider=4  abre eleicao [motivo=recebeu Eleicao do no 1; pergunta aos maiores [3, 4]] [2-10]
06:43:36.796   +0.012s  no 2  lider=4  envia Eleicao -> no 3 [2-10]
06:43:36.796   +0.012s  no 2  lider=4  envia Eleicao -> no 4 [2-10]
06:43:36.796   +0.012s  no 3  lider=4  recebe Eleicao (de/sobre no 2) [2-10]
06:43:36.796   +0.012s  no 3  lider=4  responde Ok -> no 2 [2-10]
06:43:37.186   +0.402s  no 3  lider=4  sem resposta (de/sobre no 4) [tempo-limite de 400 ms] [3-2]
06:43:37.186   +0.402s  no 3  lider=3  VENCE: declara-se lider [nenhum maior respondeu Ok] [3-2]
06:43:37.187   +0.403s  no 2  lider=4  recebe Coordenador (de/sobre no 3) [3-2]
06:43:37.187   +0.403s  no 2  lider=3  passa a apontar o lider (de/sobre no 3) [via Coordenador; anterior=Some(4)] [2-10]
06:43:37.187   +0.403s  no 1  lider=4  recebe Coordenador (de/sobre no 3) [3-2]
06:43:37.187   +0.403s  no 1  lider=3  passa a apontar o lider (de/sobre no 3) [via Coordenador; anterior=Some(4)] [1-10]
06:43:37.187   +0.403s  no 3  lider=3  envia Coordenador -> no 2 [3-2]
06:43:37.187   +0.403s  no 3  lider=3  envia Coordenador -> no 1 [3-2]
06:43:37.196   +0.412s  no 1  lider=3  recebe Ok (de/sobre no 2) [1-10]
06:43:37.196   +0.412s  no 1  lider=3  recebe Ok (de/sobre no 3) [1-10]
06:43:37.196   +0.412s  no 1  lider=3  sem resposta (de/sobre no 4) [tempo-limite de 400 ms] [1-10]
06:43:37.196   +0.412s  no 2  lider=3  recebe Ok (de/sobre no 3) [2-10]
06:43:37.196   +0.412s  no 2  lider=3  sem resposta (de/sobre no 4) [tempo-limite de 400 ms] [2-10]
06:43:37.587   +0.803s  no 3  lider=3  Coordenador nao entregue -> no 4 [tempo-limite de 400 ms] [3-2]
06:43:47.335  +10.551s  no 4  lider=4  contesta lider menor (de/sobre no 3) [no 3 se apresenta como lider, mas 4 e maior e esta vivo]
06:43:47.335  +10.551s  no 4  lider=4  abre eleicao [motivo=contesta lideranca do no 3; pergunta aos maiores []] [4-3]
06:43:47.335  +10.551s  no 4  lider=4  VENCE: declara-se lider [nao ha nos maiores] [4-3]
06:43:47.336  +10.552s  no 2  lider=3  recebe Coordenador (de/sobre no 4) [4-3]
06:43:47.336  +10.552s  no 2  lider=4  passa a apontar o lider (de/sobre no 4) [via Coordenador; anterior=Some(3)]
06:43:47.336  +10.552s  no 3  lider=3  recebe Coordenador (de/sobre no 4) [4-3]
06:43:47.336  +10.552s  no 1  lider=3  recebe Coordenador (de/sobre no 4) [4-3]
06:43:47.336  +10.552s  no 1  lider=4  passa a apontar o lider (de/sobre no 4) [via Coordenador; anterior=Some(3)]
06:43:47.336  +10.552s  no 4  lider=4  envia Coordenador -> no 2 [4-3]
06:43:47.336  +10.552s  no 3  lider=4  passa a apontar o lider (de/sobre no 4) [via Coordenador; anterior=Some(3)]
06:43:47.336  +10.552s  no 4  lider=4  envia Coordenador -> no 1 [4-3]
06:43:47.336  +10.552s  no 4  lider=4  envia Coordenador -> no 3 [4-3]
```
