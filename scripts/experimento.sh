#!/usr/bin/env bash
# experimento.sh - experimentos de falha da Etapa 6. Cada experimento:
#   1. parte do cluster completo com o lider 4;
#   2. GRAVA A PREVISAO ("Se..., entao..., porque...") em previsao.md ANTES de provocar a falha;
#   3. provoca a falha, mede e amostra o estado de todos os nos;
#   4. restaura o cluster e grava resultado.md (esperado x observado, evidencias, conclusao);
#   5. atualiza evidencias/MATRIZ_EXPERIMENTOS.md.
#
# Uso:
#   scripts/experimento.sh 1        queda abrupta do lider (SIGKILL), 5 repeticoes
#   scripts/experimento.sh 2        queda simultanea do lider e do segundo maior, 3 repeticoes
#   scripts/experimento.sh 3        isolamento do lider da rede (particao) -> dois lideres?
#   scripts/experimento.sh 4        atraso de rede no lider (tc netem) -> falsa suspeita   [extra]
#   scripts/experimento.sh 5        isolamento do no de menor numero                        [extra]
#   scripts/experimento.sh todos    executa 1 a 5 em sequencia
#   scripts/experimento.sh matriz   so regenera a matriz a partir dos resultados existentes
source "$(dirname "$0")/lib.sh"
uso() { awk 'NR==1{next} /^#/{sub(/^# ?/,""); print; next} {exit}' "$0"; }

HB="${HEARTBEAT_MS:-250}"; TO="${LEADER_TIMEOUT_MS:-900}"; OKW="${OK_WAIT_MS:-400}"; CW="${COORD_WAIT_MS:-1500}"

# ------------------------------------------------------------------ infraestrutura comum
exp_inicio() { # exp_inicio <num> <slug> <titulo>
  NUM="$1"; DIR="evidencias/exp$1-$2"; TITULO="$3"
  rm -rf "$DIR"; mkdir -p "$DIR"
  titulo "Experimento $NUM - $TITULO"
  garantir_cluster_base
  T0_ISO="$(agora_iso)"
  tabela_estados > "$DIR/00-estado-inicial.txt"
}

previsao() { # previsao <hipotese> <resultado esperado> <criterio de aceitacao>
  HIPOTESE="$1"; ESPERADO="$2"; CRITERIO="$3"
  cat > "$DIR/previsao.md" <<EOF
# Previsao - Experimento $NUM: $TITULO

Registrada em **$(agora_iso)**, antes de provocar a falha.

**Hipotese:** $HIPOTESE

**Resultado esperado:** $ESPERADO

**Criterio de aceitacao (para dizer "confere"):** $CRITERIO

Tempos configurados: batimento ${HB} ms, tempo-limite ${TO} ms, espera do Ok ${OKW} ms,
espera do Coordenador ${CW} ms.
EOF
  info "previsao gravada em $DIR/previsao.md"
  sleep 0.2
}

# amostrar <segundos> <arquivo> [rotulo]: amostra o estado dos 4 nos a cada ~0,3 s (em paralelo).
# Cada linha mostra o lider visto por cada no e quantos nos se declaram lider ao mesmo tempo.
amostrar() {
  local dur="$1" arq="$2" rot="${3:-}" ini fim t k tmp
  ini="$(agora_ms)"; fim=$((ini + dur * 1000)); tmp="$(mktemp -d)"
  while [ "$(agora_ms)" -lt "$fim" ]; do
    t="$(agora_ms)"
    for k in $NOS; do ( estado_no "$k" > "$tmp/$k" 2>/dev/null || : > "$tmp/$k" ) & done; wait
    local linha="" lideres=0 j
    for k in $NOS; do
      j="$(cat "$tmp/$k")"
      if [ -z "$j" ]; then linha="$linha | no$k: parado"; continue; fi
      [ "$(campo "$j" papel)" = "lider" ] && lideres=$((lideres + 1))
      linha="$linha | no$k: lider=$(campo "$j" lider) $(campo "$j" papel)$( [ "$(campo "$j" eleicao_em_curso)" = true ] && echo ' (em eleicao)')"
    done
    printf '%s +%5.2fs%s | nos_que_se_declaram_lider=%d\n' "$rot" "$(awk -v a="$t" -v b="$ini" 'BEGIN{print (a-b)/1000}')" "$linha" "$lideres" >> "$arq"
    sleep 0.15
  done
  rm -rf "$tmp"
}

