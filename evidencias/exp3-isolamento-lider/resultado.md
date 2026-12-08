# Experimento 3 - Isolamento do lider (particao de rede)

Executado em 2026-12-08T06:43:54.430Z por `scripts/experimento.sh 3`.

| Campo | Conteudo |
|---|---|
| Hipotese (escrita antes) | Se o no 4 (lider) for desconectado da rede por 8 s, mas continuar vivo, entao os nos 1-3 elegerao o no 3 em cerca de 1,0-1,5 s, enquanto o no 4 continuara se considerando lider durante toda a particao (DOIS LIDERES ao mesmo tempo); ao reconectar, o no 4 recebe Batimento do 3 (menor), contesta, vence e todos voltam a aponta-lo em menos de 1 s, porque o Bully assume rede confiavel: o tempo-limite nao distingue no morto de no inalcancavel, e o lider isolado nao tem como saber que foi substituido. |
| Procedimento | `scripts/rede.sh isolar 4` (docker network disconnect) por 8 s, amostrando o estado dos 4 nos (o isolado por `docker compose exec`); depois `scripts/rede.sh reconectar 4`. |
| Resultado esperado | Durante a particao: no 4 papel=lider e nos 1-3 com lider=3 (2 nos se declarando lider). Apos a cura: lider unico 4 em < 1 s. |
| Criterio de aceitacao | Ha amostras com nos_que_se_declaram_lider=2 durante a particao e a convergencia para o lider unico 4 ocorre em ate 3 s apos a reconexao. |
| Observado | Lado majoritario elegeu o 3 em 1755 ms (logs); 7 de 9 amostras com DOIS lideres (4 e 3); apos reconectar, lider unico 4 em 722 ms (logs; 1206 ms visto pelo cliente). |
| Veredito | **confere** |
| Evidencias (nesta pasta) | `00-estado-inicial.txt`, `99-estado-final.txt`, `amostras-apos-cura.txt`, `amostras-durante-particao.txt`, `comandos.txt`, `logs-nos.jsonl`, `medicoes.txt`, `previsao.md`, `timeline.md`, `visao-do-no-isolado.txt` |
| Conclusao | Split-brain confirmado: sob particao o Bully escolhe disponibilidade (cada lado tem um lider) e abre mao de consistencia (CAP). A regra de contestacao faz o sistema convergir quando a rede volta, mas nao impede os dois lideres durante a particao; para isso seria preciso quorum de maioria (Raft). |
