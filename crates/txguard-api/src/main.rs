/// txguard-api — Axum HTTP server
///
/// Endpoints:
///   GET  /health    → service liveness
///   POST /analyze   → full parse + decode + simulate + risk analysis
///   POST /simulate  → raw RPC simulation only
use axum::{
    routing::{get, post},
    Router,
};
use std::net::SocketAddr;
use tower_http::{
    cors::{Any, CorsLayer},
    timeout::TimeoutLayer,
    trace::TraceLayer,
};
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

mod error;
mod routes;

use routes::{analyze::analyze, health::health, simulate::simulate};

#[tokio::main]
async fn main() {
    // ── Tracing setup ──────────────────────────────────────────────────────────
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "txguard_api=debug,info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // ── CORS ───────────────────────────────────────────────────────────────────
    // Allow all origins for development; tighten in production.
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_headers(Any)
        .allow_methods(Any);

    // ── Router ─────────────────────────────────────────────────────────────────
    let app = Router::new()
        .route("/health", get(health))
        .route("/analyze", post(analyze))
        .route("/simulate", post(simulate))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .layer(TimeoutLayer::new(std::time::Duration::from_secs(30)));

    // ── Bind ───────────────────────────────────────────────────────────────────
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3001);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("txguard-api listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
