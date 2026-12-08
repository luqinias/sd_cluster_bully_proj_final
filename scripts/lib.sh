#!/usr/bin/env bash
# lib.sh - funcoes comuns aos scripts (uso: source "$(dirname "$0")/lib.sh").
# Todos os scripts rodam a partir da raiz do projeto, qualquer que seja o diretorio de chamada,
# e so atuam sobre recursos do projeto Compose "bully".
set -o pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 1

if [ -t 1 ]; then R=$'\e[31m'; G=$'\e[32m'; Y=$'\e[33m'; C=$'\e[36m'; B=$'\e[1m'; N=$'\e[0m'; else R=; G=; Y=; C=; B=; N=; fi
info()  { echo "${C}[info]${N} $*"; }
ok()    { echo "${G}[ ok ]${N} $*"; }
aviso() { echo "${Y}[aviso]${N} $*" >&2; }
erro()  { echo "${R}[erro]${N} $*" >&2; }
die()   { erro "$*"; exit 1; }
titulo(){ echo; echo "${B}== $* ==${N}"; }

if [ -f .env ]; then set -a; . ./.env; set +a; fi
HOST_PORT="${HOST_PORT:-8080}"
NET_PREFIX="${NET_PREFIX:-10.77.0}"
BASE="http://127.0.0.1:${HOST_PORT}"
REDE="bully_net"
NOS="1 2 3 4"
export HOST_PORT NET_PREFIX

need() { command -v "$1" >/dev/null 2>&1 || die "'$1' nao encontrado. ${2:-}"; }
need docker "Instale o Docker Engine com o plugin Compose v2."
need curl "Instale o curl."

dc() { docker compose "$@"; }
cid() { docker compose ps -q "$1" 2>/dev/null | head -1; }          # id do conteiner em execucao
rodando() { [ -n "$(docker compose ps -q --status running "$1" 2>/dev/null)" ]; }
ip_do_no() { echo "${NET_PREFIX}.1$1"; }                             # rust-K -> .1K

agora_ms() { date +%s%3N; }
agora_iso() { date -u +%Y-%m-%dT%H:%M:%S.%3NZ; }

exigir_cluster() {
  docker info >/dev/null 2>&1 || die "o daemon do Docker nao responde (usuario no grupo 'docker'?)."
  [ -n "$(cid nginx)" ] || die "o cluster nao esta no ar. Rode: scripts/cluster.sh subir"
}

# Python: usa o do host; na falta, um conteiner python:3.12-alpine (versao fixa).
py() {
  if command -v python3 >/dev/null 2>&1; then python3 "$@"
  else docker run --rm -i -v "$ROOT:$ROOT" -w "$ROOT" python:3.12-alpine python3 "$@"; fi
}

# Estado JSON do no K. Primeiro pela rota do Nginx (/no/K/estado); se o no estiver fora da
# rede (isolado), pergunta de dentro do proprio conteiner (loopback continua funcionando).
estado_no() {
  local k="$1" j
  j="$(curl -s -m 0.5 "$BASE/no/$k/estado" 2>/dev/null)"
  if [[ "$j" == \{* ]]; then echo "$j"; return 0; fi
  if rodando "rust-$k"; then
    j="$(docker compose exec -T "rust-$k" /usr/local/bin/bully-node --estado 2>/dev/null)"
    [[ "$j" == \{* ]] && { echo "$j"; return 0; }
  fi
  return 1
}

# Extrai um campo simples do JSON compacto (numero, null, true/false ou "texto").
campo() { sed -n "s/.*\"$2\":\(\"[^\"]*\"\|[0-9a-z]*\).*/\1/p" <<<"$1" | tr -d '"' | head -1; }

# Linha legivel com o estado de cada no: "no=2 lider=4 papel=seguidor eleicao=false".
linha_estado() {
  local k="$1" j
  if j="$(estado_no "$k")"; then
    printf 'no=%s lider=%s papel=%s eleicao_em_curso=%s ms_desde_batimento=%s\n' \
      "$k" "$(campo "$j" lider)" "$(campo "$j" papel)" "$(campo "$j" eleicao_em_curso)" "$(campo "$j" ms_desde_ultimo_batimento)"
  else
    printf 'no=%s INDISPONIVEL (parado ou sem resposta)\n' "$k"
  fi
}

tabela_estados() { local k; for k in ${1:-$NOS}; do linha_estado "$k"; done; }

# Lider que o no K conhece (vazio se indisponivel).
lider_de() { local j; j="$(estado_no "$1")" || return 1; [ "$(campo "$j" eleicao_em_curso)" = "false" ] || { echo "?"; return 0; }; campo "$j" lider; }

# esperar_lider <lider esperado> <timeout_ms> <nos...>
# Espera ate que TODOS os nos listados apontem o lider esperado sem eleicao em curso.
# Imprime o tempo decorrido (ms) desde a chamada; retorna 1 em caso de timeout.
esperar_lider() {
  local esperado="$1" limite="$2"; shift 2
  local t0 t k l todos
  t0="$(agora_ms)"
  while :; do
    todos=1
    for k in "$@"; do
      l="$(curl -s -m 1 "$BASE/no/$k/estado" 2>/dev/null)"
      if [ "$(campo "$l" lider)" != "$esperado" ] || [ "$(campo "$l" eleicao_em_curso)" != "false" ]; then todos=0; break; fi
    done
    t="$(agora_ms)"
    if [ "$todos" = 1 ]; then echo $((t - t0)); return 0; fi
    if [ $((t - t0)) -gt "$limite" ]; then echo $((t - t0)); return 1; fi
    sleep 0.05
  done
}

# Coleta os logs JSON dos nos (desde um instante ISO) para um arquivo .jsonl.
coletar_logs() { # coletar_logs <desde_iso> <arquivo>
  docker compose logs --no-color --no-log-prefix --since "$1" rust-1 rust-2 rust-3 rust-4 2>/dev/null \
    | grep '^{' > "$2" || true
}

# Gera a linha do tempo Markdown a partir de um .jsonl.
linha_do_tempo() { # linha_do_tempo <arquivo.jsonl> <saida.md> [titulo] [lider inicial]
  py scripts/timeline.py "$1" --titulo "${3:-Linha do tempo das eleicoes}" ${4:+--lider-inicial "$4"} > "$2"
}

# Convergencia medida nos LOGS dos nos (mais precisa que a observada pelo cliente via Nginx).
conv_logs() { # conv_logs <arquivo.jsonl> <t_ms> <lider> [ate_ms]
  py scripts/timeline.py "$1" --convergencia "$2" "$3" ${4:+"$4"}
}

# Garante o cluster completo, saudavel e com o lider 4 (estado de partida dos experimentos).
garantir_cluster_base() {
  exigir_cluster
  scripts/rede.sh limpar-tudo >/dev/null 2>&1 || true
  local k
  for k in $NOS; do rodando "rust-$k" || dc start "rust-$k" >/dev/null 2>&1; done
  dc up -d --wait >/dev/null 2>&1 || true
  esperar_lider 4 15000 $NOS >/dev/null || die "o cluster nao convergiu para o lider 4"
  sleep 1
}
