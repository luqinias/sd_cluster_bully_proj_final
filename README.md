# Cluster Rust com Eleição Bully

Trabalho Final de **Sistemas Distribuídos (FEELT37802, UFU, 2026-2)**, Prof. Renato Carrijo.
Abordagem escolhida: **B, Eleição Bully**.

**Equipe:**

| Integrante | Papel | Contribuição principal |
|---|---|---|
| Alex dos Santos Burdelis | Infra | Compose, Dockerfile, Nginx |
| Gabriel Azevedo Santos | Aplicação | Nó Rust e protocolo Bully |
| José Lucas Lira (líder) | Testes e integração | Scripts, demonstração, experimentos |
| Luiza Mariel | Relatora | Relatório, evidências, referências |

Quatro nós Rust (`rust-1` … `rust-4`), cada um **em seu próprio contêiner**, mantêm um líder
vivo e conhecido por todos usando o algoritmo Bully. Eles trocam mensagens HTTP pela rede
interna do Docker Compose. Um **Nginx 1.27** é a única entrada.

- Relatório (PDF): [`relatorio/relatorio.pdf`](relatorio/relatorio.pdf)
- Evidências: [`evidencias/`](evidencias/) (matriz dos experimentos em
  [`evidencias/MATRIZ_EXPERIMENTOS.md`](evidencias/MATRIZ_EXPERIMENTOS.md))

```text
                         host: 127.0.0.1:8080 (única porta publicada)
                                       │
                               ┌───────▼────────┐
  curl ───────────────────────▶│ nginx 1.27     │  /estado, /registro ... → round-robin
                               │ (.10)          │  /no/K/...              → rust-K
                               └───┬───┬───┬───┬┘  /interno/*             → 403
                    rede bully_net │   │   │   │   (10.77.0.0/24)
                 ┌─────────────────┘   │   │   └─────────────────┐
           ┌─────▼────┐  ┌─────▼────┐  ┌▼─────────┐  ┌─────▼────┐
           │ rust-1   │◀▶│ rust-2   │◀▶│ rust-3   │◀▶│ rust-4   │  Batimento, Eleição,
           │ (.11)    │  │ (.12)    │  │ (.13)    │  │ (.14)    │  Ok, Coordenador (HTTP)
           └──────────┘  └──────────┘  └──────────┘  └──────────┘
```

## Pré-requisitos

- Linux ou WSL2 com **Docker Engine** e **Docker Compose v2** (usuário no grupo `docker`).
- `bash` e `curl`. O `python3` é opcional: sem ele, os scripts usam o contêiner
  `python:3.12-alpine` para montar a linha do tempo.
- Cerca de 2 GB livres. A primeira construção compila o Rust dentro do Docker e leva de 2 a 4 minutos.
- Porta `8080` livre em `127.0.0.1`. Para usar outra porta, rode `cp .env.example .env` e mude
  `HOST_PORT`.
- Opcional, só no experimento 4: suporte a `tc netem` no kernel. Funciona no WSL2 e no Ubuntu.
  Os outros experimentos não precisam dele.

## Comandos

Todos os scripts podem ser chamados de qualquer diretório e só agem sobre o projeto
Compose `bully`.

| Objetivo | Comando |
|---|---|
| **Subir** tudo (build + espera ficar saudável) | `scripts/cluster.sh subir` (equivale a `docker compose up --build -d --wait`) |
| Ver contêineres e o líder de cada nó | `scripts/cluster.sh status` |
| **Testar** a entrada e a arquitetura (Etapas 2 e 3) | `scripts/testar.sh` |
| **Demonstração** (Etapa 5): líder 4 → derruba → líder 3 → devolve → líder 4 | `scripts/demo.sh` |
| **Derrubar** um nó (parada, `docker stop`) | `scripts/cluster.sh derrubar 4` |
| Matar um nó abruptamente (SIGKILL) | `scripts/cluster.sh matar 4` |
| **Recuperar** um nó | `scripts/cluster.sh recuperar 4` |
| **Experimentos** de falha (Etapa 6) | `scripts/experimento.sh 1` … `5`, ou `scripts/experimento.sh todos` |
| Isolar / reconectar / atrasar um nó | `scripts/rede.sh isolar 1`, `scripts/rede.sh reconectar 1`, `scripts/rede.sh atrasar 4 1500`, `scripts/rede.sh normalizar 4` |
| Eventos do protocolo (JSON) | `scripts/cluster.sh logs` ou `scripts/cluster.sh logs 3` |
| Desligar (mantém imagens) | `scripts/cluster.sh parar` |
| **Limpar tudo** (contêineres, rede e imagens do projeto) | `scripts/cluster.sh limpar` |

Roteiro rápido de avaliação, de um clone limpo (cerca de 6 minutos):

```bash
scripts/cluster.sh subir          # Nginx + 4 nós saudáveis, líder 4
scripts/testar.sh                 # round-robin, /no/K/, bloqueio de /interno -> evidencias/etapa2*, etapa3*
scripts/demo.sh                   # 3 blocos: líder 4, 3, 4 -> evidencias/demo/
scripts/experimento.sh todos      # 5 experimentos -> evidencias/exp*/ e MATRIZ_EXPERIMENTOS.md
scripts/cluster.sh limpar
```

