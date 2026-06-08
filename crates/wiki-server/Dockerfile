# wiki-server — Rust Axum wiki engine + Flutter UI
# Multi-stage: Rust binary in distroless, Flutter UI baked in the image.

# ── Rust Builder ────────────────────────────────────────────
FROM rust:1.85-slim-bookworm AS builder

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config libssl-dev && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY crates/ ./crates/

# Build only wiki-server (slimmer than workspace build)
RUN cargo build --release -p wiki-server && \
    cp target/release/wiki-server /wiki-server && \
    strip /wiki-server

# ── Flutter Builder ─────────────────────────────────────────
FROM debian:bookworm-slim AS flutter-builder

RUN apt-get update && apt-get install -y curl git unzip xz-utils \
    && rm -rf /var/lib/apt/lists/*

# Install Flutter SDK
RUN git clone --depth=1 https://github.com/flutter/flutter.git /opt/flutter \
    && /opt/flutter/bin/flutter config --enable-web --no-analytics

ENV PATH="/opt/flutter/bin:/opt/flutter/bin/cache/dart-sdk/bin:${PATH}"

WORKDIR /build
COPY apps/wiki-viewer/ .
RUN flutter pub get && flutter build web --release

# ── Runtime ─────────────────────────────────────────────────
FROM gcr.io/distroless/cc-debian12:nonroot

LABEL org.opencontainers.image.source="https://github.com/Ursa-HQ/open"
LABEL org.opencontainers.image.description="Generic markdown wiki engine with Axum API + Flutter UI"
LABEL org.opencontainers.image.licenses="MIT"

COPY --from=builder /wiki-server /wiki-server
COPY --from=flutter-builder /build/build/web /ui

EXPOSE 3501

ENV PORT=3501
ENV WIKI_CONTENT_PATH=/wiki
ENV WIKI_UI_PATH=/ui

USER 1000:1000
ENTRYPOINT ["/wiki-server"]
