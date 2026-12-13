# Multi-stage build for NorAdam (Full-Stack Rust Axum + Askama SSR)
FROM rust:1-slim-bookworm AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY templates ./templates
COPY static ./static

RUN cargo build --release

FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/noradam /usr/local/bin/noradam
COPY --from=builder /app/static /app/static

ENV RUST_LOG=info
ENV PORT=3000
EXPOSE 3000

CMD ["noradam"]
