FROM rust:1.94-bookworm AS api-builder

WORKDIR /build
ENV CARGO_TARGET_DIR=/build/target
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migration/Cargo.toml migration/Cargo.lock ./migration/
COPY migration/src ./migration/src
RUN cargo build --release --locked --bin njiwa \
    && cargo build --release --locked --manifest-path migration/Cargo.toml

FROM debian:bookworm-slim AS api

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home app \
    && mkdir -p /app/uploads \
    && chown -R app:app /app

WORKDIR /app
COPY --from=api-builder /build/target/release/njiwa /usr/local/bin/njiwa
COPY --from=api-builder /build/target/release/migration /usr/local/bin/migration

ENV BIND_ADDR=0.0.0.0:2000
EXPOSE 2000
USER app
CMD ["/usr/local/bin/njiwa"]

FROM rust:1.94-bookworm AS web-builder

RUN apt-get update \
    && apt-get install -y --no-install-recommends binaryen ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && rustup target add wasm32-unknown-unknown \
    && cargo install trunk --version 0.22.2 --locked

WORKDIR /build/web
COPY web/Cargo.toml web/Cargo.lock ./
COPY web ./
ARG NJIWA_API_URL
ENV NJIWA_API_URL=${NJIWA_API_URL}
RUN trunk build --release

FROM nginx:1.28-alpine AS web
COPY deploy/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=web-builder /build/web/dist /usr/share/nginx/html
EXPOSE 80
