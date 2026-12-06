pub mod config;
pub mod db;
pub mod error;
pub mod models;
pub mod routes;
pub mod security;
pub mod state;
pub mod utils;

use std::sync::Arc;

use axum::{
    extract::Path,
    http::{header, HeaderValue, StatusCode},
    middleware,
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use rust_embed::RustEmbed;
use tower_http::{
    compression::CompressionLayer,
    limit::RequestBodyLimitLayer,
    trace::TraceLayer,
};
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

use crate::{
    config::AppConfig,
    security::{security_middleware, SecurityGuard},
    state::AppState,
};

#[derive(RustEmbed)]
#[folder = "static/"]
struct StaticAssets;

fn serve_embedded_asset(path: &str) -> Response {
    let clean = path.trim_start_matches('/');
    if clean.contains("..") {
        return StatusCode::BAD_REQUEST.into_response();
    }
    match StaticAssets::get(clean) {
        Some(file) => {
            let mime = mime_guess::from_path(clean).first_or_octet_stream();
            let mut res = (StatusCode::OK, file.data.into_owned()).into_response();
            if let Ok(ct) = HeaderValue::from_str(mime.as_ref()) {
                res.headers_mut().insert(header::CONTENT_TYPE, ct);
            }
            res.headers_mut().insert(
                header::CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=86400"),
            );
            res
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn static_handler(Path(path): Path<String>) -> Response {
    serve_embedded_asset(&path)
}

async fn img_handler(Path(path): Path<String>) -> Response {
    serve_embedded_asset(&format!("img/{}", path.trim_start_matches('/')))
}

pub fn init_tracing() {
    let _ = tracing_subscriber::registry()
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "zakitopup=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .try_init();
}

pub async fn build_app() -> Result<(Router, AppConfig), Box<dyn std::error::Error + Send + Sync>> {
    init_tracing();

    let config = AppConfig::from_env();
    info!("Initializing ZakiTopup database layer...");
    let database = db::init_database_candidates(&config.database_urls).await?;
    info!(backend = database.backend_name(), "Database layer active");

    let state = Arc::new(AppState {
        db: database,
        security: Arc::new(SecurityGuard::new(config.rate_limit_per_min)),
        config: config.clone(),
    });

    let app = Router::new()
        .route("/static/{*path}", get(static_handler))
        .route("/img/{*path}", get(img_handler))
        .merge(routes::build_router(state.clone()))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            security_middleware,
        ))
        .layer(CompressionLayer::new())
        .layer(RequestBodyLimitLayer::new(2 * 1024 * 1024))
        .layer(TraceLayer::new_for_http());

    Ok((app, config))
}
