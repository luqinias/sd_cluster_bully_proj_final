# Contrato da entrada (Nginx, host 127.0.0.1:8080)

| Rota no host | Destino | Observação |
|---|---|---|
| `/estado`, `/registro`, `/health`, `/` | upstream `nos` (rust-1..4) round-robin | tenta o próximo nó em erro/timeout |
| `/no/K/<rota>` (K = 1..4) | `rust-K:8080/<rota>` | sem fallback: falha se o nó estiver parado (502/504) |
| `/interno/*`, `/no/K/interno/*` | — | `403` (rotas do protocolo não são expostas) |
| `/nginx-health` | o próprio Nginx | usado pelo healthcheck |

Cabeçalhos de resposta: `X-Upstream` (IP:porta que atendeu) e `X-Request-Id`.
