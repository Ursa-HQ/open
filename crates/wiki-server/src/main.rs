//! wiki-server — standalone binary.
//!
//! Usage:
//!   WIKI_CONTENT_PATH=/path/to/vault WIKI_UI_PATH=/path/to/build/web ./wiki-server
//!
//! Serves the Axum wiki API at `/wiki/` and the Flutter UI at `/`.
//! Default port: 3501 (overridable via PORT env var).

use std::net::SocketAddr;
use std::path::PathBuf;

use anyhow::{Context, Result};
use axum::Router;
use tower_http::services::{ServeDir, ServeFile};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    // ── Logging ──────────────────────────────────────────────────────
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,wiki_server=info")),
        )
        .init();

    // ── Config ───────────────────────────────────────────────────────
    let content_path = std::env::var("WIKI_CONTENT_PATH")
        .unwrap_or_else(|_| "/mnt/fast/ursahq-wiki".into());
    let ui_path = std::env::var("WIKI_UI_PATH")
        .unwrap_or_else(|_| "/ui".into());
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3501);

    let content_dir = PathBuf::from(&content_path);
    let ui_dir = PathBuf::from(&ui_path);

    // Validate paths
    if !content_dir.is_dir() {
        anyhow::bail!("WIKI_CONTENT_PATH is not a directory: {content_path}");
    }
    if !ui_dir.is_dir() {
        anyhow::bail!("WIKI_UI_PATH is not a directory: {ui_path}");
    }

    tracing::info!("Loading wiki from {content_path}...");
    let engine = wiki_server::WikiEngine::load(&content_dir)
        .context("failed to load wiki engine")?;
    tracing::info!("Loaded {} pages", engine.len());

    // ── Router ───────────────────────────────────────────────────────
    // API at /_api/wiki/, Flutter static files as fallback at /
    // Note: router::build() already includes the /_api/wiki prefix in its
    // routes — so merge directly rather than nesting (which would strip it).
    let wiki_router = engine.router("/_api/wiki");
    let ui_path_clone = ui_path.clone();
    let app = Router::new()
        .merge(wiki_router)
        .fallback_service(
            ServeDir::new(&ui_path)
                .append_index_html_on_directories(true)
                .fallback(ServeFile::new(format!("{}/index.html", ui_path_clone))),
        );

    // ── Serve ────────────────────────────────────────────────────────
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("Starting wiki-server on {addr}");
    tracing::info!("  API:  http://0.0.0.0:{port}/_api/wiki/");
    tracing::info!("  UI:   http://0.0.0.0:{port}/");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .context("failed to bind address")?;
    axum::serve(listener, app.into_make_service())
        .await
        .context("server error")?;

    Ok(())
}
