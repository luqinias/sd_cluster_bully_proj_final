# Implementation Plan: Cluster com Eleição de Líder Bully

**Branch**: `main` (feature `001-cluster-bully-election`) | **Date**: 2026-12-08 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/001-cluster-bully-election/spec.md`

## Summary

Quatro nós Rust idênticos (`rust-1`..`rust-4`), cada um em seu contêiner, executam o algoritmo
Bully trocando mensagens HTTP (`/interno/batimento`, `/interno/eleicao`, `/interno/coordenador`)
pela rede interna do Compose. Um Nginx 1.27 é a única entrada (127.0.0.1:8080), com round-robin
nas rotas gerais e rotas dedicadas `/no/N/`. Scripts bash sobem o cluster, rodam a demonstração e
os experimentos de falha (parada de contêiner, desconexão de rede, atraso `tc netem`), e um script
Python (biblioteca padrão) monta a linha do tempo das eleições a partir dos logs JSON dos nós.
O relatório é escrito em LaTeX e compilado para PDF.

## Technical Context

**Language/Version**: Rust (edição 2021, `rust-version = 1.88`), imagem de build `rust:1.88-slim-bookworm`

**Primary Dependencies**: axum 0.7, tokio 1, serde/serde_json 1, reqwest 0.12 (sem TLS)

**Storage**: N/A (estado em memória; reinício = estado zerado, como no modelo de falha por parada)

**Testing**: `cargo test` (testes unitários da máquina de estados), scripts de integração em
`scripts/` contra o cluster real (demo e experimentos)

**Target Platform**: Linux/WSL2 com Docker Engine ≥ 24 e Compose v2

**Project Type**: serviço web distribuído (cluster em contêineres) + scripts de operação

**Performance Goals**: convergência para novo líder ≤ 3 s após queda (tempos padrão)

**Constraints**: tráfego leve (batimentos a cada 250 ms; demo ≤ 10 req/s); apenas uma porta
publicada; imagens com versão fixa; usuário sem privilégios

**Scale/Scope**: 4 nós, 1 Nginx, contêiner auxiliar `chaos` sob demanda

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Princípio | Como o plano cumpre | Status |
|---|---|---|
| I. Fidelidade ao enunciado | Matriz de rastreabilidade em `research.md` §R10; rotas `/health` e `/estado` na 8080 | ✅ |
| II. Rust puro, algoritmo próprio | Só axum/tokio/serde/reqwest; Bully escrito em `rust-app/src/bully.rs`; 1 contêiner por nó; HTTP pelo nome do serviço; `Arc<Mutex<_>>` | ✅ |
| III. Arquitetura obrigatória | `nginx:1.27-alpine`, 4 nós, rede `bully_net`, healthchecks, `depends_on: service_healthy`, multi-stage, UID 10001 | ✅ |
| IV. Reprodutibilidade | `scripts/cluster.sh` (subir/status/derrubar/recuperar/limpar), `demo.sh`, `experimento.sh` | ✅ |
| V. Evidência | Logs JSON + `scripts/timeline.py`; previsão gravada antes de cada experimento | ✅ |
| Segurança | Porta só em 127.0.0.1; `/interno/*` bloqueado no Nginx; sem segredos; limpeza restrita ao projeto `bully` | ✅ |
| Honestidade conceitual | Experimento 3 provoca dois líderes; Etapa 7 discute FLP/CAP | ✅ |

Pós-desenho (Fase 1): nenhuma violação; tabela de complexidade vazia.

## Project Structure

### Documentation (this feature)

```text
specs/001-cluster-bully-election/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── http-api.md        # rotas públicas e internas do nó
│   └── nginx-routes.md    # rotas expostas pela entrada
└── tasks.md
```

### Source Code (repository root)

```text
docker-compose.yml          # nginx + rust-1..rust-4 + chaos (profile tools)
.env.example                # HOST_PORT, NET_PREFIX, tempos do algoritmo
nginx/nginx.conf            # upstream round-robin, /no/N/, bloqueio de /interno
rust-app/
├── Cargo.toml / Cargo.lock
├── Dockerfile              # build em duas etapas, usuário sem privilégios
└── src/
    ├── main.rs             # inicialização, rotas HTTP, laço de supervisão
    ├── config.rs           # leitura de NODE_ID, PEERS e tempos
    ├── bully.rs            # estado do nó e regras do algoritmo
    ├── mensagens.rs        # tipos das mensagens (serde)
    └── registro.rs         # log estruturado (JSON por linha + memória)
chaos/Dockerfile            # alpine + iproute2 (tc netem), sob demanda
scripts/
├── lib.sh                  # funções comuns
├── cluster.sh              # subir | status | derrubar N | recuperar N | logs | limpar
├── testar.sh               # testes da entrada (round-robin, /no/N, bloqueio)
├── demo.sh                 # demonstração da Etapa 5
├── experimento.sh          # experimentos 1..4 da Etapa 6
├── rede.sh                 # isolar/reconectar/atrasar nó
└── timeline.py             # linha do tempo das eleições a partir dos logs
evidencias/                 # saídas geradas pelos scripts
relatorio/relatorio.tex     # relatório (LaTeX) -> relatorio.pdf
```

**Structure Decision**: projeto único com um crate Rust (`rust-app/`) e infraestrutura na raiz,
seguindo os nomes de pasta exigidos na seção 6 do enunciado (`nginx/`, `rust-app/`, `scripts/`,
`evidencias/`).

## Complexity Tracking

Nenhuma violação a justificar.
