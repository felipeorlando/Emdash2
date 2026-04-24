# syntax=docker/dockerfile:1.7

FROM oven/bun:1 AS web-builder
WORKDIR /app
COPY package.json bun.lock ./
RUN bun install --frozen-lockfile
COPY . .
RUN bun run build:web

FROM rust:1.86-bookworm AS rust-builder
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential \
    pkg-config \
    libglib2.0-dev \
    libgtk-3-dev \
    libsoup-3.0-dev \
    libjavascriptcoregtk-4.1-dev \
    libwebkit2gtk-4.1-dev \
    libayatana-appindicator3-dev \
    librsvg2-dev \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY . .
RUN cargo build --manifest-path src-tauri/Cargo.toml --release --features web-server

FROM debian:bookworm-slim AS app-runtime
RUN apt-get update && apt-get install -y --no-install-recommends \
    tini \
    ca-certificates \
    libglib2.0-0 \
    libgtk-3-0 \
    libsoup-3.0-0 \
    libjavascriptcoregtk-4.1-0 \
    libwebkit2gtk-4.1-0 \
    libayatana-appindicator3-1 \
    librsvg2-2 \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
ENV EMDASH_WEB_SERVER_BIND=0.0.0.0:8787 \
    XDG_CONFIG_HOME=/var/lib/emdash/config \
    XDG_DATA_HOME=/var/lib/emdash/data
COPY --from=rust-builder /app/src-tauri/target/release/emdash /usr/local/bin/emdash
VOLUME ["/var/lib/emdash"]
EXPOSE 8787
ENTRYPOINT ["/usr/bin/tini", "--"]
CMD ["/usr/local/bin/emdash"]

FROM nginx:1.27-alpine AS web-static
COPY docker/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=web-builder /app/dist/web /usr/share/nginx/html
EXPOSE 80
