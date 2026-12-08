# Research — Cluster com Eleição Bully

## R1. Como representar o "Ok" do Bully sobre HTTP

- **Decision**: a mensagem Eleição é um `POST /interno/eleicao`; o Ok é a **resposta HTTP 200**
  dessa requisição (`{"tipo":"ok","de":N}`), com tempo-limite igual a `OK_WAIT_MS`.
- **Rationale**: semântica idêntica ao Bully (quem está vivo e é maior responde), menos estado
  para correlacionar, e o tempo-limite da requisição é exatamente a "espera do Ok".
- **Alternatives**: Ok como requisição separada (`POST /interno/ok`) — mais fiel ao exemplo com
  canais, porém exige correlacionar eleições e duplica tráfego, sem ganho conceitual.

## R2. Concorrência dentro do nó

- **Decision**: `Arc<Mutex<EstadoNo>>` (`std::sync::Mutex`), travado só em trechos curtos e
  **nunca** através de um `.await`. Decisões de envio são tomadas com a trava e os envios
  acontecem depois, em tarefas `tokio::spawn`.
- **Rationale**: elimina condições de corrida entre handlers HTTP concorrentes e o laço de
  supervisão; evita deadlock assíncrono.
- **Alternatives**: ator com canal `mpsc` (mais código); `tokio::sync::Mutex` (desnecessário sem
  trava através de await).

## R3. Detecção de falha e tempos padrão

- **Decision**: batimento 250 ms, tempo-limite 900 ms, espera do Ok 400 ms, espera do
  Coordenador 1500 ms (mesmos valores do `main.rs` da aula); laço de supervisão a cada 50 ms.
- **Rationale**: tempo-limite ≈ 3,6× o intervalo do batimento tolera perda de batimentos
  isolados (slide 59 da aula 7/8). Previsão: novo líder em ≈ 0,9 s + 0,4 s + atraso da rede.

## R4. Contestação e convergência após partição

- **Decision**: (a) Coordenador vindo de nó **menor** que o receptor → receptor abre eleição;
  (b) batimento vindo de líder **menor** que o receptor → receptor abre eleição; (c) batimento
  de nó maior que o líder conhecido → adota o maior.
- **Rationale**: garante que, curada a partição, o maior vivo volte a ser o único líder
  (propriedade "valentão"). Sem isso, dois líderes poderiam coexistir indefinidamente.

## R5. Isolamento e atraso de rede

- **Decision**: isolar = `docker network disconnect bully_net <contêiner>` (sempre disponível);
  reconectar com `--ip` fixo. Atraso = contêiner `chaos` (alpine + iproute2) anexado ao
  namespace de rede do nó com `NET_ADMIN`, aplicando `tc qdisc netem delay`.
- **Rationale**: desconexão não depende de módulos do kernel; netem foi testado no WSL2 deste
  ambiente (`qdisc netem ... delay 100ms` funcionou). O nó isolado é consultado por
  `docker compose exec rust-N bully-node --estado` (loopback continua funcionando).

## R6. Entrada (Nginx)

- **Decision**: `upstream nos { zone; server rust-K:8080 resolve; }` com `resolver 127.0.0.11`
  (Nginx 1.27.5 suporta `resolve` no open source) + IPs fixos; `location /no/K/` com
  `proxy_pass` para cada nó; `location ~ ^/(no/[0-9]+/)?interno/ { return 403; }`.
- **Rationale**: Nginx não falha ao iniciar se um nó estiver parado; rotas internas não vazam.

## R7. Encerramento do processo

- **Decision**: o binário trata SIGTERM/SIGINT (`tokio::signal`) e encerra imediatamente;
  `init: true` no Compose.
- **Rationale**: processo PID 1 ignora SIGTERM por padrão; sem tratamento, `docker stop` levaria
  10 s, distorcendo as medições.

## R8. Linha do tempo e medição

- **Decision**: cada nó emite uma linha JSON por evento com `ts` (ISO-8601, ms) e `eleicao`
  (id `N-seq`). `scripts/timeline.py` (stdlib) lê `docker compose logs`, ordena por `ts` e
  agrupa por eleição: quem perguntou, quem respondeu Ok, quem venceu. Usa `python3` do host ou,
  na falta, `python:3.12-alpine`.
- **Rationale**: todos os contêineres compartilham o relógio do host, então os horários são
  comparáveis (limitação discutida no relatório: em máquinas reais seria preciso relógio
  lógico/NTP).

## R9. Saída de estado sem ferramentas extras

- **Decision**: scripts usam apenas `bash`, `curl`, `docker` e `python3` (ou contêiner Python);
  nenhum `jq` obrigatório.

## R10. Matriz de rastreabilidade (enunciado → artefato)

| Item do enunciado | Artefato |
|---|---|
| Etapa 1: papéis, abordagem, garantias, riscos | Relatório §1 |
| Etapa 2: diagrama, compose, Dockerfile, `compose ps` | `docker-compose.yml`, `rust-app/Dockerfile`, `evidencias/etapa2-*`, relatório §2 |
| Etapa 3: nginx comentado, fluxo, round-robin e /no/N | `nginx/nginx.conf`, `scripts/testar.sh`, `evidencias/etapa3-*` |
| Etapa 4: código, rotas/mensagens, sequência, Mutex | `rust-app/`, `contracts/http-api.md`, relatório §4 |
| Etapa 5: demo.sh, evidências, linha do tempo | `scripts/demo.sh`, `evidencias/demo/` |
| Etapa 6: ≥3 experimentos com previsão e matriz | `scripts/experimento.sh`, `evidencias/exp*/`, `evidencias/MATRIZ_EXPERIMENTOS.md` |
| Etapa 7: análise FLP/CAP, SPOFs, tabela revista | Relatório §7 |
| Etapa 8: retrospectiva, IA, histórico de commits | Relatório §8, `evidencias/git-log.txt`, README |
| Seção 6: README com subir/testar/derrubar/recuperar/limpar | `README.md` |
| Seção 10: checklist | README "Lista de verificação" |
