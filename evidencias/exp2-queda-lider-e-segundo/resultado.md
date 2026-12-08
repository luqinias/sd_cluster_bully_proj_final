# Experimento 2 - Queda simultanea do lider (4) e do segundo maior (3)

Executado em 2026-12-08T06:43:31.212Z por `scripts/experimento.sh 2`.

| Campo | Conteudo |
|---|---|
| Hipotese (escrita antes) | Se os nos 4 e 3 forem mortos ao mesmo tempo, entao o no 2 sera o novo lider em praticamente o mesmo tempo do experimento 1 (1,0 a 1,5 s), e nao no dobro, porque cada no envia Eleicao a TODOS os maiores em paralelo e espera o Ok uma unica vez (400 ms); o no 2 responde Ok ao no 1, nao recebe Ok de 3 nem de 4 e se declara lider. |
| Procedimento | 3 repeticoes de: `docker compose kill -s SIGKILL rust-4 rust-3`; medir ate os nos 1 e 2 apontarem o 2; religar 3 e 4. |
| Resultado esperado | Novo lider: no 2, reconhecido pelo no 1; o no 1 nunca se declara lider; convergencia em 1,0-1,5 s; ao voltarem 3 e 4, o 4 retoma. |
| Criterio de aceitacao | Nas 3 repeticoes o lider passa a ser o 2 em ate 3 s e o no 1 nao vence nenhuma eleicao. |
| Observado | Lider 2 em todas as repeticoes; convergencia observada pelo cliente min=1213 ms, media=1291 ms, max=1393 ms (n=3); nos logs min=1167 ms, media=1243 ms, max=1329 ms (n=3); vitorias do no 1: 0. |
| Veredito | **confere** |
| Evidencias (nesta pasta) | `00-estado-inicial.txt`, `99-estado-final.txt`, `estados-apos-queda.txt`, `logs-nos.jsonl`, `medicoes.txt`, `previsao.md`, `timeline.md` |
| Conclusao | Perder dois nos nao dobra o tempo: as perguntas aos maiores sao paralelas. O custo e mais mensagens (no 1 pergunta a 2, 3, 4; no 2 a 3, 4). Com N nos, o pior caso de mensagens do Bully e O(N^2). |
