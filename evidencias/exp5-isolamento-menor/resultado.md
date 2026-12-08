# Experimento 5 - Isolamento do no de menor numero (no 1)

Executado em 2026-12-08T06:44:39.972Z por `scripts/experimento.sh 5`.

| Campo | Conteudo |
|---|---|
| Hipotese (escrita antes) | Se o no 1 for isolado da rede por 6 s, entao em cerca de 1 s ele deixara de ouvir o lider, abrira eleicao, nao recebera Ok de nenhum maior (todos inalcancaveis) e se declarara lider, enquanto 2, 3 e 4 continuam com o lider 4: dois lideres; ao reconectar, o no 1 recebe Batimento do 4 (maior) e o adota em menos de 1 s, porque do ponto de vista do no 1 todos os maiores 'morreram'. |
| Procedimento | `scripts/rede.sh isolar 1` por 6 s com amostragem; depois `scripts/rede.sh reconectar 1`. |
| Resultado esperado | No isolado: papel=lider (lider=1). Demais: lider=4 sem eleicao. Apos reconectar: lider unico 4 em < 1 s. |
| Criterio de aceitacao | Ha amostras com nos_que_se_declaram_lider=2 (nos 1 e 4) e convergencia para o 4 em ate 3 s apos reconectar. |
| Observado | 7 de 7 amostras com dois lideres (1 e 4); lider unico 4 em 668 ms apos reconectar (logs; 737 ms visto pelo cliente). |
| Veredito | **confere** |
| Evidencias (nesta pasta) | `00-estado-inicial.txt`, `99-estado-final.txt`, `amostras-apos-cura.txt`, `amostras-durante-particao.txt`, `comandos.txt`, `logs-nos.jsonl`, `medicoes.txt`, `previsao.md`, `timeline.md`, `visao-do-no-isolado.txt` |
| Conclusao | Mesmo o no mais fraco vira lider quando isolado: no Bully, 'ninguem maior respondeu' e indistinguivel de 'ninguem maior existe'. Isso mostra que a garantia 'o maior vivo vence' depende de rede confiavel. |
