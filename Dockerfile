# syntax=docker/dockerfile:1

FROM rust:1-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY database ./database
COPY assets ./assets
COPY templates ./templates
COPY resources ./resources

RUN cargo build --release --locked

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home ironreport

WORKDIR /app

COPY --from=builder /app/target/release/IronReport /app/IronReport
COPY --from=builder /app/assets /app/assets
COPY --from=builder /app/templates /app/templates

RUN chown -R ironreport:ironreport /app

USER ironreport

ENV APP_ENV=production \
    APP_DEBUG=false \
    APP_BASE_PATH=/app \
    LOG_CHANNEL=stderr

EXPOSE 8000

CMD ["/app/IronReport", "serve", "--host", "0.0.0.0", "--port", "8000"]
