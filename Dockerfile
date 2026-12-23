FROM ghcr.io/jdx/mise:2026.12.5 AS mise

FROM debian:trixie-slim AS build
RUN apt-get update \
    && apt-get install -y --no-install-recommends build-essential ca-certificates curl git libssl-dev pkg-config \
    && rm -rf /var/lib/apt/lists/*
COPY --from=mise /usr/local/bin/mise /usr/local/bin/mise
WORKDIR /src

COPY mise.toml ./
RUN mise trust && mise install rust cargo:wasm-bindgen-cli node npm:vite-plus npm:typescript

COPY Cargo.toml Cargo.lock ./
COPY shared/ shared/
COPY web/ web/
RUN mise run web-build

FROM nginx:stable-alpine
LABEL org.opencontainers.image.source="https://github.com/alasdair-cooper/tuner"
COPY --from=build /src/web/dist/ /usr/share/nginx/html/
