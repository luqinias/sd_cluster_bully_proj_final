# Tasks: Cluster com Eleição de Líder Bully

**Input**: Design documents from `specs/001-cluster-bully-election/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/

**Tests**: testes unitários da máquina de estados (`cargo test`) e scripts de integração contra o
cluster real (exigidos indiretamente pelo enunciado: demo e experimentos).

## Phase 1: Setup

- [ ] T001 Criar estrutura de pastas `nginx/`, `rust-app/src/`, `chaos/`, `scripts/`, `evidencias/`, `relatorio/` na raiz
- [ ] T002 [P] Criar `rust-app/Cargo.toml` (axum 0.7, tokio, serde, serde_json, reqwest 0.12 sem TLS, `rust-version = "1.88"`) e gerar `rust-app/Cargo.lock`
- [ ] T003 [P] Criar `.env.example` com HOST_PORT, NET_PREFIX e tempos (HEARTBEAT_MS=250, LEADER_TIMEOUT_MS=900, OK_WAIT_MS=400, COORD_WAIT_MS=1500)

## Phase 2: Foundational

- [ ] T004 Implementar leitura de `NODE_ID`, `PEERS` (`id=host:porta,...`), `PORT` e tempos em `rust-app/src/config.rs`, rejeitando PEERS contendo o próprio id
- [ ] T005 [P] Implementar tipos `Mensagem`, `RespostaOk` (serde) em `rust-app/src/mensagens.rs`
- [ ] T006 [P] Implementar registro estruturado (JSON por linha no stdout + anel de 1000 eventos) em `rust-app/src/registro.rs`
- [ ] T007 Criar `rust-app/Dockerfile` em duas etapas (`rust:1.88-slim-bookworm` → `debian:bookworm-slim`), usuário UID 10001, HEALTHCHECK via `bully-node --healthcheck`

## Phase 3: User Story 1 — Cluster sobe e elege líder (P1) 🎯 MVP

**Goal**: cluster saudável e todos apontando o nó 4.
**Independent Test**: `scripts/cluster.sh subir` + `scripts/testar.sh`.

- [ ] T008 [US1] Implementar `EstadoNo` e regras Bully (batimento, suspeita, eleição, Ok, Coordenador, contestação, reinício) em `rust-app/src/bully.rs` com testes unitários
- [ ] T009 [US1] Implementar servidor axum (`/health`, `/estado`, `/registro`, `/`, `/interno/*`), laço de supervisão de 50 ms, tratamento de SIGTERM e modos `--healthcheck`/`--estado` em `rust-app/src/main.rs`
- [ ] T010 [US1] Escrever `docker-compose.yml` (projeto `bully`, rede `bully_net` com IPs fixos, rust-1..4 com NODE_ID/PEERS, healthchecks, `depends_on: service_healthy`, `init: true`, nginx só em 127.0.0.1, chaos em profile `tools`)
- [ ] T011 [US1] Escrever `nginx/nginx.conf` comentado (upstream com `resolve`, `/no/1..4/`, bloqueio `/interno`, timeouts, log com upstream)
- [ ] T012 [P] [US1] Escrever `scripts/lib.sh` e `scripts/cluster.sh` (subir, status, derrubar N, recuperar N, logs, limpar)
- [ ] T013 [US1] Escrever `scripts/testar.sh` (round-robin, `/no/K/estado`, 403 em `/interno`, `compose ps`) salvando em `evidencias/etapa2-compose/` e `evidencias/etapa3-nginx/`

## Phase 4: User Story 2 — Demonstração da troca de líder (P1)

**Goal**: líder 4 → 3 → 4 com linha do tempo.
**Independent Test**: `scripts/demo.sh` gera `evidencias/demo/`.

- [ ] T014 [P] [US2] Escrever `scripts/timeline.py` (stdlib): lê logs JSON, ordena por `ts`, agrupa por eleição (quem perguntou, quem respondeu Ok, quem venceu), gera Markdown
- [ ] T015 [US2] Escrever `scripts/demo.sh` (líder inicial, `docker compose stop rust-4`, novo líder, `start rust-4`, líder de volta; mede tempos; salva estados, logs e timeline)

## Phase 5: User Story 3 — Experimentos de falha (P2)

**Goal**: ≥ 3 experimentos com previsão antes e veredito depois.
**Independent Test**: `scripts/experimento.sh todos` gera `evidencias/exp*/resultado.md` e a matriz.

- [ ] T016 [P] [US3] Criar `chaos/Dockerfile` (alpine:3.20 + iproute2) e `scripts/rede.sh` (isolar, reconectar com IP fixo, atrasar via netem, limpar)
- [ ] T017 [US3] Escrever `scripts/experimento.sh` com exp1 (queda do líder), exp2 (queda do líder e do 2º maior), exp3 (isolamento de nó → dois líderes), exp4 extra (atraso netem no líder → falsa suspeita); grava `previsao.txt` antes, mede convergência e gera `evidencias/MATRIZ_EXPERIMENTOS.md`

## Phase 6: User Story 4 — Documentação e relatório (P2)

- [ ] T018 [US4] Escrever `README.md` (pré-requisitos, subir, testar, demo, derrubar/recuperar, experimentos, limpar, rotas, estrutura, uso de IA, checklist)
- [ ] T019 [US4] Escrever `relatorio/relatorio.tex` (capa, sumário, etapas 1–8, conclusão, referências ABNT ≥ 4, anexos) com diagramas TikZ e compilar `relatorio/relatorio.pdf`
- [ ] T020 [US4] Salvar `evidencias/git-log.txt` com o histórico de commits

## Phase 7: Polish

- [ ] T021 Rodar ciclo completo do zero (limpar → subir → testar → demo → experimentos) e corrigir divergências
- [ ] T022 Revisar rastreabilidade (research.md §R10) e checklist da seção 10 do enunciado

## Dependencies

Setup → Foundational → US1 → US2 → US3 → US4 → Polish. US2 e US3 dependem do cluster da US1;
US4 depende das evidências de US1–US3.

## Parallel Opportunities

T002/T003; T005/T006; T012 em paralelo a T010/T011; T014 em paralelo a T015; T016 em paralelo à
escrita do README.

## Implementation Strategy

MVP = US1 (cluster saudável e líder único). Depois US2 (demo), US3 (experimentos) e por fim
documentação/relatório com evidências reais.
