# Experimento 5 - Isolamento do no de menor numero (no 1)

Fonte: `evidencias/exp5-isolamento-menor/logs-nos.jsonl` (13 eventos). Tempos relativos a 2026-12-08T06:44:25.556Z.

## 1. Blocos de lideranca

| # | Lider | Declarou-se em | Nos que passaram a apontar o lider (tempo) |
|---|---|---|---|
| 0 | **no 4** | antes da janela (lider inicial, todos o apontavam) | todos |
| 1 | **no 1** | 06:44:25.557 (+0.001s) | - |
| 2 | **no 4** | 06:44:32.188 (+6.632s) - readotado (sem nova eleicao) | no 1 (+6.632s) |

## 2. Eleicoes (quem perguntou, quem respondeu, quem venceu)

| Eleicao | Aberta por | Inicio | Motivo | Perguntou a | Ok de | Sem resposta | Desfecho | Duracao |
|---|---|---|---|---|---|---|---|---|
| 1-13 | no 1 | 06:44:25.556 (+0.000s) | suspeita de falha do lider 4 | 2, 3, 4 | - | 2 (falha de conexao (no parado ou isolado)); 3 (falha de conexao (no parado ou isolado)); 4 (falha de conexao (no parado ou isolado)) | **no 1 venceu** (nenhum maior respondeu Ok) | 1 ms |

## 3. Eventos em ordem de tempo

```text
06:44:25.556   +0.000s  no 1  lider=4  suspeita de falha do lider (silencio) (de/sobre no 4) [lider 4 em silencio por 917 ms]
06:44:25.556   +0.000s  no 1  lider=4  abre eleicao [motivo=suspeita de falha do lider 4; pergunta aos maiores [2, 3, 4]] [1-13]
06:44:25.556   +0.000s  no 1  lider=4  envia Eleicao -> no 2 [1-13]
06:44:25.556   +0.000s  no 1  lider=4  envia Eleicao -> no 3 [1-13]
06:44:25.556   +0.000s  no 1  lider=4  envia Eleicao -> no 4 [1-13]
06:44:25.557   +0.001s  no 1  lider=4  sem resposta (de/sobre no 2) [falha de conexao (no parado ou isolado)] [1-13]
06:44:25.557   +0.001s  no 1  lider=4  sem resposta (de/sobre no 3) [falha de conexao (no parado ou isolado)] [1-13]
06:44:25.557   +0.001s  no 1  lider=4  sem resposta (de/sobre no 4) [falha de conexao (no parado ou isolado)] [1-13]
06:44:25.557   +0.001s  no 1  lider=1  VENCE: declara-se lider [nenhum maior respondeu Ok] [1-13]
06:44:25.557   +0.001s  no 1  lider=1  Coordenador nao entregue -> no 2 [falha de conexao (no parado ou isolado)] [1-13]
06:44:25.558   +0.002s  no 1  lider=1  Coordenador nao entregue -> no 3 [falha de conexao (no parado ou isolado)] [1-13]
06:44:25.558   +0.002s  no 1  lider=1  Coordenador nao entregue -> no 4 [falha de conexao (no parado ou isolado)] [1-13]
06:44:32.188   +6.632s  no 1  lider=4  passa a apontar o lider (de/sobre no 4) [via Batimento; anterior=Some(1)]
```
