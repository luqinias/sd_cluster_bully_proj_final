# Experimento 4 - Atraso de rede no lider (tc netem 1500 ms) - falso positivo

Fonte: `evidencias/exp4-atraso-lider/logs-nos.jsonl` (68 eventos). Tempos relativos a 2026-12-08T06:44:00.865Z.

## 1. Blocos de lideranca

| # | Lider | Declarou-se em | Nos que passaram a apontar o lider (tempo) |
|---|---|---|---|
| 0 | **no 4** | antes da janela (lider inicial, todos o apontavam) | todos |
| 1 | **no 3** | 06:44:01.266 (+0.401s) | no 2 (+0.402s), no 1 (+0.402s) |
| 2 | **no 4** | 06:44:01.708 (+0.843s) - readotado (sem nova eleicao) | no 3 (+0.843s), no 1 (+0.843s), no 2 (+0.843s) |
| 3 | **no 3** | 06:44:03.016 (+2.151s) | no 2 (+2.151s), no 1 (+2.151s) |
| 4 | **no 4** | 06:44:10.958 (+10.093s) - readotado (sem nova eleicao) | no 3 (+10.093s), no 2 (+10.093s), no 1 (+10.093s) |

## 2. Eleicoes (quem perguntou, quem respondeu, quem venceu)

| Eleicao | Aberta por | Inicio | Motivo | Perguntou a | Ok de | Sem resposta | Desfecho | Duracao |
|---|---|---|---|---|---|---|---|---|
| 3-3 | no 3 | 06:44:00.865 (+0.000s) | suspeita de falha do lider 4 | 4 | - | 4 (tempo-limite de 400 ms) | **no 3 venceu** (nenhum maior respondeu Ok) | 401 ms |
| 1-11 | no 1 | 06:44:00.875 (+0.010s) | suspeita de falha do lider 4 | 2, 3, 4 | 2, 3 | 4 (tempo-limite de 400 ms) | encerrada ao reconhecer o lider 3 | 392 ms |
| 2-11 | no 2 | 06:44:00.876 (+0.011s) | recebeu Eleicao do no 1 | 3, 4 | 3 | 4 (tempo-limite de 400 ms) | encerrada ao reconhecer o lider 3 | 391 ms |
| 3-4 | no 3 | 06:44:02.614 (+1.749s) | suspeita de falha do lider 4 | 4 | - | 4 (tempo-limite de 400 ms) | **no 3 venceu** (nenhum maior respondeu Ok) | 402 ms |
| 1-12 | no 1 | 06:44:02.625 (+1.760s) | suspeita de falha do lider 4 | 2, 3, 4 | 2, 3 | 4 (tempo-limite de 400 ms) | encerrada ao reconhecer o lider 3 | 391 ms |
| 2-12 | no 2 | 06:44:02.625 (+1.760s) | recebeu Eleicao do no 1 | 3, 4 | 3 | 4 (tempo-limite de 400 ms) | encerrada ao reconhecer o lider 3 | 391 ms |

## 3. Eventos em ordem de tempo

