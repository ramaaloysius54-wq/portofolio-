# syntax=docker/dockerfile:1
FROM rust:1.92.0-bookworm AS builder
WORKDIR /source
COPY Cargo.toml Cargo.lock ./
COPY src/ src/
RUN cargo build --release --locked --bin rama-portfolio

FROM debian:bookworm-slim
WORKDIR /app
RUN mkdir /data && chown 10001:10001 /data && chmod 0750 /data
COPY --from=builder /source/target/release/rama-portfolio /usr/local/bin/rama-portfolio
COPY content/ ./content/
COPY templates/ ./templates/
COPY public/ ./public/
ENV BIND_ADDR=0.0.0.0:8080 DB_PATH=/data/inbox.sqlite3
USER 10001:10001
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/rama-portfolio"]
