use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    routing::get,
    Router,
};
use serde::Deserialize;
use tower_http::cors::CorsLayer;

use crate::{PageTree, WikiEngine, WikiGraph};

/// Build the Axum router serving wiki endpoints under the given prefix.
pub(crate) fn build(engine: WikiEngine, prefix: &str) -> Router {
    let engine = Arc::new(engine);
    let prefix = prefix.trim_end_matches('/').to_string();

    Router::new()
        .route(&format!("{}/page/{{*path}}", prefix), get(get_page))
        .route(&format!("{}/search", prefix), get(search))
        .route(&format!("{}/graph", prefix), get(get_graph))
        .route(&format!("{}/index", prefix), get(get_index))
        .layer(CorsLayer::permissive())
        .with_state(engine)
}

#[derive(Deserialize)]
struct SearchQuery {
    q: String,
}

async fn get_page(
    State(engine): State<Arc<WikiEngine>>,
    Path(path): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let slug = path.trim_end_matches(".md").to_string();
    match engine.get(&slug) {
        Some(page) => Ok(Json(serde_json::json!({
            "page": page,
            "total_pages": engine.len(),
        }))),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn search(
    State(engine): State<Arc<WikiEngine>>,
    Query(query): Query<SearchQuery>,
) -> Json<serde_json::Value> {
    let results = engine.search(&query.q);
    Json(serde_json::json!({
        "query": query.q,
        "results": results,
        "count": results.len(),
    }))
}

async fn get_graph(State(engine): State<Arc<WikiEngine>>) -> Json<WikiGraph> {
    Json(engine.graph().clone())
}

async fn get_index(State(engine): State<Arc<WikiEngine>>) -> Json<PageTree> {
    Json(engine.tree().clone())
}