Consultas manuais pela entrada:

```bash
curl -s 127.0.0.1:8080/estado            # round-robin: cada chamada pode cair num nó diferente
curl -s 127.0.0.1:8080/no/2/estado       # sempre o nó 2
curl -s '127.0.0.1:8080/no/3/registro?limite=20'   # últimos eventos do protocolo no nó 3
```

Para mostrar a recuperação na mão:

```bash
scripts/cluster.sh derrubar 4 && sleep 3 && scripts/cluster.sh lideres   # todos apontam o 3
scripts/cluster.sh recuperar 4                                            # todos voltam ao 4
```

## Protocolo e rotas

| Método | Rota | Quem chama | Significado |
|---|---|---|---|
| GET | `/health` | Docker, Nginx, clientes | 200 enquanto o processo está vivo |
| GET | `/estado` | clientes | JSON com `id`, `lider`, `eleicao_em_curso`, `papel`, contadores e tempos |
| GET | `/registro?limite=N` | clientes | últimos N eventos do protocolo |
| POST | `/interno/batimento` | líder → todos | **Batimento** (heartbeat), a cada `HEARTBEAT_MS` |
| POST | `/interno/eleicao` | candidato → nós **maiores** | **Eleição**. A resposta `200 {"tipo":"ok"}` é o **Ok** |
| POST | `/interno/coordenador` | vencedor → todos | **Coordenador**: "sou o novo líder" |

As rotas `/interno/*` só respondem na rede interna. O Nginx devolve 403 para elas.
O contrato completo está no relatório (Etapa 4).

### Do exemplo da aula (`main.rs`) ao nó em contêiner

O `main.rs` das aulas 7 e 8 é um único programa com cinco threads. Nele, a "rede" são canais
`mpsc` na memória e a "queda" é um booleano compartilhado. O enunciado o define como *referência
de ideia* e desconta nós feitos como threads de um mesmo programa. Por isso, a lógica foi levada,
regra por regra, para processos separados que trocam HTTP:

| `main.rs` da aula | Neste projeto (`rust-app/src/bully.rs`) |
|---|---|
| `Kind::Heartbeat / Election / Ok / Coordinator` | Batimento, Eleição, Ok e Coordenador, como `POST /interno/...` (o Ok é a resposta HTTP 200 da Eleição) |
| `start_election`: envia `Election` só aos maiores | `iniciar_eleicao`: mesma regra, com envios paralelos |
| `tick`: batimento a cada 250 ms, suspeita após 900 ms, vitória sem Ok após 400 ms, reinício após 1500 ms | `tique` e `concluir_espera_ok`: mesmos valores, agora em variáveis de ambiente |
| `handle`: `Election` → responde `Ok` e abre a própria eleição | `receber_eleicao`: mesma regra |
| `handle`: `Coordinator` → adota o remetente | `receber_coordenador`: mesma regra (mais a contestação, se o remetente for menor) |
| Nó "volta" (`was_down`) e chama `start_election` | Contêiner religado abre eleição ao iniciar |
| `crashed[N]` (booleano compartilhado) | `docker stop`, `kill`, `network disconnect`, `tc netem` |
| Canais `mpsc` entre threads | HTTP na rede `bully_net`, pelo nome do serviço (`rust-K`) |
| Uma thread por nó, sem estado compartilhado além dos canais | Um processo por contêiner; estado local em `Arc<Mutex<EstadoNo>>` |
| `Log` compartilhado, ordenado no fim pelo relógio de Lamport | Log JSON por nó (`docker compose logs`), ordenado pelo horário do host em µs |

O que acrescentamos foi só o que a passagem para uma rede real exige: tratar falha de conexão e
tempo-limite de cada requisição, e a regra de contestação (item 7 abaixo), sem a qual dois líderes
não se resolvem depois de uma partição.

Regras implementadas (em [`rust-app/src/bully.rs`](rust-app/src/bully.rs)):

1. O líder envia batimento a todos.
2. Quem fica sem batimento por mais de `LEADER_TIMEOUT_MS` abre eleição.
3. Eleição vai só para os maiores. Se nenhum Ok chegar em `OK_WAIT_MS`, o nó se declara líder
   e envia Coordenador a todos.
4. Quem recebe Eleição de um nó menor responde Ok e abre a própria eleição.
5. Se o nó recebeu Ok, mas nenhum Coordenador chegou em `COORD_WAIT_MS`, ele reabre a eleição.
6. Um nó que volta abre eleição e, se for o maior, retoma a liderança.
7. Contestação: um nó maior que recebe Batimento ou Coordenador de um líder menor abre eleição.
   É isso que reúne o cluster depois de uma partição.

## Configuração (variáveis de ambiente)

