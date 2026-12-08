//! `searchd`: an HTTP API over a `minisearch` index.
//!
//! The router lives in the library (not `main.rs`) so the tests can call it
//! directly, without opening a socket.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use minisearch::{Index, snippet};
use serde::{Deserialize, Serialize};

pub const MAX_LIMIT: usize = 50;
const SNIPPET_CHARS: usize = 160;

/// Shared, read-only after startup (apart from the atomic counters).
/// `Arc` lets every request handler hold a cheap pointer to it.
pub struct AppState {
    index: Index,
    started: Instant,
    requests: AtomicU64,
    searches: AtomicU64,
}

impl AppState {
    pub fn new(index: Index) -> Arc<Self> {
        Arc::new(Self {
            index,
            started: Instant::now(),
            requests: AtomicU64::new(0),
            searches: AtomicU64::new(0),
        })
    }
}

#[derive(Debug, Deserialize)]
pub struct SearchParams {
    q: Option<String>,
    limit: Option<usize>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchHit {
    pub path: String,
    pub score: f64,
    pub snippet: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResponse {
    pub query: String,
    pub took_ms: f64,
    pub hits: Vec<SearchHit>,
}

/// Errors become JSON with a proper status code instead of a panic or a 500.
pub struct ApiError(StatusCode, String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(serde_json::json!({ "error": self.1 }))).into_response()
    }
}

async fn home() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

async fn health(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    state.requests.fetch_add(1, Ordering::Relaxed);
    Json(serde_json::json!({
        "status": "ok",
        "docs": state.index.docs.len(),
        "terms": state.index.term_count(),
    }))
}

async fn stats(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let requests = state.requests.fetch_add(1, Ordering::Relaxed) + 1;
    Json(serde_json::json!({
        "requests": requests,
        "searches": state.searches.load(Ordering::Relaxed),
        "uptime_secs": state.started.elapsed().as_secs(),
    }))
}

async fn search(
    State(state): State<Arc<AppState>>,
    Query(params): Query<SearchParams>,
) -> Result<Json<SearchResponse>, ApiError> {
    state.requests.fetch_add(1, Ordering::Relaxed);
    let query = params.q.unwrap_or_default().trim().to_string();
    if query.is_empty() {
        return Err(ApiError(StatusCode::BAD_REQUEST, "missing query parameter q".into()));
    }
    let limit = params.limit.unwrap_or(10).clamp(1, MAX_LIMIT);
    state.searches.fetch_add(1, Ordering::Relaxed);

    // Ranking and reading files for snippets is blocking work. Running it on
    // Tokio's blocking pool keeps the async worker threads free to accept
    // other requests (lesson 16, "async is for waiting").
    let response = tokio::task::spawn_blocking(move || {
        let start = Instant::now();
        let hits = state
            .index
            .search(&query, limit)
            .into_iter()
            .map(|hit| {
                let text = std::fs::read(state.index.root.join(&hit.path)).ok();
                let snippet = text.and_then(|b| snippet(&String::from_utf8_lossy(&b), &query, SNIPPET_CHARS));
                SearchHit { path: hit.path, score: hit.score, snippet }
            })
            .collect();
        SearchResponse { query, took_ms: start.elapsed().as_secs_f64() * 1000.0, hits }
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(response))
}

pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(home))
        .route("/health", get(health))
        .route("/stats", get(stats))
        .route("/search", get(search))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    /// Each test gets its own folder; tests run in parallel.
    fn app() -> Router {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("searchd-test-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("rust.md"), "Rust has ownership and borrowing.\nNo garbage collector.")
            .unwrap();
        std::fs::write(root.join("python.md"), "Python has a garbage collector and the GIL.").unwrap();
        router(AppState::new(Index::build(&root, 2).unwrap()))
    }

    async fn get_json(app: Router, uri: &str) -> (StatusCode, serde_json::Value) {
        let res = app.oneshot(Request::get(uri).body(Body::empty()).unwrap()).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    #[tokio::test]
    async fn health_reports_index_size() {
        let (status, body) = get_json(app(), "/health").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["docs"], 2);
    }

    #[tokio::test]
    async fn search_returns_ranked_hits_with_snippets() {
        let (status, body) = get_json(app(), "/search?q=garbage+collector&limit=5").await;
        assert_eq!(status, StatusCode::OK);
        let resp: SearchResponse = serde_json::from_value(body).unwrap();
        assert_eq!(resp.hits.len(), 2);
        assert_eq!(resp.hits[0].path, "python.md");
        assert!(resp.hits.iter().all(|h| h.snippet.as_deref().is_some_and(|s| s.contains("garbage"))));
    }

    #[tokio::test]
    async fn empty_query_is_a_400_with_json_error() {
        let (status, body) = get_json(app(), "/search?q=%20").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"], "missing query parameter q");
    }

    #[tokio::test]
    async fn limit_is_clamped() {
        let (_, body) = get_json(app(), "/search?q=rust&limit=100000").await;
        assert!(body["hits"].as_array().unwrap().len() <= MAX_LIMIT);
    }
}
