use std::sync::Arc;

use axum::{
    extract::{Path, State},
    routing::{delete, get, patch, post, put},
    Json, Router,
};
use serde_json::{json, Value};

use crate::{
    db::repo,
    error::{AppError, AppResult},
    models::{
        ApiConfigPublic, SaveApiConfigRequest, SaveGameRequest, SavePaymentRequest,
        SaveProductRequest, SaveVoucherRequest, SimulateStatusRequest, ToggleActiveRequest,
        UpdateNoteRequest, UpdateUserPointsRequest,
    },
    security::AdminUser,
    state::AppState,
    utils::{is_safe_asset_url, is_safe_outbound_https_url},
};

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/api/admin/overview", get(overview))
        .route(
            "/api/admin/transactions/{id}/status",
            patch(update_tx_status),
        )
        .route("/api/admin/transactions/{id}/note", patch(update_tx_note))
        .route("/api/admin/games", post(save_game))
        .route("/api/admin/games/{id}/toggle", patch(toggle_game))
        .route("/api/admin/games/{id}", delete(delete_game))
        .route("/api/admin/products", post(save_product))
        .route("/api/admin/products/{id}/toggle", patch(toggle_product))
        .route("/api/admin/products/{id}", delete(delete_product))
        .route("/api/admin/payments", post(save_payment))
        .route("/api/admin/payments/{id}/toggle", patch(toggle_payment))
        .route("/api/admin/users/{username}/points", put(update_points))
        .route("/api/admin/vouchers", post(save_voucher))
        .route("/api/admin/vouchers/{id}", delete(delete_voucher))
        .route("/api/admin/api-config", put(save_api_config))
        .route("/api/admin/api-logs/clear", post(clear_api_logs))
        .route("/api/admin/sync-products", post(sync_products))
}

async fn overview(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
) -> AppResult<Json<Value>> {
    let stats = repo::get_dashboard_stats(&state.db).await?;
    let transactions = repo::list_transactions(&state.db).await?;
    let games = repo::list_games(&state.db, true).await?;
    let products = repo::list_all_products(&state.db).await?;
    let payments = repo::list_payment_methods(&state.db, true).await?;
    let users = repo::list_users(&state.db).await?;
    let vouchers = repo::list_vouchers(&state.db).await?;
    let api_config_raw = repo::get_api_config(&state.db).await?;
    let api_config = ApiConfigPublic::from(&api_config_raw);
    let api_logs = repo::list_api_logs(&state.db).await?;

    Ok(Json(json!({
        "success": true,
        "stats": stats,
        "transactions": transactions,
        "games": games,
        "products": products,
        "payment_methods": payments,
        "users": users,
        "vouchers": vouchers,
        "api_config": api_config,
        "api_logs": api_logs
    })))
}

async fn update_tx_status(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(id): Path<String>,
    Json(req): Json<SimulateStatusRequest>,
) -> AppResult<Json<Value>> {
    let tx = repo::update_transaction_status(&state.db, &id, &req.status, req.note.as_deref()).await?;
    Ok(Json(json!({
        "success": true,
        "transaction": tx
    })))
}

async fn update_tx_note(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(id): Path<String>,
    Json(req): Json<UpdateNoteRequest>,
) -> AppResult<Json<Value>> {
    let tx = repo::update_transaction_note(&state.db, &id, &req.note).await?;
    Ok(Json(json!({
        "success": true,
        "transaction": tx
    })))
}

async fn save_game(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Json(req): Json<SaveGameRequest>,
) -> AppResult<Json<Value>> {
    if !is_safe_asset_url(&req.banner) {
        return Err(AppError::BadRequest(
            "URL Banner harus diawali 'https://' atau path lokal 'img/' yang valid!".to_string(),
        ));
    }
    if let Some(ref logo) = req.logo {
        if !logo.trim().is_empty()
            && !is_safe_asset_url(logo)
            && !logo
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        {
            return Err(AppError::BadRequest(
                "Nama/URL Logo tidak valid!".to_string(),
            ));
        }
    }

    let game = repo::save_game(&state.db, &req).await?;
    Ok(Json(json!({
        "success": true,
        "game": game
    })))
}

async fn toggle_game(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(id): Path<String>,
    Json(req): Json<ToggleActiveRequest>,
) -> AppResult<Json<Value>> {
    let game = repo::toggle_game_active(&state.db, &id, req.is_active).await?;
    Ok(Json(json!({
        "success": true,
        "game": game
    })))
}

async fn delete_game(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    repo::delete_game(&state.db, &id).await?;
    Ok(Json(json!({ "success": true })))
}

async fn save_product(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Json(req): Json<SaveProductRequest>,
) -> AppResult<Json<Value>> {
    let product = repo::save_product(&state.db, &req).await?;
    Ok(Json(json!({
        "success": true,
        "product": product
    })))
}

async fn toggle_product(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(id): Path<String>,
    Json(req): Json<ToggleActiveRequest>,
) -> AppResult<Json<Value>> {
    let product = repo::toggle_product_active(&state.db, &id, req.is_active).await?;
    Ok(Json(json!({
        "success": true,
        "product": product
    })))
}

async fn delete_product(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    repo::delete_product(&state.db, &id).await?;
    Ok(Json(json!({ "success": true })))
}

async fn save_payment(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Json(req): Json<SavePaymentRequest>,
) -> AppResult<Json<Value>> {
    let pm = repo::save_payment_method(&state.db, &req).await?;
    Ok(Json(json!({
        "success": true,
        "payment_method": pm
    })))
}

async fn toggle_payment(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(id): Path<String>,
    Json(req): Json<ToggleActiveRequest>,
) -> AppResult<Json<Value>> {
    let pm = repo::toggle_payment_active(&state.db, &id, req.is_active).await?;
    Ok(Json(json!({
        "success": true,
        "payment_method": pm
    })))
}

async fn update_points(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(username): Path<String>,
    Json(req): Json<UpdateUserPointsRequest>,
) -> AppResult<Json<Value>> {
    let user = repo::admin_set_user_points(&state.db, &username, req.points).await?;
    Ok(Json(json!({
        "success": true,
        "user": user
    })))
}

async fn save_voucher(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Json(req): Json<SaveVoucherRequest>,
) -> AppResult<Json<Value>> {
    let voucher = repo::save_voucher(&state.db, &req).await?;
    Ok(Json(json!({
        "success": true,
        "voucher": voucher
    })))
}

async fn delete_voucher(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    repo::delete_voucher(&state.db, &id).await?;
    Ok(Json(json!({ "success": true })))
}

async fn save_api_config(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Json(req): Json<SaveApiConfigRequest>,
) -> AppResult<Json<Value>> {
    if !is_safe_outbound_https_url(&req.api_url) {
        return Err(AppError::BadRequest(
            "API URL harus menggunakan HTTPS publik yang valid (alamat internal/localhost ditolak)."
                .to_string(),
        ));
    }

    let cfg = repo::save_api_config(&state.db, &req).await?;
    Ok(Json(json!({
        "success": true,
        "api_config": ApiConfigPublic::from(&cfg)
    })))
}

async fn clear_api_logs(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
) -> AppResult<Json<Value>> {
    repo::clear_api_logs(&state.db).await?;
    Ok(Json(json!({ "success": true })))
}

async fn sync_products(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
) -> AppResult<Json<Value>> {
    let added = repo::sync_third_party_products(&state.db).await?;
    Ok(Json(json!({
        "success": true,
        "added_count": added,
        "message": format!("Berhasil menyinkronkan {} produk baru dari provider API!", added)
    })))
}
