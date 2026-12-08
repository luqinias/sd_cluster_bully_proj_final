# Demonstracao (scripts/demo.sh) - 2026-12-08T06:42:35.477Z

| Bloco | Acao | Lider observado | Tempo de convergencia | Evidencia |
|---|---|---|---|---|
| 1 | cluster no ar | no 4 | - | `01-lider-inicial.txt` |
| 2 | `docker compose stop rust-4` | no 3 | 1074 ms apos a parada (1345 ms desde o comando) | `02-novo-lider.txt` |
| 3 | `docker compose start rust-4` | no 4 | 345 ms apos o start | `03-lider-de-volta.txt` |

Linha do tempo completa (quem perguntou, quem respondeu, quem venceu): `timeline.md`.
Logs brutos dos nos (uma linha JSON por evento): `logs-nos.jsonl`.
Tempos configurados: batimento 250 ms, tempo-limite 900 ms,
espera do Ok 400 ms, espera do Coordenador 1500 ms.
