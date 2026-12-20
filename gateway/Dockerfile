FROM rust:1.97-bookworm AS builder

WORKDIR /app

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./

COPY src ./src

RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    netcat-openbsd \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/gateway /usr/local/bin/gateway

RUN mkdir -p /data

ENV DATABASE_PATH=/data/gateway.db
ENV RUST_LOG=info

EXPOSE 4840

HEALTHCHECK --interval=10s --timeout=3s --retries=3 --start-period=15s \
    CMD nc -z 127.0.0.1 4840 || exit 1

CMD ["gateway"]