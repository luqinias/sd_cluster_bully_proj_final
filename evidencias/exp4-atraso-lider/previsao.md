# Previsao - Experimento 4: Atraso de rede no lider (tc netem 1500 ms) - falso positivo

Registrada em **2026-12-08T06:43:59.170Z**, antes de provocar a falha.

**Hipotese:** Se a saida de rede do no 4 for atrasada em 1500 ms (acima do tempo-limite de 900 ms), entao os nos 1-3 deixarao de receber batimentos a tempo, suspeitarao do no 4 e elegerao o no 3 mesmo com o 4 VIVO (falso positivo), porque a deteccao de falhas por tempo-limite e apenas uma suspeita; o no 4, que continua recebendo mensagens, vera batimentos de um lider menor e contestara, mas seus Coordenadores chegarao atrasados ou nao chegarao: esperamos instabilidade (trocas de lider e/ou dois lideres) enquanto o atraso durar e retorno ao lider 4 apos remover o atraso.

**Resultado esperado:** Durante o atraso: eleicoes disparadas por suspeita do no 4 e pelo menos um periodo com lider diferente de 4 nos nos 1-3. Apos normalizar: lider unico 4 em ate 3 s.

**Criterio de aceitacao (para dizer "confere"):** Logs mostram 'suspeita' do no 4 enquanto ele esta vivo, e o cluster volta ao lider unico 4 apos remover o atraso.

Tempos configurados: batimento 250 ms, tempo-limite 900 ms, espera do Ok 400 ms,
espera do Coordenador 1500 ms.
