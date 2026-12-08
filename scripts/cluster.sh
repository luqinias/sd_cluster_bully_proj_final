#!/usr/bin/env bash
# cluster.sh - opera o cluster Bully (Nginx + rust-1..rust-4).
#
# Uso:
#   scripts/cluster.sh subir            constroi as imagens e sobe tudo (espera ficar saudavel)
#   scripts/cluster.sh status           docker compose ps + lider que cada no conhece
#   scripts/cluster.sh lideres          so a tabela de lideres
#   scripts/cluster.sh derrubar <K>     para o no rust-K (docker compose stop = queda por parada)
#   scripts/cluster.sh matar <K>        mata o no rust-K com SIGKILL (queda abrupta)
#   scripts/cluster.sh recuperar <K>    religa o no rust-K e espera ficar saudavel
#   scripts/cluster.sh logs [K]         eventos do protocolo (JSON) de um no ou de todos
#   scripts/cluster.sh parar            desliga tudo, mantendo imagens (docker compose down)
#   scripts/cluster.sh limpar           remove conteineres, rede e imagens DO PROJETO
source "$(dirname "$0")/lib.sh"
uso() { awk 'NR==1{next} /^#/{sub(/^# ?/,""); print; next} {exit}' "$0"; }

valida_no() { [[ "${1:-}" =~ ^[1-4]$ ]] || die "informe o numero do no (1 a 4)"; }

case "${1:-ajuda}" in
  subir)
    docker info >/dev/null 2>&1 || die "o daemon do Docker nao responde."
    info "construindo e subindo (a primeira compilacao do Rust leva alguns minutos)..."
    dc up -d --build --wait || die "falha ao subir; veja: docker compose logs"
    esperar_lider 4 15000 $NOS >/dev/null && ok "cluster no ar; todos apontam o lider 4" \
      || aviso "o cluster subiu, mas ainda nao convergiu; rode: scripts/cluster.sh status"
    dc ps --format 'table {{.Service}}\t{{.Image}}\t{{.Status}}\t{{.Ports}}'
    echo; info "entrada: $BASE  (ex.: curl $BASE/estado ; curl $BASE/no/2/estado)" ;;
  status)
    exigir_cluster
    dc ps -a --format 'table {{.Service}}\t{{.Image}}\t{{.Status}}\t{{.Ports}}'
    echo; tabela_estados ;;
  lideres)
    exigir_cluster; tabela_estados ;;
  derrubar)
    exigir_cluster; valida_no "${2:-}"
    dc stop -t 3 "rust-$2" && ok "rust-$2 parado em $(agora_iso)" ;;
  matar)
    exigir_cluster; valida_no "${2:-}"
    dc kill -s SIGKILL "rust-$2" && ok "rust-$2 morto (SIGKILL) em $(agora_iso)" ;;
  recuperar)
    exigir_cluster; valida_no "${2:-}"
    scripts/rede.sh reconectar "$2" >/dev/null 2>&1 || true
    dc start "rust-$2" >/dev/null && dc up -d --wait "rust-$2" >/dev/null 2>&1
    ok "rust-$2 de volta em $(agora_iso)"; sleep 2; tabela_estados ;;
  logs)
    exigir_cluster
    if [ -n "${2:-}" ]; then valida_no "$2"; dc logs --no-color --no-log-prefix "rust-$2"
    else dc logs --no-color rust-1 rust-2 rust-3 rust-4; fi ;;
  parar)
    dc down --remove-orphans && ok "cluster desligado (imagens mantidas)" ;;
  limpar)
    scripts/rede.sh limpar-tudo >/dev/null 2>&1 || true
    dc --profile tools down --volumes --remove-orphans --rmi local
    docker image rm bully-node:1.0.0 bully-chaos:1.0.0 >/dev/null 2>&1 || true
    ok "conteineres, rede e imagens do projeto removidos (evidencias/ preservado)" ;;
  ajuda|-h|--help) uso ;;
  *) erro "acao desconhecida: $1"; uso; exit 2 ;;
esac
