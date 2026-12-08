# Previsao - Experimento 1: Queda abrupta do lider (SIGKILL)

Registrada em **2026-12-08T06:42:40.698Z**, antes de provocar a falha.

**Hipotese:** Se o lider (no 4) for morto abruptamente com SIGKILL, entao os nos 1, 2 e 3 passarao a apontar o no 3 entre 1,0 s e 1,5 s depois, porque o silencio do lider so e notado quando passa do tempo-limite (900 ms desde o ultimo batimento, que chegou ate 250 ms antes da queda, mais ate 50 ms do tique de supervisao), a Eleicao enviada ao no 4 espera o Ok por 400 ms sem resposta e o Coordenador do no 3 chega em poucos milissegundos.

**Resultado esperado:** Novo lider: no 3, unanime entre os vivos; tempo de convergencia entre 1,0 e 1,5 s; ao voltar, o no 4 retoma a lideranca.

**Criterio de aceitacao (para dizer "confere"):** Em todas as 5 repeticoes o lider passa a ser o 3 e a convergencia ocorre em ate 3 s (meta do enunciado); media dentro de 1,0-1,5 s.

Tempos configurados: batimento 250 ms, tempo-limite 900 ms, espera do Ok 400 ms,
espera do Coordenador 1500 ms.
