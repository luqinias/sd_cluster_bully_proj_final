# Experimento 4 - Atraso de rede no lider (tc netem 1500 ms) - falso positivo

Executado em 2026-12-08T06:44:18.745Z por `scripts/experimento.sh 4`.

| Campo | Conteudo |
|---|---|
| Hipotese (escrita antes) | Se a saida de rede do no 4 for atrasada em 1500 ms (acima do tempo-limite de 900 ms), entao os nos 1-3 deixarao de receber batimentos a tempo, suspeitarao do no 4 e elegerao o no 3 mesmo com o 4 VIVO (falso positivo), porque a deteccao de falhas por tempo-limite e apenas uma suspeita; o no 4, que continua recebendo mensagens, vera batimentos de um lider menor e contestara, mas seus Coordenadores chegarao atrasados ou nao chegarao: esperamos instabilidade (trocas de lider e/ou dois lideres) enquanto o atraso durar e retorno ao lider 4 apos remover o atraso. |
| Procedimento | `scripts/rede.sh atrasar 4 1500` (tc qdisc netem delay na saida do rust-4) por 10 s, amostrando os 4 nos; depois `scripts/rede.sh normalizar 4`. |
| Resultado esperado | Durante o atraso: eleicoes disparadas por suspeita do no 4 e pelo menos um periodo com lider diferente de 4 nos nos 1-3. Apos normalizar: lider unico 4 em ate 3 s. |
| Criterio de aceitacao | Logs mostram 'suspeita' do no 4 enquanto ele esta vivo, e o cluster volta ao lider unico 4 apos remover o atraso. |
| Observado | 4 suspeitas do no 4 vivo; 7/11 amostras com lider != 4; 7/11 com dois lideres; 0 vitorias do no 4 por contestacao; volta ao lider 4 em 717 ms apos remover o atraso (logs). |
| Veredito | **confere parcialmente** |
| Evidencias (nesta pasta) | `00-estado-inicial.txt`, `99-estado-final.txt`, `amostras-apos-normalizar.txt`, `amostras-durante-atraso.txt`, `comandos.txt`, `logs-nos.jsonl`, `medicoes.txt`, `previsao.md`, `timeline.md` |
| Conclusao | Um no lento e indistinguivel de um no morto para quem so observa o silencio (FLP): o tempo-limite gerou falsos positivos, oscilacao de lideranca e dois lideres com o no 4 vivo. DIVERGENCIA: o no 4 nao contestou (0 vitorias), ao contrario do previsto. O netem atrasa TODA a saida do no 4, inclusive o SYN-ACK/ACK do TCP; como os demais desistem da conexao antes (tempo-limite de 250-400 ms < 1500 ms), nenhuma requisicao chega completa ao no 4: ele nao recebe Eleicao, Batimento nem Coordenador e continua lider 'sozinho', sem saber que foi substituido. Batimentos ja enfileirados numa conexao aberta antes do atraso chegaram tarde e fizeram os demais readotarem o 4 por instantes (oscilacao 4-3-4-3 na timeline). Tempo-limite maior reduz o efeito, ao custo de reagir mais devagar a falhas reais. |
