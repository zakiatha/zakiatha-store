# Multi-stage Dockerfile for ZakiTopup Rust Web Application
FROM rust:1.86-slim-bookworm AS builder

WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config ca-certificates && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml ./
COPY src ./src
COPY api ./api
COPY templates ./templates
COPY static ./static

RUN cargo build --release --bin zakitopup

FROM debian:bookworm-slim AS runtime
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/* \
    && useradd -m -u 10001 appuser

COPY --from=builder /app/target/release/zakitopup /app/zakitopup
COPY static ./static

USER appuser
ENV HOST=0.0.0.0
ENV PORT=3000
EXPOSE 3000

CMD ["/app/zakitopup"]
