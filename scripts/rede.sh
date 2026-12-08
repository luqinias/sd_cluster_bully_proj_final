#!/usr/bin/env bash
# rede.sh - falhas de REDE em um no (experimentos da Etapa 6). Seguro por construcao: atua apenas
# na rede bully_net e na interface virtual dos conteineres do projeto; nada muda no host.
#
# Uso:
#   scripts/rede.sh isolar <K>          desconecta rust-K da rede (no vivo, mas isolado: particao)
#   scripts/rede.sh reconectar <K>      reconecta rust-K com o mesmo IP e o mesmo nome
#   scripts/rede.sh atrasar <K> <ms>    atrasa toda a SAIDA de rust-K (tc netem delay)
#   scripts/rede.sh normalizar <K>      remove o atraso de rust-K
#   scripts/rede.sh status              mostra isolamentos e atrasos ativos
#   scripts/rede.sh limpar-tudo         reconecta todos e remove todos os atrasos
#
# Modelo e limite: o isolamento corta o no de TODOS os demais (inclusive do Nginx); o atraso
# atua so no trafego que SAI do no (as respostas e mensagens dele demoram). E uma simulacao em
# uma unica maquina, nao uma rede real com varios enlaces.
source "$(dirname "$0")/lib.sh"
uso() { awk 'NR==1{next} /^#/{sub(/^# ?/,""); print; next} {exit}' "$0"; }
valida_no() { [[ "${1:-}" =~ ^[1-4]$ ]] || die "informe o numero do no (1 a 4)"; }

conectado() { docker inspect -f '{{json .NetworkSettings.Networks}}' "$(cid "rust-$1")" 2>/dev/null | grep -q "\"$REDE\""; }

imagem_chaos() {
  docker image inspect bully-chaos:1.0.0 >/dev/null 2>&1 || dc --profile tools build chaos >/dev/null \
    || die "falha ao construir a imagem do chaos"
}
tc_no() { # tc_no <K> <args do tc...>
  local k="$1"; shift
  docker run --rm --cap-add NET_ADMIN --network "container:$(cid "rust-$k")" bully-chaos:1.0.0 "$@"
}

case "${1:-ajuda}" in
  isolar)
    exigir_cluster; valida_no "${2:-}"
    conectado "$2" || die "rust-$2 ja esta isolado"
    docker network disconnect "$REDE" "$(cid "rust-$2")" && ok "rust-$2 isolado da rede em $(agora_iso)" ;;
  reconectar)
    exigir_cluster; valida_no "${2:-}"
    if conectado "$2"; then info "rust-$2 ja esta conectado"; exit 0; fi
    docker network connect --ip "$(ip_do_no "$2")" --alias "rust-$2" "$REDE" "$(cid "rust-$2")" \
      && ok "rust-$2 reconectado ($(ip_do_no "$2")) em $(agora_iso)" ;;
  atrasar)
    exigir_cluster; valida_no "${2:-}"; [[ "${3:-}" =~ ^[0-9]+$ ]] || die "informe o atraso em ms"
    [ "$3" -le 10000 ] || die "atraso maximo: 10000 ms"
    imagem_chaos
    tc_no "$2" qdisc replace dev eth0 root netem delay "${3}ms" \
      && ok "saida de rust-$2 atrasada em ${3} ms desde $(agora_iso)" \
      || die "tc netem indisponivel neste kernel (modulo sch_netem). Use 'isolar' como alternativa." ;;
  normalizar)
    exigir_cluster; valida_no "${2:-}"; imagem_chaos
    tc_no "$2" qdisc del dev eth0 root 2>/dev/null; ok "atraso removido de rust-$2" ;;
  status)
    exigir_cluster
    for k in $NOS; do
      rodando "rust-$k" || { echo "rust-$k: parado"; continue; }
      if conectado "$k"; then r="conectado"; else r="ISOLADO"; fi
      q="$(docker image inspect bully-chaos:1.0.0 >/dev/null 2>&1 && tc_no "$k" qdisc show dev eth0 2>/dev/null | grep -o 'netem.*' || true)"
      echo "rust-$k: $r ${q:+| $q}"
    done ;;
  limpar-tudo)
    exigir_cluster
    for k in $NOS; do
      rodando "rust-$k" || continue
      conectado "$k" || docker network connect --ip "$(ip_do_no "$k")" --alias "rust-$k" "$REDE" "$(cid "rust-$k")"
      docker image inspect bully-chaos:1.0.0 >/dev/null 2>&1 && tc_no "$k" qdisc del dev eth0 root >/dev/null 2>&1
    done
    ok "rede normalizada" ;;
  ajuda|-h|--help) uso ;;
  *) erro "acao desconhecida: $1"; uso; exit 2 ;;
esac
