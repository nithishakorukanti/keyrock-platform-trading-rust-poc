FROM rust:1.78 AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock* ./
COPY src ./src
COPY tests ./tests

RUN cargo build --release

FROM debian:bookworm-slim
WORKDIR /app
RUN useradd --system --uid 10001 appuser

COPY --from=builder /app/target/release/keyrock-platform-trading-rust-poc /usr/local/bin/keyrock-platform-trading-rust-poc

EXPOSE 8080
USER appuser
CMD ["/usr/local/bin/keyrock-platform-trading-rust-poc"]
