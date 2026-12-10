FROM rust:1.88-slim-bookworm AS build
WORKDIR /src

COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs \
 && cargo build --release --locked \
 && rm -rf src target/release/bully-node target/release/deps/bully_node*

COPY src ./src
RUN cargo test --release --locked \
 && cargo build --release --locked

FROM debian:bookworm-slim
RUN useradd --system --uid 10001 --no-create-home bully
COPY --from=build /src/target/release/bully-node /usr/local/bin/bully-node
USER bully
ENV PORT=8080
EXPOSE 8080
HEALTHCHECK --interval=3s --timeout=2s --start-period=3s --retries=3 \
  CMD ["/usr/local/bin/bully-node", "--healthcheck"]
ENTRYPOINT ["/usr/local/bin/bully-node"]
