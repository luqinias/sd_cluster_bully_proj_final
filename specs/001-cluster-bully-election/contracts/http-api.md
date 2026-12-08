# Contrato HTTP do nó (porta interna 8080)

## Rotas públicas (acessíveis via Nginx)

| Método | Rota | Resposta |
|---|---|---|
| GET | `/health` | `200 ok` enquanto o processo está vivo |
| GET | `/estado` | JSON: `id`, `lider`, `eleicao_em_curso`, `papel`, `eleicao_atual`, `ms_desde_ultimo_batimento`, `uptime_ms`, `contadores`, `config` |
| GET | `/registro?limite=N` | JSON: últimos N eventos do protocolo (padrão 100, máx. 1000) |
| GET | `/` | texto com o id do nó e as rotas |

Exemplo de `/estado`:

```json
{"id":2,"lider":4,"eleicao_em_curso":false,"papel":"seguidor","eleicao_atual":null,
 "ms_desde_ultimo_batimento":112,"uptime_ms":53012,
 "contadores":{"batimentos_enviados":0,"batimentos_recebidos":210,"eleicoes_iniciadas":1,
   "eleicoes_recebidas":1,"oks_enviados":1,"oks_recebidos":2,"coordenadores_enviados":0,
   "coordenadores_recebidos":1,"vitorias":0},
 "config":{"heartbeat_ms":250,"leader_timeout_ms":900,"ok_wait_ms":400,"coord_wait_ms":1500,"pares":[1,3,4]}}
```

## Rotas internas (somente rede do Compose; bloqueadas no Nginx)

| Método | Rota | Corpo | Resposta | Mensagem Bully |
|---|---|---|---|---|
| POST | `/interno/batimento` | `{"de":4}` | `204` | Batimento (heartbeat) |
| POST | `/interno/eleicao` | `{"de":2,"eleicao":"2-1"}` | `200 {"tipo":"ok","de":3,"eleicao":"2-1"}` | Eleição → **Ok** na resposta |
| POST | `/interno/coordenador` | `{"de":4,"eleicao":"4-1"}` | `204` | Coordenador |

Requisição de Eleição a um nó menor que o receptor nunca acontece (só se pergunta aos maiores);
se ocorrer (configuração errada), o receptor responde `409`.

## Modo de linha de comando do binário

- `bully-node --healthcheck` → GET `127.0.0.1:8080/health`; código de saída 0/1 (HEALTHCHECK).
- `bully-node --estado` → imprime `/estado` local (usado quando o nó está isolado da rede).
