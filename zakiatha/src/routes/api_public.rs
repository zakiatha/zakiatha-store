use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::{
    db::repo,
    error::{AppError, AppResult},
    models::{CheckVoucherRequest, CreateOrderRequest, PublicOrderSummary, SimulateStatusRequest},
    security::{AdminUser, OptionalAuth},
    state::AppState,
    utils::{format_rupiah, mask_phone},
};

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub q: Option<String>,
}

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/api/health", get(health_check))
        .route("/api/catalog", get(get_catalog))
        .route("/api/games/{slug}", get(get_game_detail))
        .route("/api/vouchers/check", post(check_voucher))
        .route("/api/orders", post(create_order))
        .route("/api/orders/search", get(search_orders))
        .route("/api/orders/{invoice_id}", get(get_order))
        .route("/api/orders/{invoice_id}/simulate", post(simulate_order_payment))
}

async fn health_check(State(state): State<Arc<AppState>>) -> AppResult<Json<Value>> {
    state.db.ping().await?;
    Ok(Json(json!({
        "success": true,
        "status": "ok",
        "engine": "zakitopup-rust-axum",
        "database": state.db.backend_name()
    })))
}

async fn get_catalog(State(state): State<Arc<AppState>>) -> AppResult<Json<Value>> {
    let games = repo::list_games_with_min_price(&state.db).await?;
    Ok(Json(json!({
        "success": true,
        "games": games
    })))
}

async fn get_game_detail(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
) -> AppResult<Json<Value>> {
    let game = repo::get_game_by_slug(&state.db, &slug)
        .await?
        .ok_or_else(|| AppError::NotFound("Game tidak ditemukan.".to_string()))?;
    let products = repo::list_products_by_game(&state.db, &game.id, false).await?;
    let payment_methods = repo::list_payment_methods(&state.db, false).await?;

    Ok(Json(json!({
        "success": true,
        "game": game,
        "products": products,
        "payment_methods": payment_methods
    })))
}

async fn check_voucher(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CheckVoucherRequest>,
) -> AppResult<Json<Value>> {
    let voucher = repo::check_voucher_code(&state.db, &req.code).await?;

    let mut preview_discount: i64 = 0;
    if let Some(pid) = req.product_id.as_deref() {
        let products = repo::list_all_products(&state.db).await?;
        if let Some(prod) = products.into_iter().find(|p| p.id == pid) {
            let mut fee: i64 = 0;
            if let Some(pmid) = req.payment_method_id.as_deref() {
                let pms = repo::list_payment_methods(&state.db, false).await?;
                if let Some(pm) = pms.into_iter().find(|m| m.id == pmid) {
                    fee = pm.calculate_fee(prod.price as i64);
                }
            }
            let subtotal = prod.price as i64 + fee;
            preview_discount = if voucher.voucher_type == "percent" {
                ((subtotal as f64) * (voucher.value as f64 / 100.0)).round() as i64
            } else {
                (voucher.value as i64).min(subtotal)
            };
        }
    }

    Ok(Json(json!({
        "success": true,
        "voucher": voucher,
        "discount": preview_discount,
        "message": if preview_discount > 0 {
            format!("Voucher berhasil diterapkan! Potongan {}", format_rupiah(preview_discount))
        } else {
            format!("Voucher {} aktif dan valid.", voucher.code)
        }
    })))
}

async fn create_order(
    State(state): State<Arc<AppState>>,
    OptionalAuth(claims): OptionalAuth,
    Json(req): Json<CreateOrderRequest>,
) -> AppResult<Json<Value>> {
    let username = claims.as_ref().map(|c| c.sub.as_str());
    let tx = repo::create_transaction(&state.db, &req, username).await?;
    Ok(Json(json!({
        "success": true,
        "invoice_id": tx.invoice_id,
        "transaction": PublicOrderSummary::from(&tx)
    })))
}

async fn get_order(
    State(state): State<Arc<AppState>>,
    OptionalAuth(claims): OptionalAuth,
    Path(invoice_id): Path<String>,
) -> AppResult<Json<Value>> {
    let mut tx = repo::get_transaction_by_invoice(&state.db, &invoice_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Invoice tidak ditemukan.".to_string()))?;

    let is_privileged = claims.as_ref().is_some_and(|c| {
        c.role == "admin"
            || tx
                .username
                .as_deref()
                .is_some_and(|u| u.eq_ignore_ascii_case(&c.sub))
    });

    if !is_privileged {
        tx.whatsapp = mask_phone(&tx.whatsapp);
        tx.username = None;
    }

    Ok(Json(json!({
        "success": true,
        "transaction": tx
    })))
}

async fn search_orders(
    State(state): State<Arc<AppState>>,
    Query(query): Query<SearchQuery>,
) -> AppResult<Json<Value>> {
    let q = query.q.unwrap_or_default();
    let results = repo::search_transactions(&state.db, &q).await?;
    let safe_summaries: Vec<PublicOrderSummary> =
        results.iter().map(PublicOrderSummary::from).collect();

    Ok(Json(json!({
        "success": true,
        "count": safe_summaries.len(),
        "transactions": safe_summaries
    })))
}

/// Hardened: Requires AdminUser AND explicit `ENABLE_PAYMENT_SIMULATOR=true` opt-in.
async fn simulate_order_payment(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(invoice_id): Path<String>,
    Json(req): Json<SimulateStatusRequest>,
) -> AppResult<Json<Value>> {
    if !state.config.enable_payment_simulator {
        return Err(AppError::Forbidden(
            "Payment simulator dinonaktifkan pada konfigurasi server ini.".to_string(),
        ));
    }

    let updated =
        repo::update_transaction_status(&state.db, &invoice_id, &req.status, req.note.as_deref())
            .await?;
    Ok(Json(json!({
        "success": true,
        "transaction": updated
    })))
}
