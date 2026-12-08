# Experimento 1 - Queda abrupta do lider (SIGKILL)

Executado em 2026-12-08T06:43:09.313Z por `scripts/experimento.sh 1`.

| Campo | Conteudo |
|---|---|
| Hipotese (escrita antes) | Se o lider (no 4) for morto abruptamente com SIGKILL, entao os nos 1, 2 e 3 passarao a apontar o no 3 entre 1,0 s e 1,5 s depois, porque o silencio do lider so e notado quando passa do tempo-limite (900 ms desde o ultimo batimento, que chegou ate 250 ms antes da queda, mais ate 50 ms do tique de supervisao), a Eleicao enviada ao no 4 espera o Ok por 400 ms sem resposta e o Coordenador do no 3 chega em poucos milissegundos. |
| Procedimento | 5 repeticoes de: `docker compose kill -s SIGKILL rust-4`; medir ate os nos 1-3 apontarem o 3 (GET /no/K/estado a cada 50 ms); `docker compose start rust-4`. |
| Resultado esperado | Novo lider: no 3, unanime entre os vivos; tempo de convergencia entre 1,0 e 1,5 s; ao voltar, o no 4 retoma a lideranca. |
| Criterio de aceitacao | Em todas as 5 repeticoes o lider passa a ser o 3 e a convergencia ocorre em ate 3 s (meta do enunciado); media dentro de 1,0-1,5 s. |
| Observado | Lider 3 em todas as repeticoes; convergencia observada pelo cliente min=1199 ms, media=1319 ms, max=1462 ms (n=5); nos logs dos nos min=1162 ms, media=1270 ms, max=1385 ms (n=5). O no 4 retomou a lideranca ao voltar em todas. |
| Veredito | **confere** |
| Evidencias (nesta pasta) | `00-estado-inicial.txt`, `99-estado-final.txt`, `estados-apos-queda.txt`, `logs-nos.jsonl`, `medicoes.txt`, `previsao.md`, `timeline.md` |
| Conclusao | O tempo e dominado por tempo-limite + espera do Ok (900+400 ms), menos a fase do ultimo batimento. Reduzir o tempo-limite acelera a troca, mas aumenta falsos positivos (ver exp. 4). |
