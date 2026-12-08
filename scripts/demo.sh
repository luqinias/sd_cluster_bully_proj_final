#!/usr/bin/env bash
# demo.sh - demonstracao da Etapa 5 (abordagem B, Eleicao Bully), sem intervencao manual:
#   bloco 1: sobe o cluster (se preciso) e mostra o lider inicial (no 4)
#   bloco 2: derruba o lider (docker compose stop) e mostra o novo lider (no 3)
#   bloco 3: devolve o antigo lider e mostra que ele retoma a lideranca (no 4)
# Saidas em evidencias/demo/: um arquivo por bloco, logs JSON dos nos, linha do tempo e resumo.
source "$(dirname "$0")/lib.sh"
OUT="evidencias/demo"
mkdir -p "$OUT"

if [ -z "$(cid nginx)" ]; then
  info "cluster fora do ar: subindo..."
  scripts/cluster.sh subir || die "nao foi possivel subir o cluster"
fi
garantir_cluster_base
T0_ISO="$(agora_iso)"
sleep 0.5

# ---------------------------------------------------------------- bloco 1
titulo "Bloco 1 - lider inicial"
{
  echo "# Bloco 1 - lider inicial ($(agora_iso))"
  echo "\$ docker compose ps"; dc ps --format 'table {{.Service}}\t{{.Status}}'
  echo; echo "\$ estado de cada no (GET /no/K/estado)"; tabela_estados
} | tee "$OUT/01-lider-inicial.txt"
L1="$(lider_de 1)"
[ "$L1" = 4 ] || die "lider inicial inesperado: $L1"
ok "lider inicial: no $L1 (todos concordam)"

# ---------------------------------------------------------------- bloco 2
titulo "Bloco 2 - derrubando o lider (rust-$L1)"
TS="$(agora_ms)"
dc stop -t 3 "rust-$L1" >/dev/null 2>&1
TP="$(agora_ms)"
VIVOS="$(for k in $NOS; do [ "$k" != "$L1" ] && printf '%s ' "$k"; done)"
# shellcheck disable=SC2086
DT2="$(esperar_lider 3 10000 $VIVOS)" || die "os nos vivos nao convergiram para o lider 3"
DT2_TOTAL=$(( $(agora_ms) - TS ))
{
  echo "# Bloco 2 - lider derrubado ($(agora_iso))"
  echo "\$ docker compose stop rust-$L1   (levou $((TP - TS)) ms)"
  echo "convergencia: todos os vivos ($VIVOS) apontam o no 3 em $DT2 ms apos a parada concluir"
  echo "(tempo total desde o comando de parada: $DT2_TOTAL ms)"
  echo; echo "\$ estado de cada no"; tabela_estados
} | tee "$OUT/02-novo-lider.txt"
ok "novo lider: no 3 em $DT2 ms"
sleep 2

# ---------------------------------------------------------------- bloco 3
titulo "Bloco 3 - devolvendo o antigo lider (rust-$L1)"
TS="$(agora_ms)"
dc start "rust-$L1" >/dev/null 2>&1
TP="$(agora_ms)"
# shellcheck disable=SC2086
DT3="$(esperar_lider 4 15000 $NOS)" || die "o cluster nao voltou ao lider 4"
DT3_TOTAL=$(( $(agora_ms) - TS ))
{
  echo "# Bloco 3 - antigo lider de volta ($(agora_iso))"
  echo "\$ docker compose start rust-$L1   (levou $((TP - TS)) ms)"
  echo "convergencia: todos os 4 nos apontam o no 4 em $DT3 ms apos o start"
  echo "(tempo total desde o comando de start: $DT3_TOTAL ms; inclui a subida do processo e STARTUP_DELAY_MS=500)"
  echo; echo "\$ estado de cada no"; tabela_estados
} | tee "$OUT/03-lider-de-volta.txt"
ok "lider de volta: no 4 em $DT3 ms"
sleep 1

# ---------------------------------------------------------------- linha do tempo
titulo "Linha do tempo (a partir dos logs JSON dos nos)"
coletar_logs "$T0_ISO" "$OUT/logs-nos.jsonl"
linha_do_tempo "$OUT/logs-nos.jsonl" "$OUT/timeline.md" "Demonstracao - linha do tempo das eleicoes" "$L1"
sed -n '/## 1/,/## 3/p' "$OUT/timeline.md" | head -n -1

cat > "$OUT/RESUMO.md" <<EOF
# Demonstracao (scripts/demo.sh) - $(agora_iso)

| Bloco | Acao | Lider observado | Tempo de convergencia | Evidencia |
|---|---|---|---|---|
| 1 | cluster no ar | no 4 | - | \`01-lider-inicial.txt\` |
| 2 | \`docker compose stop rust-4\` | no 3 | $DT2 ms apos a parada ($DT2_TOTAL ms desde o comando) | \`02-novo-lider.txt\` |
| 3 | \`docker compose start rust-4\` | no 4 | $DT3 ms apos o start | \`03-lider-de-volta.txt\` |

Linha do tempo completa (quem perguntou, quem respondeu, quem venceu): \`timeline.md\`.
Logs brutos dos nos (uma linha JSON por evento): \`logs-nos.jsonl\`.
Tempos configurados: batimento ${HEARTBEAT_MS:-250} ms, tempo-limite ${LEADER_TIMEOUT_MS:-900} ms,
espera do Ok ${OK_WAIT_MS:-400} ms, espera do Coordenador ${COORD_WAIT_MS:-1500} ms.
EOF
echo; ok "demonstracao concluida: evidencias em $OUT/ (veja RESUMO.md e timeline.md)"
