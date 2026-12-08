# Injecao de atraso de rede (tc netem). Executado SOB DEMANDA por scripts/rede.sh, anexado ao
# namespace de rede de um no (--network container:<no>) com a capacidade NET_ADMIN.
# Atua so na interface virtual daquele conteiner; nada muda no host.
FROM alpine:3.20
RUN apk add --no-cache iproute2
ENTRYPOINT ["tc"]
