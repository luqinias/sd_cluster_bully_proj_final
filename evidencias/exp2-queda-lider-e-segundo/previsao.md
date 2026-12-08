# Previsao - Experimento 2: Queda simultanea do lider (4) e do segundo maior (3)

Registrada em **2026-12-08T06:43:13.337Z**, antes de provocar a falha.

**Hipotese:** Se os nos 4 e 3 forem mortos ao mesmo tempo, entao o no 2 sera o novo lider em praticamente o mesmo tempo do experimento 1 (1,0 a 1,5 s), e nao no dobro, porque cada no envia Eleicao a TODOS os maiores em paralelo e espera o Ok uma unica vez (400 ms); o no 2 responde Ok ao no 1, nao recebe Ok de 3 nem de 4 e se declara lider.

**Resultado esperado:** Novo lider: no 2, reconhecido pelo no 1; o no 1 nunca se declara lider; convergencia em 1,0-1,5 s; ao voltarem 3 e 4, o 4 retoma.

**Criterio de aceitacao (para dizer "confere"):** Nas 3 repeticoes o lider passa a ser o 2 em ate 3 s e o no 1 nao vence nenhuma eleicao.

Tempos configurados: batimento 250 ms, tempo-limite 900 ms, espera do Ok 400 ms,
espera do Coordenador 1500 ms.
