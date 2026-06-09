# wiki-server — Rust Axum wiki engine + Flutter UI
# Multi-stage: Rust binary in distroless, Flutter UI baked in the image.
#
# NOTE: The Flutter UI is built ON THE HOST (Flutter 3.29.3 pinned via
# /mnt/fast/shared-infra/flutter) rather than inside Docker. This avoids
# version mismatches between the host and Docker's fresh git clone.
#
# Build:
#   cd /mnt/fast/ursahq-open/apps/wiki-viewer
#   export HOME=/tmp/home && /mnt/fast/shared-infra/flutter/bin/flutter build web --release
#   cd /mnt/fast/ursahq-open
#   docker build -t wiki-server:latest -f crates/wiki-server/Dockerfile .
#
# Then deploy via docker compose.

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

# ── Runtime ─────────────────────────────────────────────────
FROM gcr.io/distroless/cc-debian12:nonroot

LABEL org.opencontainers.image.source="https://github.com/Ursa-HQ/open"
LABEL org.opencontainers.image.description="Generic markdown wiki engine with Axum API + Flutter UI"
LABEL org.opencontainers.image.licenses="MIT"

COPY --from=builder /wiki-server /wiki-server

# Pre-built Flutter web app from the host (not rebuilt in Docker)
COPY apps/wiki-viewer/build/web /ui

EXPOSE 3501

ENV PORT=3501
ENV WIKI_CONTENT_PATH=/wiki
ENV WIKI_UI_PATH=/ui

USER 1000:1000
ENTRYPOINT ["/wiki-server"]
