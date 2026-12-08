# Quickstart — validação ponta a ponta

Pré-requisitos: Docker Engine + Compose v2, bash, curl, python3 (opcional).

1. `scripts/cluster.sh subir` → todos `healthy` em `scripts/cluster.sh status`.
2. `scripts/testar.sh` → round-robin alterna ids 1..4; `/no/K/estado` sempre devolve id K;
   `/interno/eleicao` via Nginx devolve 403. Saída em `evidencias/etapa3-nginx/`.
3. `scripts/demo.sh` → blocos "líder 4", "líder 3", "líder 4" em `evidencias/demo/`, com
   `timeline.md` mostrando quem perguntou, quem respondeu e quem venceu.
4. `scripts/experimento.sh todos` → `evidencias/exp1..exp4/resultado.md` e
   `evidencias/MATRIZ_EXPERIMENTOS.md`.
5. `scripts/cluster.sh limpar` → nenhum contêiner/rede/imagem do projeto restante.

Contratos: [http-api.md](contracts/http-api.md), [nginx-routes.md](contracts/nginx-routes.md).
Modelo de dados: [data-model.md](data-model.md).
