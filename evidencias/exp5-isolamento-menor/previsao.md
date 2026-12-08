# Previsao - Experimento 5: Isolamento do no de menor numero (no 1)

Registrada em **2026-12-08T06:44:24.103Z**, antes de provocar a falha.

**Hipotese:** Se o no 1 for isolado da rede por 6 s, entao em cerca de 1 s ele deixara de ouvir o lider, abrira eleicao, nao recebera Ok de nenhum maior (todos inalcancaveis) e se declarara lider, enquanto 2, 3 e 4 continuam com o lider 4: dois lideres; ao reconectar, o no 1 recebe Batimento do 4 (maior) e o adota em menos de 1 s, porque do ponto de vista do no 1 todos os maiores 'morreram'.

**Resultado esperado:** No isolado: papel=lider (lider=1). Demais: lider=4 sem eleicao. Apos reconectar: lider unico 4 em < 1 s.

**Criterio de aceitacao (para dizer "confere"):** Ha amostras com nos_que_se_declaram_lider=2 (nos 1 e 4) e convergencia para o 4 em ate 3 s apos reconectar.

Tempos configurados: batimento 250 ms, tempo-limite 900 ms, espera do Ok 400 ms,
espera do Coordenador 1500 ms.
