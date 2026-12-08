#!/usr/bin/env bash
# testar.sh - testes da arquitetura e da entrada (Etapas 2 e 3). Gera evidencias em:
#   evidencias/etapa2-compose/   docker compose ps, imagens, usuario dos processos, rede
#   evidencias/etapa3-nginx/     round-robin, rotas por no, bloqueio de /interno, log do Nginx
# Sai com codigo 0 somente se todas as verificacoes passarem.
source "$(dirname "$0")/lib.sh"
exigir_cluster

E2="evidencias/etapa2-compose"; E3="evidencias/etapa3-nginx"
mkdir -p "$E2" "$E3"
FALHAS=0
verifica() { # verifica <descricao> <comando...>
  local d="$1"; shift
  if "$@"; then ok "$d"; echo "PASSOU  $d" >> "$E3/verificacoes.txt"
  else erro "$d"; echo "FALHOU  $d" >> "$E3/verificacoes.txt"; FALHAS=$((FALHAS + 1)); fi
}
: > "$E3/verificacoes.txt"

titulo "Etapa 2 - conteineres"
{
  echo "# $(agora_iso)  docker compose ps"
  dc ps --format 'table {{.Service}}\t{{.Image}}\t{{.Status}}\t{{.Ports}}'
} | tee "$E2/compose-ps.txt"
{
  echo "# imagens usadas (versoes fixas)"; dc config --images | sort
  echo; echo "# usuario efetivo do processo em cada no (esperado: bully, uid 10001)"
  for k in $NOS; do printf 'rust-%s: ' "$k"; docker compose exec -T "rust-$k" sh -c 'id' 2>/dev/null || echo '?'; done
  echo; echo "# rede interna e enderecos"
  docker network inspect "$REDE" -f '{{range .Containers}}{{.Name}} {{.IPv4Address}}{{"\n"}}{{end}}' | sort
  echo; echo "# portas publicadas no host (esperado: somente 127.0.0.1:${HOST_PORT} -> nginx:80)"
  docker ps --filter "label=com.docker.compose.project=bully" --format '{{.Names}}\t{{.Ports}}'
  echo; echo "# health check de cada conteiner"
  for s in nginx rust-1 rust-2 rust-3 rust-4; do printf '%s: ' "$s"; docker inspect -f '{{.State.Health.Status}}' "$(cid "$s")"; done
} | tee "$E2/imagens-usuarios-rede.txt"

titulo "Etapa 3 - round-robin na rota geral (/estado, 8 chamadas)"
: > "$E3/round-robin.txt"
for i in $(seq 1 8); do
  r="$(curl -s -D - "$BASE/estado")"
  id="$(campo "$r" id)"; up="$(grep -i '^x-upstream' <<<"$r" | tr -d '\r' | cut -d' ' -f2)"
  echo "chamada $i: GET /estado -> atendida pelo no $id (upstream $up), lider=$(campo "$r" lider)" | tee -a "$E3/round-robin.txt"
done
distintos="$(grep -o 'pelo no [0-9]' "$E3/round-robin.txt" | sort -u | wc -l)"
verifica "rota geral alterna entre os 4 nos (distintos: $distintos)" test "$distintos" -eq 4

titulo "Etapa 3 - rotas por no (/no/K/estado, 3 chamadas cada)"
: > "$E3/rotas-por-no.txt"
for k in $NOS; do
  certos=0
  for i in 1 2 3; do
    id="$(campo "$(curl -s "$BASE/no/$k/estado")" id)"
    echo "GET /no/$k/estado (chamada $i) -> id=$id" >> "$E3/rotas-por-no.txt"
    [ "$id" = "$k" ] && certos=$((certos + 1))
  done
  verifica "/no/$k/ chega sempre ao no $k (3/3)" test "$certos" -eq 3
done
cat "$E3/rotas-por-no.txt"

titulo "Etapa 3 - rotas internas bloqueadas na entrada"
: > "$E3/bloqueio-interno.txt"
for rota in /interno/eleicao /interno/coordenador /no/2/interno/batimento; do
  c="$(curl -s -o /dev/null -w '%{http_code}' -X POST -H 'content-type: application/json' -d '{"de":9}' "$BASE$rota")"
  echo "POST $rota -> HTTP $c" | tee -a "$E3/bloqueio-interno.txt"
  verifica "POST $rota bloqueado (403)" test "$c" = 403
done

titulo "Etapa 3 - saude e contrato minimo"
{
  echo "GET /health -> $(curl -s -o /dev/null -w '%{http_code}' "$BASE/health")"
  echo "GET /no/1/health -> $(curl -s -o /dev/null -w '%{http_code}' "$BASE/no/1/health")"
  echo "GET /nginx-health -> $(curl -s "$BASE/nginx-health")"
  echo; echo "GET /no/3/estado (corpo completo):"; curl -s "$BASE/no/3/estado"; echo
} | tee "$E3/contrato.txt"
verifica "GET /health responde 200" test "$(curl -s -o /dev/null -w '%{http_code}' "$BASE/health")" = 200
verifica "/estado traz lider e eleicao_em_curso" grep -q '"eleicao_em_curso"' "$E3/contrato.txt"

dc logs --no-color --no-log-prefix --tail 30 nginx > "$E3/nginx-access-log.txt" 2>&1

echo
if [ "$FALHAS" -eq 0 ]; then ok "todas as verificacoes passaram (evidencias em $E2 e $E3)"
else erro "$FALHAS verificacao(oes) falharam"; exit 1; fi