```text
06:44:00.865   +0.000s  no 3  lider=4  suspeita de falha do lider (silencio) (de/sobre no 4) [lider 4 em silencio por 907 ms]
06:44:00.865   +0.000s  no 3  lider=4  abre eleicao [motivo=suspeita de falha do lider 4; pergunta aos maiores [4]] [3-3]
06:44:00.865   +0.000s  no 3  lider=4  envia Eleicao -> no 4 [3-3]
06:44:00.875   +0.010s  no 1  lider=4  suspeita de falha do lider (silencio) (de/sobre no 4) [lider 4 em silencio por 917 ms]
06:44:00.875   +0.010s  no 1  lider=4  abre eleicao [motivo=suspeita de falha do lider 4; pergunta aos maiores [2, 3, 4]] [1-11]
06:44:00.875   +0.010s  no 1  lider=4  envia Eleicao -> no 2 [1-11]
06:44:00.875   +0.010s  no 1  lider=4  envia Eleicao -> no 3 [1-11]
06:44:00.875   +0.010s  no 1  lider=4  envia Eleicao -> no 4 [1-11]
06:44:00.876   +0.011s  no 3  lider=4  recebe Eleicao (de/sobre no 1) [1-11]
06:44:00.876   +0.011s  no 3  lider=4  responde Ok -> no 1 [1-11]
06:44:00.876   +0.011s  no 2  lider=4  recebe Eleicao (de/sobre no 1) [1-11]
06:44:00.876   +0.011s  no 2  lider=4  responde Ok -> no 1 [1-11]
06:44:00.876   +0.011s  no 2  lider=4  abre eleicao [motivo=recebeu Eleicao do no 1; pergunta aos maiores [3, 4]] [2-11]
06:44:00.876   +0.011s  no 2  lider=4  envia Eleicao -> no 3 [2-11]
06:44:00.876   +0.011s  no 2  lider=4  envia Eleicao -> no 4 [2-11]
06:44:00.877   +0.012s  no 3  lider=4  recebe Eleicao (de/sobre no 2) [2-11]
06:44:00.877   +0.012s  no 3  lider=4  responde Ok -> no 2 [2-11]
06:44:01.266   +0.401s  no 3  lider=4  sem resposta (de/sobre no 4) [tempo-limite de 400 ms] [3-3]
06:44:01.266   +0.401s  no 3  lider=3  VENCE: declara-se lider [nenhum maior respondeu Ok] [3-3]
06:44:01.267   +0.402s  no 2  lider=4  recebe Coordenador (de/sobre no 3) [3-3]
06:44:01.267   +0.402s  no 1  lider=4  recebe Coordenador (de/sobre no 3) [3-3]
06:44:01.267   +0.402s  no 2  lider=3  passa a apontar o lider (de/sobre no 3) [via Coordenador; anterior=Some(4)] [2-11]
06:44:01.267   +0.402s  no 1  lider=3  passa a apontar o lider (de/sobre no 3) [via Coordenador; anterior=Some(4)] [1-11]
06:44:01.267   +0.402s  no 3  lider=3  envia Coordenador -> no 2 [3-3]
06:44:01.268   +0.403s  no 3  lider=3  envia Coordenador -> no 1 [3-3]
06:44:01.277   +0.412s  no 1  lider=3  recebe Ok (de/sobre no 2) [1-11]
06:44:01.277   +0.412s  no 1  lider=3  recebe Ok (de/sobre no 3) [1-11]
06:44:01.277   +0.412s  no 1  lider=3  sem resposta (de/sobre no 4) [tempo-limite de 400 ms] [1-11]
06:44:01.277   +0.412s  no 2  lider=3  recebe Ok (de/sobre no 3) [2-11]
06:44:01.277   +0.412s  no 2  lider=3  sem resposta (de/sobre no 4) [tempo-limite de 400 ms] [2-11]
06:44:01.666   +0.801s  no 3  lider=3  Coordenador nao entregue -> no 4 [tempo-limite de 400 ms] [3-3]
06:44:01.708   +0.843s  no 3  lider=4  passa a apontar o lider (de/sobre no 4) [via Batimento; anterior=Some(3)]
06:44:01.708   +0.843s  no 1  lider=4  passa a apontar o lider (de/sobre no 4) [via Batimento; anterior=Some(3)]
06:44:01.708   +0.843s  no 2  lider=4  passa a apontar o lider (de/sobre no 4) [via Batimento; anterior=Some(3)]
06:44:02.614   +1.749s  no 3  lider=4  suspeita de falha do lider (silencio) (de/sobre no 4) [lider 4 em silencio por 906 ms]
06:44:02.614   +1.749s  no 3  lider=4  abre eleicao [motivo=suspeita de falha do lider 4; pergunta aos maiores [4]] [3-4]
06:44:02.614   +1.749s  no 3  lider=4  envia Eleicao -> no 4 [3-4]
06:44:02.625   +1.760s  no 1  lider=4  suspeita de falha do lider (silencio) (de/sobre no 4) [lider 4 em silencio por 916 ms]
06:44:02.625   +1.760s  no 1  lider=4  abre eleicao [motivo=suspeita de falha do lider 4; pergunta aos maiores [2, 3, 4]] [1-12]
06:44:02.625   +1.760s  no 1  lider=4  envia Eleicao -> no 2 [1-12]
06:44:02.625   +1.760s  no 1  lider=4  envia Eleicao -> no 3 [1-12]
06:44:02.625   +1.760s  no 1  lider=4  envia Eleicao -> no 4 [1-12]
06:44:02.625   +1.760s  no 3  lider=4  recebe Eleicao (de/sobre no 1) [1-12]
06:44:02.625   +1.760s  no 2  lider=4  recebe Eleicao (de/sobre no 1) [1-12]
06:44:02.625   +1.760s  no 3  lider=4  responde Ok -> no 1 [1-12]
06:44:02.625   +1.760s  no 2  lider=4  responde Ok -> no 1 [1-12]
06:44:02.625   +1.760s  no 2  lider=4  abre eleicao [motivo=recebeu Eleicao do no 1; pergunta aos maiores [3, 4]] [2-12]
06:44:02.625   +1.760s  no 2  lider=4  envia Eleicao -> no 3 [2-12]
06:44:02.625   +1.760s  no 2  lider=4  envia Eleicao -> no 4 [2-12]
06:44:02.625   +1.760s  no 3  lider=4  recebe Eleicao (de/sobre no 2) [2-12]
06:44:02.625   +1.760s  no 3  lider=4  responde Ok -> no 2 [2-12]
06:44:03.016   +2.151s  no 3  lider=4  sem resposta (de/sobre no 4) [tempo-limite de 400 ms] [3-4]
06:44:03.016   +2.151s  no 3  lider=3  VENCE: declara-se lider [nenhum maior respondeu Ok] [3-4]
06:44:03.016   +2.151s  no 2  lider=4  recebe Coordenador (de/sobre no 3) [3-4]
06:44:03.016   +2.151s  no 1  lider=4  recebe Coordenador (de/sobre no 3) [3-4]
06:44:03.016   +2.151s  no 2  lider=3  passa a apontar o lider (de/sobre no 3) [via Coordenador; anterior=Some(4)] [2-12]
06:44:03.016   +2.151s  no 1  lider=3  passa a apontar o lider (de/sobre no 3) [via Coordenador; anterior=Some(4)] [1-12]
06:44:03.016   +2.151s  no 3  lider=3  envia Coordenador -> no 2 [3-4]
06:44:03.016   +2.151s  no 3  lider=3  envia Coordenador -> no 1 [3-4]
06:44:03.025   +2.160s  no 2  lider=3  recebe Ok (de/sobre no 3) [2-12]
06:44:03.025   +2.160s  no 2  lider=3  sem resposta (de/sobre no 4) [tempo-limite de 400 ms] [2-12]
06:44:03.027   +2.162s  no 1  lider=3  recebe Ok (de/sobre no 2) [1-12]
06:44:03.027   +2.162s  no 1  lider=3  recebe Ok (de/sobre no 3) [1-12]
06:44:03.027   +2.162s  no 1  lider=3  sem resposta (de/sobre no 4) [tempo-limite de 400 ms] [1-12]
06:44:03.417   +2.552s  no 3  lider=3  Coordenador nao entregue -> no 4 [tempo-limite de 400 ms] [3-4]
06:44:10.958  +10.093s  no 3  lider=4  passa a apontar o lider (de/sobre no 4) [via Batimento; anterior=Some(3)]
06:44:10.958  +10.093s  no 2  lider=4  passa a apontar o lider (de/sobre no 4) [via Batimento; anterior=Some(3)]
06:44:10.958  +10.093s  no 1  lider=4  passa a apontar o lider (de/sobre no 4) [via Batimento; anterior=Some(3)]
```