| Variável | Padrão | Uso |
|---|---|---|
| `NODE_ID` | (obrigatória) | número do nó; o maior vence |
| `PEERS` | (obrigatória) | demais nós, `id=host:porta` separados por vírgula (ex.: `1=rust-1:8080,3=rust-3:8080`) |
| `HEARTBEAT_MS` | 250 | intervalo do batimento |
| `LEADER_TIMEOUT_MS` | 900 | silêncio que dispara a suspeita |
| `OK_WAIT_MS` | 400 | espera do Ok |
| `COORD_WAIT_MS` | 1500 | espera do Coordenador depois de um Ok |
| `STARTUP_DELAY_MS` | 500 | espera antes da primeira eleição |
| `HOST_PORT`, `NET_PREFIX` | 8080, 10.77.0 | porta do host e prefixo da rede (via `.env`) |

## Estrutura do repositório

```text
docker-compose.yml     Nginx + rust-1..4 (+ chaos sob demanda), rede bully_net, health checks
nginx/nginx.conf       entrada comentada: upstream round-robin, /no/K/, bloqueio de /interno, timeouts
rust-app/              nó Rust (axum + tokio + serde + reqwest); Dockerfile em duas etapas
  src/bully.rs         algoritmo Bully (máquina de estados pura, 12 testes unitários)
  src/main.rs          servidor HTTP, laço de supervisão, envio das mensagens
  src/config.rs        leitura de NODE_ID, PEERS e tempos
  src/registro.rs      log estruturado (JSON por linha) e /registro
chaos/Dockerfile       alpine + iproute2 para o tc netem (experimento 4)
scripts/               cluster.sh, testar.sh, demo.sh, experimento.sh, rede.sh, timeline.py, lib.sh
evidencias/            saídas geradas pelos scripts (ver abaixo)
relatorio/             relatorio.tex (fonte) e relatorio.pdf
```

## Evidências

| Pasta / arquivo | Gerado por | Conteúdo |
|---|---|---|
| `evidencias/etapa2-compose/` | `testar.sh` | `docker compose ps` saudável, imagens fixas, usuário sem privilégios, rede, portas |
| `evidencias/etapa3-nginx/` | `testar.sh` | round-robin, rotas por nó, bloqueio de `/interno`, log do Nginx |
| `evidencias/demo/` | `demo.sh` | três blocos (líder 4 → 3 → 4), logs JSON, `timeline.md`, `RESUMO.md` |
| `evidencias/exp1..exp5/` | `experimento.sh` | `previsao.md` (escrita antes), amostras, medições, logs, `timeline.md`, `resultado.md` |
| `evidencias/MATRIZ_EXPERIMENTOS.md` | `experimento.sh` | matriz: hipótese, procedimento, esperado, evidência, conclusão |
| `evidencias/git-log.txt` | `git log` | histórico de commits (Etapa 8) |

Rodar os scripts de novo sobrescreve as evidências com uma nova execução.

## Segurança do laboratório

- Só uma porta é publicada, e apenas em `127.0.0.1`. As rotas do protocolo não passam pelo Nginx.
- Tráfego leve: 4 batimentos/s por nó e amostragem de poucos pedidos por segundo.
- Nenhuma senha ou token no repositório.
- As falhas de rede só atingem a interface virtual dos contêineres do projeto.
- `limpar` remove apenas recursos do projeto `bully`.
- Os contêineres rodam com usuário sem privilégios (UID 10001). Só o contêiner `chaos`, que roda
  sob demanda, recebe `NET_ADMIN`.

## Metodologia e uso de IA

O desenvolvimento seguiu o **Spec Kit** (spec-driven development), nesta sequência:

1. constituição do projeto (princípios tirados do enunciado);
2. especificação, pesquisa, plano, contratos e tarefas;
3. implementação.

Esses artefatos de apoio ficaram fora do repositório: só o projeto em si é entregue.

**Declaração de uso de IA:** usamos agentes de IA (Claude Code, com os comandos do Spec Kit) como
apoio em todo o trabalho:

- análise do enunciado;
- especificação e planejamento;
- geração e revisão do código Rust, dos scripts, da configuração do Docker e do Nginx;
- execução dos experimentos no ambiente de desenvolvimento (WSL2 + Docker);
- redação do README e do relatório.

A equipe revisou e validou todo o conteúdo e é responsável por ele. Os resultados vêm de
execuções reais, registradas em `evidencias/`.

## Lista de verificação (seção 10 do enunciado)

- [x] Abordagem escolhida (B, Bully) e informada ao professor.
- [x] `docker compose up --build` sobe o Nginx e quatro nós, todos saudáveis (`evidencias/etapa2-compose/compose-ps.txt`).
- [x] `scripts/demo.sh` roda do início ao fim e gera arquivos em `evidencias/demo/`.
- [x] Cinco experimentos de falha (três exigidos e dois extras), com previsão escrita antes e comparação depois (`evidencias/MATRIZ_EXPERIMENTOS.md`).
- [x] Relatório com as oito etapas, referências em ABNT (doze) e README completo.
- [ ] Publicação no Teams pelo líder até 10/12/2026 (feita pela equipe).
