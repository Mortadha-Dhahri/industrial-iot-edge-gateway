FROM rust:1.97-bookworm AS builder

WORKDIR /app

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./

COPY src ./src

RUN cargo build --release --bin gateway --bin opcua-healthcheck

FROM debian:bookworm-slim


WORKDIR /app

COPY --from=builder /app/target/release/gateway /usr/local/bin/gateway

RUN mkdir -p /data

ENV DATABASE_PATH=/data/gateway.db
ENV RUST_LOG=info

EXPOSE 4840

COPY --from=builder /app/target/release/opcua-healthcheck /usr/local/bin/opcua-healthcheck

HEALTHCHECK --interval=15s --timeout=5s --retries=3 --start-period=20s \
    CMD ["opcua-healthcheck"]

CMD ["gateway"]