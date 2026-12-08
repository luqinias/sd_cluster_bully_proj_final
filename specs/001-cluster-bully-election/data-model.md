# Data Model — Cluster com Eleição Bully

## EstadoNo (em memória, protegido por Mutex)

| Campo | Tipo | Descrição |
|---|---|---|
| `id` | u32 | número do nó (prioridade; maior vence) |
| `pares` | mapa id → endereço | demais nós (de `PEERS`) |
| `lider` | Option<u32> | líder conhecido |
| `papel` | enum | `lider`, `seguidor`, `candidato` |
| `em_eleicao` | bool | há eleição em curso neste nó |
| `eleicao_atual` | Option<String> | id `"<id>-<seq>"` da eleição em curso |
| `recebeu_ok` | bool | algum maior respondeu Ok na eleição atual |
| `inicio_espera` | Instant | início da espera pelo Coordenador |
| `ultimo_batimento` | Instant | último batimento do líder recebido |
| `seq_eleicao` | u64 | contador de eleições abertas por este nó |
| `contadores` | struct | mensagens enviadas/recebidas por tipo, eleições, vitórias |

### Transições de papel

```text
            início / suspeita (sem batimento > LEADER_TIMEOUT_MS)
 seguidor ─────────────────────────────────────────────▶ candidato
 candidato ── nenhum Ok em OK_WAIT_MS ───────────────────▶ lider (envia Coordenador)
 candidato ── recebeu Ok ── Coordenador chega ─────────────▶ seguidor
 candidato ── recebeu Ok ── nada em COORD_WAIT_MS ──────────▶ candidato (reinicia)
 lider ── Coordenador/batimento de nó MAIOR ─────────────────▶ seguidor
 lider/seguidor ── Eleição de nó menor ── responde Ok ───────▶ candidato
 qualquer ── Coordenador/batimento de líder MENOR que eu ──▶ candidato (contesta)
```

## Mensagem (corpo JSON das rotas internas)

| Campo | Tipo | Uso |
|---|---|---|
| `de` | u32 | remetente |
| `eleicao` | string opcional | id da eleição (Eleição/Ok/Coordenador) |

Tipos: **Batimento** (líder → todos), **Eleição** (candidato → maiores), **Ok** (resposta
HTTP à Eleição), **Coordenador** (vencedor → todos).

## EventoRegistro (log JSON por linha e `/registro`)

| Campo | Exemplo |
|---|---|
| `ts` | `2026-12-08T12:00:00.123Z` |
| `no` | `2` |
| `evento` | `suspeita`, `eleicao_inicio`, `eleicao_enviada`, `eleicao_recebida`, `ok_enviado`, `ok_recebido`, `sem_resposta`, `vitoria`, `coordenador_enviado`, `coordenador_recebido`, `lider_adotado`, `contestacao`, `reinicio_eleicao`, `inicio`, `encerramento` |
| `de` / `para` | contraparte, quando houver |
| `eleicao` | `2-3` |
| `lider` | líder conhecido após o evento |
| `detalhe` | texto livre curto |

Batimentos não são registrados individualmente (volume); apenas contados.

## Experimento (arquivo `evidencias/expN-*/resultado.md`)

hipótese ("Se…, então…, porque…"), procedimento, resultado esperado, observado (tempos),
evidências (arquivos), conclusão (confere/diverge).
