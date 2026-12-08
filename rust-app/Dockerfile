# No do cluster Bully - imagem construida em DUAS etapas (compilar e executar).
# Versoes fixas (nada de "latest"): compilador Rust 1.88 e Debian bookworm.

# ---------- etapa 1: compilar ----------
FROM rust:1.88-slim-bookworm AS build
WORKDIR /src

# Cache das dependencias: compila um main vazio antes de copiar o codigo real, para que
# alteracoes em src/ nao obriguem a recompilar axum/tokio/reqwest.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs \
 && cargo build --release --locked \
 && rm -rf src target/release/bully-node target/release/deps/bully_node*

COPY src ./src
RUN cargo test --release --locked \
 && cargo build --release --locked

# ---------- etapa 2: executar ----------
FROM debian:bookworm-slim
# Usuario sem privilegios (nao roda como root).
RUN useradd --system --uid 10001 --no-create-home bully
COPY --from=build /src/target/release/bully-node /usr/local/bin/bully-node
USER bully
ENV PORT=8080
EXPOSE 8080
# Health check sem curl: o proprio binario faz GET /health em 127.0.0.1.
HEALTHCHECK --interval=3s --timeout=2s --start-period=3s --retries=3 \
  CMD ["/usr/local/bin/bully-node", "--healthcheck"]
ENTRYPOINT ["/usr/local/bin/bully-node"]