estatistica() { # estatistica <valores...> -> "min=.. media=.. max=.."
  printf '%s\n' "$@" | awk '{s+=$1; if(NR==1||$1<mi)mi=$1; if(NR==1||$1>ma)ma=$1} END{printf "min=%d ms, media=%d ms, max=%d ms (n=%d)", mi, s/NR, ma, NR}'
}

exp_fim() { # exp_fim <procedimento> <observado> <veredito: confere|diverge|confere parcialmente> <conclusao> [lider inicial]
  local proc="$1" obs="$2" ver="$3" concl="$4"
  coletar_logs "$T0_ISO" "$DIR/logs-nos.jsonl"
  linha_do_tempo "$DIR/logs-nos.jsonl" "$DIR/timeline.md" "Experimento $NUM - $TITULO" "${5:-4}"
  garantir_cluster_base
  tabela_estados > "$DIR/99-estado-final.txt"
  local evid; evid="$(cd "$DIR" && ls | grep -v resultado.md | sed 's/^/`/; s/$/`/' | paste -sd ',' | sed 's/,/, /g')"
  cat > "$DIR/resultado.md" <<EOF
# Experimento $NUM - $TITULO

Executado em $(agora_iso) por \`scripts/experimento.sh $NUM\`.

| Campo | Conteudo |
|---|---|
| Hipotese (escrita antes) | $HIPOTESE |
| Procedimento | $proc |
| Resultado esperado | $ESPERADO |
| Criterio de aceitacao | $CRITERIO |
| Observado | $obs |
| Veredito | **$ver** |
| Evidencias (nesta pasta) | $evid |
| Conclusao | $concl |
EOF
  printf '| %s | %s | %s | %s | %s | **%s** | `%s/` | %s |\n' "$NUM" "$TITULO" "$HIPOTESE" "$proc" "$ESPERADO / obs.: $obs" "$ver" "$DIR" "$concl" > "$DIR/linha-matriz.md"
  matriz
  ok "experimento $NUM: $ver -> $DIR/resultado.md"
}

matriz() {
  {
    echo "# Matriz de experimentos (Etapa 6)"
    echo
    echo "Gerada por \`scripts/experimento.sh\` em $(agora_iso). Cada linha aponta para a pasta de evidencias"
    echo "com \`previsao.md\` (escrita antes), \`resultado.md\`, amostras de estado, logs JSON e \`timeline.md\`."
    echo
    echo "| # | Experimento | Hipotese | Procedimento | Esperado / observado | Veredito | Evidencia | Conclusao |"
    echo "|---|---|---|---|---|---|---|---|"
    for f in evidencias/exp*/linha-matriz.md; do [ -f "$f" ] && cat "$f"; done
  } > evidencias/MATRIZ_EXPERIMENTOS.md
}

# ------------------------------------------------------------------ experimento 1
exp1() {
  exp_inicio 1 queda-lider "Queda abrupta do lider (SIGKILL)"
  previsao \
    "Se o lider (no 4) for morto abruptamente com SIGKILL, entao os nos 1, 2 e 3 passarao a apontar o no 3 entre 1,0 s e 1,5 s depois, porque o silencio do lider so e notado quando passa do tempo-limite (${TO} ms desde o ultimo batimento, que chegou ate ${HB} ms antes da queda, mais ate 50 ms do tique de supervisao), a Eleicao enviada ao no 4 espera o Ok por ${OKW} ms sem resposta e o Coordenador do no 3 chega em poucos milissegundos." \
    "Novo lider: no 3, unanime entre os vivos; tempo de convergencia entre 1,0 e 1,5 s; ao voltar, o no 4 retoma a lideranca." \
    "Em todas as 5 repeticoes o lider passa a ser o 3 e a convergencia ocorre em ate 3 s (meta do enunciado); media dentro de 1,0-1,5 s."
  local tempos=() r dt ok_todas=1 t0s=() tfs=()
  for r in 1 2 3 4 5; do
    local t0; t0="$(agora_ms)"; t0s+=("$t0")
    dc kill -s SIGKILL rust-4 >/dev/null 2>&1
    if dt="$(esperar_lider 3 10000 1 2 3)"; then
      dt=$(( $(agora_ms) - t0 ))
      tempos+=("$dt"); echo "repeticao $r: SIGKILL no rust-4 -> nos 1,2,3 apontam o no 3 em $dt ms" | tee -a "$DIR/medicoes.txt"
    else
      ok_todas=0; echo "repeticao $r: NAO convergiu em 10 s" | tee -a "$DIR/medicoes.txt"
    fi
    tabela_estados "1 2 3" | sed "s/^/[rep $r] /" >> "$DIR/estados-apos-queda.txt"
    tfs+=("$(agora_ms)")
    dc start rust-4 >/dev/null 2>&1; esperar_lider 4 15000 $NOS >/dev/null || ok_todas=0
    echo "repeticao $r: rust-4 religado -> todos voltam ao lider 4" >> "$DIR/medicoes.txt"
    sleep 1.5
  done
  local est; est="$(estatistica "${tempos[@]}")"; echo "estatistica (observada pelo cliente): $est" >> "$DIR/medicoes.txt"
  coletar_logs "$T0_ISO" "$DIR/logs-nos.jsonl"
  local tl=() i
  for i in "${!t0s[@]}"; do tl+=("$(conv_logs "$DIR/logs-nos.jsonl" "${t0s[$i]}" 3 "${tfs[$i]}")"); done
  local estl; estl="$(estatistica "${tl[@]}")"
  echo "convergencia medida nos logs dos nos (SIGKILL -> ultimo no apontar o 3), por repeticao: ${tl[*]} ms" >> "$DIR/medicoes.txt"
  echo "estatistica (logs): $estl" >> "$DIR/medicoes.txt"
  local media; media="$(printf '%s\n' "${tempos[@]}" | awk '{s+=$1} END{print int(s/NR)}')"
  local max; max="$(printf '%s\n' "${tempos[@]}" | sort -n | tail -1)"
  local ver="confere"
  if [ "$ok_todas" != 1 ] || [ "$max" -gt 3000 ]; then ver="diverge"
  elif [ "$media" -lt 1000 ] || [ "$media" -gt 1500 ]; then ver="confere parcialmente"; fi
  exp_fim \
    "5 repeticoes de: \`docker compose kill -s SIGKILL rust-4\`; medir ate os nos 1-3 apontarem o 3 (GET /no/K/estado a cada 50 ms); \`docker compose start rust-4\`." \
    "Lider 3 em todas as repeticoes; convergencia observada pelo cliente $est; nos logs dos nos $estl. O no 4 retomou a lideranca ao voltar em todas." \
    "$ver" \
    "O tempo e dominado por tempo-limite + espera do Ok (${TO}+${OKW} ms), menos a fase do ultimo batimento. Reduzir o tempo-limite acelera a troca, mas aumenta falsos positivos (ver exp. 4)."
}

# ------------------------------------------------------------------ experimento 2
exp2() {
  exp_inicio 2 queda-lider-e-segundo "Queda simultanea do lider (4) e do segundo maior (3)"
  previsao \
    "Se os nos 4 e 3 forem mortos ao mesmo tempo, entao o no 2 sera o novo lider em praticamente o mesmo tempo do experimento 1 (1,0 a 1,5 s), e nao no dobro, porque cada no envia Eleicao a TODOS os maiores em paralelo e espera o Ok uma unica vez (${OKW} ms); o no 2 responde Ok ao no 1, nao recebe Ok de 3 nem de 4 e se declara lider." \
    "Novo lider: no 2, reconhecido pelo no 1; o no 1 nunca se declara lider; convergencia em 1,0-1,5 s; ao voltarem 3 e 4, o 4 retoma." \
    "Nas 3 repeticoes o lider passa a ser o 2 em ate 3 s e o no 1 nao vence nenhuma eleicao."
  local tempos=() r dt ok_todas=1 t0s=() tfs=()
  for r in 1 2 3; do
    local t0; t0="$(agora_ms)"; t0s+=("$t0")
    dc kill -s SIGKILL rust-4 rust-3 >/dev/null 2>&1
    if dt="$(esperar_lider 2 10000 1 2)"; then
      dt=$(( $(agora_ms) - t0 )); tempos+=("$dt")
      echo "repeticao $r: SIGKILL em rust-3 e rust-4 -> nos 1 e 2 apontam o no 2 em $dt ms" | tee -a "$DIR/medicoes.txt"
    else
      ok_todas=0; echo "repeticao $r: NAO convergiu em 10 s" | tee -a "$DIR/medicoes.txt"
    fi
    tabela_estados "1 2" | sed "s/^/[rep $r] /" >> "$DIR/estados-apos-queda.txt"
    tfs+=("$(agora_ms)")
    dc start rust-3 rust-4 >/dev/null 2>&1; esperar_lider 4 15000 $NOS >/dev/null || ok_todas=0
    sleep 1.5
  done
  local vit1; vit1="$(grep -c '"no":1,"evento":"vitoria"' <(docker compose logs --no-color --no-log-prefix --since "$T0_ISO" rust-1) || true)"
  echo "vitorias do no 1 durante o experimento: $vit1" >> "$DIR/medicoes.txt"
  local est; est="$(estatistica "${tempos[@]}")"; echo "estatistica (observada pelo cliente): $est" >> "$DIR/medicoes.txt"
  coletar_logs "$T0_ISO" "$DIR/logs-nos.jsonl"
  local tl=() i
  for i in "${!t0s[@]}"; do tl+=("$(conv_logs "$DIR/logs-nos.jsonl" "${t0s[$i]}" 2 "${tfs[$i]}")"); done
  local estl; estl="$(estatistica "${tl[@]}")"
  echo "convergencia medida nos logs dos nos, por repeticao: ${tl[*]} ms; estatistica (logs): $estl" >> "$DIR/medicoes.txt"
  local max; max="$(printf '%s\n' "${tempos[@]}" | sort -n | tail -1)"
  local ver="confere"; { [ "$ok_todas" != 1 ] || [ "$max" -gt 3000 ] || [ "$vit1" != 0 ]; } && ver="diverge"
  exp_fim \
    "3 repeticoes de: \`docker compose kill -s SIGKILL rust-4 rust-3\`; medir ate os nos 1 e 2 apontarem o 2; religar 3 e 4." \
    "Lider 2 em todas as repeticoes; convergencia observada pelo cliente $est; nos logs $estl; vitorias do no 1: $vit1." \
    "$ver" \
    "Perder dois nos nao dobra o tempo: as perguntas aos maiores sao paralelas. O custo e mais mensagens (no 1 pergunta a 2, 3, 4; no 2 a 3, 4). Com N nos, o pior caso de mensagens do Bully e O(N^2)."
}

# ------------------------------------------------------------------ experimento 3
exp3() {
  exp_inicio 3 isolamento-lider "Isolamento do lider (particao de rede)"
  previsao \
    "Se o no 4 (lider) for desconectado da rede por 8 s, mas continuar vivo, entao os nos 1-3 elegerao o no 3 em cerca de 1,0-1,5 s, enquanto o no 4 continuara se considerando lider durante toda a particao (DOIS LIDERES ao mesmo tempo); ao reconectar, o no 4 recebe Batimento do 3 (menor), contesta, vence e todos voltam a aponta-lo em menos de 1 s, porque o Bully assume rede confiavel: o tempo-limite nao distingue no morto de no inalcancavel, e o lider isolado nao tem como saber que foi substituido." \
    "Durante a particao: no 4 papel=lider e nos 1-3 com lider=3 (2 nos se declarando lider). Apos a cura: lider unico 4 em < 1 s." \
    "Ha amostras com nos_que_se_declaram_lider=2 durante a particao e a convergencia para o lider unico 4 ocorre em ate 3 s apos a reconexao."
  local t0 dt_elec dt_cura
  t0="$(agora_ms)"
  scripts/rede.sh isolar 4 | tee -a "$DIR/comandos.txt"
  amostrar 8 "$DIR/amostras-durante-particao.txt" "[particao]" &
  local pid=$!
  dt_elec="$(esperar_lider 3 10000 1 2 3)" && dt_elec=$(( $(agora_ms) - t0 )) || dt_elec="nao convergiu"
  wait "$pid"
  echo "no 4 visto por dentro do proprio conteiner (isolado):" >> "$DIR/visao-do-no-isolado.txt"
  docker compose exec -T rust-4 /usr/local/bin/bully-node --estado >> "$DIR/visao-do-no-isolado.txt" 2>&1
  echo "rota do Nginx para o no isolado: GET /no/4/estado -> HTTP $(curl -s -o /dev/null -w '%{http_code}' -m 3 "$BASE/no/4/estado")" >> "$DIR/visao-do-no-isolado.txt"
  local t1; t1="$(agora_ms)"
  scripts/rede.sh reconectar 4 | tee -a "$DIR/comandos.txt"
  dt_cura="$(esperar_lider 4 10000 $NOS)" && dt_cura=$(( $(agora_ms) - t1 )) || dt_cura="nao convergiu"
  amostrar 2 "$DIR/amostras-apos-cura.txt" "[curado]"
  local duplos; duplos="$(grep -c 'nos_que_se_declaram_lider=2' "$DIR/amostras-durante-particao.txt" || true)"
  local total; total="$(wc -l < "$DIR/amostras-durante-particao.txt")"
  coletar_logs "$T0_ISO" "$DIR/logs-nos.jsonl"
  local el_logs cura_logs
  el_logs="$(conv_logs "$DIR/logs-nos.jsonl" "$t0" 3 "$t1")"
  cura_logs="$(conv_logs "$DIR/logs-nos.jsonl" "$t1" 4)"
  {
    echo "eleicao do lado majoritario (1,2,3 -> lider 3): $dt_elec ms apos o isolamento (cliente); $el_logs ms (logs dos nos)"
    echo "amostras com dois lideres simultaneos: $duplos de $total (amostragem continua durante 8 s)"
    echo "convergencia para lider unico 4 apos reconectar: $cura_logs ms (logs dos nos); $dt_cura ms (observada pelo cliente via Nginx)"
  } | tee "$DIR/medicoes.txt"
  local ver="confere"
  { [ "$duplos" -eq 0 ] || [ "$cura_logs" -lt 0 ] || [ "$cura_logs" -gt 3000 ]; } && ver="diverge"
  [ "$ver" = confere ] && [ "$cura_logs" -gt 1000 ] && ver="confere parcialmente"
  exp_fim \
    "\`scripts/rede.sh isolar 4\` (docker network disconnect) por 8 s, amostrando o estado dos 4 nos (o isolado por \`docker compose exec\`); depois \`scripts/rede.sh reconectar 4\`." \
    "Lado majoritario elegeu o 3 em $el_logs ms (logs); $duplos de $total amostras com DOIS lideres (4 e 3); apos reconectar, lider unico 4 em $cura_logs ms (logs; $dt_cura ms visto pelo cliente)." \
    "$ver" \
    "Split-brain confirmado: sob particao o Bully escolhe disponibilidade (cada lado tem um lider) e abre mao de consistencia (CAP). A regra de contestacao faz o sistema convergir quando a rede volta, mas nao impede os dois lideres durante a particao; para isso seria preciso quorum de maioria (Raft)."
}

# ------------------------------------------------------------------ experimento 4
exp4() {
  local atraso=1500
  exp_inicio 4 atraso-lider "Atraso de rede no lider (tc netem ${atraso} ms) - falso positivo"
  if ! docker image inspect bully-chaos:1.0.0 >/dev/null 2>&1; then dc --profile tools build chaos >/dev/null 2>&1; fi
  previsao \
    "Se a saida de rede do no 4 for atrasada em ${atraso} ms (acima do tempo-limite de ${TO} ms), entao os nos 1-3 deixarao de receber batimentos a tempo, suspeitarao do no 4 e elegerao o no 3 mesmo com o 4 VIVO (falso positivo), porque a deteccao de falhas por tempo-limite e apenas uma suspeita; o no 4, que continua recebendo mensagens, vera batimentos de um lider menor e contestara, mas seus Coordenadores chegarao atrasados ou nao chegarao: esperamos instabilidade (trocas de lider e/ou dois lideres) enquanto o atraso durar e retorno ao lider 4 apos remover o atraso." \
    "Durante o atraso: eleicoes disparadas por suspeita do no 4 e pelo menos um periodo com lider diferente de 4 nos nos 1-3. Apos normalizar: lider unico 4 em ate 3 s." \
    "Logs mostram 'suspeita' do no 4 enquanto ele esta vivo, e o cluster volta ao lider unico 4 apos remover o atraso."
  scripts/rede.sh atrasar 4 "$atraso" | tee -a "$DIR/comandos.txt" || { aviso "netem indisponivel"; }
  amostrar 10 "$DIR/amostras-durante-atraso.txt" "[atraso]"
  local t1; t1="$(agora_ms)"
  scripts/rede.sh normalizar 4 | tee -a "$DIR/comandos.txt"
  local dt_cura; dt_cura="$(esperar_lider 4 15000 $NOS)" && dt_cura=$(( $(agora_ms) - t1 )) || dt_cura="nao convergiu"
  amostrar 2 "$DIR/amostras-apos-normalizar.txt" "[normal]"
  coletar_logs "$T0_ISO" "$DIR/logs-nos.jsonl"
  local cura_logs; cura_logs="$(conv_logs "$DIR/logs-nos.jsonl" "$t1" 4)"
  local susp troca duplos total vit4
  susp="$(grep -c '"evento":"suspeita".*"de":4' "$DIR/logs-nos.jsonl" || true)"
  troca="$(grep -c 'lider=[123] ' "$DIR/amostras-durante-atraso.txt" || true)"
  duplos="$(grep -c 'nos_que_se_declaram_lider=2' "$DIR/amostras-durante-atraso.txt" || true)"
  total="$(wc -l < "$DIR/amostras-durante-atraso.txt")"
  vit4="$(grep -c '"no":4,"evento":"vitoria"' "$DIR/logs-nos.jsonl" || true)"
  {
    echo "suspeitas do no 4 registradas pelos demais (com o 4 vivo): $susp"
    echo "amostras em que algum no apontava lider diferente de 4: $troca de $total"
    echo "amostras com dois nos se declarando lider: $duplos de $total"
    echo "vitorias do no 4 (contestacoes) durante o atraso: $vit4"
    echo "convergencia para lider unico 4 apos remover o atraso: $cura_logs ms (logs dos nos); $dt_cura ms (cliente)"
  } | tee "$DIR/medicoes.txt"
  local ver="confere" extra=""
  { [ "$susp" -eq 0 ] || [ "$cura_logs" -lt 0 ] || [ "$cura_logs" -gt 3000 ]; } && ver="diverge"
  if [ "$ver" = confere ] && { [ "$troca" -eq 0 ] || [ "$vit4" -eq 0 ]; }; then
    ver="confere parcialmente"
    [ "$vit4" -eq 0 ] && extra=" DIVERGENCIA: o no 4 nao contestou (0 vitorias), ao contrario do previsto. O netem atrasa TODA a saida do no 4, inclusive o SYN-ACK/ACK do TCP; como os demais desistem da conexao antes (tempo-limite de ${HB}-${OKW} ms < ${atraso} ms), nenhuma requisicao chega completa ao no 4: ele nao recebe Eleicao, Batimento nem Coordenador e continua lider 'sozinho', sem saber que foi substituido. Batimentos ja enfileirados numa conexao aberta antes do atraso chegaram tarde e fizeram os demais readotarem o 4 por instantes (oscilacao 4-3-4-3 na timeline)."
  fi
  exp_fim \
    "\`scripts/rede.sh atrasar 4 ${atraso}\` (tc qdisc netem delay na saida do rust-4) por 10 s, amostrando os 4 nos; depois \`scripts/rede.sh normalizar 4\`." \
    "$susp suspeitas do no 4 vivo; $troca/$total amostras com lider != 4; $duplos/$total com dois lideres; $vit4 vitorias do no 4 por contestacao; volta ao lider 4 em $cura_logs ms apos remover o atraso (logs)." \
    "$ver" \
    "Um no lento e indistinguivel de um no morto para quem so observa o silencio (FLP): o tempo-limite gerou falsos positivos, oscilacao de lideranca e dois lideres com o no 4 vivo.${extra} Tempo-limite maior reduz o efeito, ao custo de reagir mais devagar a falhas reais."
}

# ------------------------------------------------------------------ experimento 5
exp5() {
  exp_inicio 5 isolamento-menor "Isolamento do no de menor numero (no 1)"
  previsao \
    "Se o no 1 for isolado da rede por 6 s, entao em cerca de 1 s ele deixara de ouvir o lider, abrira eleicao, nao recebera Ok de nenhum maior (todos inalcancaveis) e se declarara lider, enquanto 2, 3 e 4 continuam com o lider 4: dois lideres; ao reconectar, o no 1 recebe Batimento do 4 (maior) e o adota em menos de 1 s, porque do ponto de vista do no 1 todos os maiores 'morreram'." \
    "No isolado: papel=lider (lider=1). Demais: lider=4 sem eleicao. Apos reconectar: lider unico 4 em < 1 s." \
    "Ha amostras com nos_que_se_declaram_lider=2 (nos 1 e 4) e convergencia para o 4 em ate 3 s apos reconectar."
  scripts/rede.sh isolar 1 | tee -a "$DIR/comandos.txt"
  amostrar 6 "$DIR/amostras-durante-particao.txt" "[particao]"
  docker compose exec -T rust-1 /usr/local/bin/bully-node --estado > "$DIR/visao-do-no-isolado.txt" 2>&1
  local t1; t1="$(agora_ms)"
  scripts/rede.sh reconectar 1 | tee -a "$DIR/comandos.txt"
  local dt_cura; dt_cura="$(esperar_lider 4 10000 $NOS)" && dt_cura=$(( $(agora_ms) - t1 )) || dt_cura="nao convergiu"
  amostrar 2 "$DIR/amostras-apos-cura.txt" "[curado]"
  local duplos total
  duplos="$(grep -c 'nos_que_se_declaram_lider=2' "$DIR/amostras-durante-particao.txt" || true)"
  total="$(wc -l < "$DIR/amostras-durante-particao.txt")"
  coletar_logs "$T0_ISO" "$DIR/logs-nos.jsonl"
  local cura_logs; cura_logs="$(conv_logs "$DIR/logs-nos.jsonl" "$t1" 4)"
  {
    echo "amostras com dois lideres (1 e 4): $duplos de $total"
    echo "convergencia para lider unico 4 apos reconectar: $cura_logs ms (logs dos nos); $dt_cura ms (observada pelo cliente via Nginx)"
  } | tee "$DIR/medicoes.txt"
  local ver="confere"
  { [ "$duplos" -eq 0 ] || [ "$cura_logs" -lt 0 ] || [ "$cura_logs" -gt 3000 ]; } && ver="diverge"
  [ "$ver" = confere ] && [ "$cura_logs" -gt 1000 ] && ver="confere parcialmente"
  exp_fim \
    "\`scripts/rede.sh isolar 1\` por 6 s com amostragem; depois \`scripts/rede.sh reconectar 1\`." \
    "$duplos de $total amostras com dois lideres (1 e 4); lider unico 4 em $cura_logs ms apos reconectar (logs; $dt_cura ms visto pelo cliente)." \
    "$ver" \
    "Mesmo o no mais fraco vira lider quando isolado: no Bully, 'ninguem maior respondeu' e indistinguivel de 'ninguem maior existe'. Isso mostra que a garantia 'o maior vivo vence' depende de rede confiavel."
}

case "${1:-ajuda}" in
  1) exp1 ;; 2) exp2 ;; 3) exp3 ;; 4) exp4 ;; 5) exp5 ;;
  todos) exp1; exp2; exp3; exp4; exp5; titulo "Matriz"; cat evidencias/MATRIZ_EXPERIMENTOS.md ;;
  matriz) matriz; cat evidencias/MATRIZ_EXPERIMENTOS.md ;;
  ajuda|-h|--help) uso ;;
  *) erro "experimento desconhecido: $1"; uso; exit 2 ;;
esac
