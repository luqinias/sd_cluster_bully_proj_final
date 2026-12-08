# Previsao - Experimento 3: Isolamento do lider (particao de rede)

Registrada em **2026-12-08T06:43:35.229Z**, antes de provocar a falha.

**Hipotese:** Se o no 4 (lider) for desconectado da rede por 8 s, mas continuar vivo, entao os nos 1-3 elegerao o no 3 em cerca de 1,0-1,5 s, enquanto o no 4 continuara se considerando lider durante toda a particao (DOIS LIDERES ao mesmo tempo); ao reconectar, o no 4 recebe Batimento do 3 (menor), contesta, vence e todos voltam a aponta-lo em menos de 1 s, porque o Bully assume rede confiavel: o tempo-limite nao distingue no morto de no inalcancavel, e o lider isolado nao tem como saber que foi substituido.

**Resultado esperado:** Durante a particao: no 4 papel=lider e nos 1-3 com lider=3 (2 nos se declarando lider). Apos a cura: lider unico 4 em < 1 s.

**Criterio de aceitacao (para dizer "confere"):** Ha amostras com nos_que_se_declaram_lider=2 durante a particao e a convergencia para o lider unico 4 ocorre em ate 3 s apos a reconexao.

Tempos configurados: batimento 250 ms, tempo-limite 900 ms, espera do Ok 400 ms,
espera do Coordenador 1500 ms.
