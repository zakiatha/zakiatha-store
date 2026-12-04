pub mod api_admin;
pub mod api_auth;
pub mod api_public;
pub mod pages;

use std::sync::Arc;

use axum::Router;

use crate::state::AppState;

pub fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .merge(pages::router())
        .merge(api_public::router())
        .merge(api_auth::router())
        .merge(api_admin::router())
        .with_state(state)
}
