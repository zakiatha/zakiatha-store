use std::{net::SocketAddr, sync::Arc};

use axum::{
    extract::{ConnectInfo, State},
    http::HeaderMap,
    routing::{delete, get, post, put},
    Json, Router,
};
use axum_extra::extract::CookieJar;
use serde_json::{json, Value};

use crate::{
    db::repo,
    error::{AppError, AppResult},
    models::{
        ChangePasswordRequest, LoginRequest, RegisterRequest, UpdateProfileRequest, UserPublic,
    },
    security::{
        build_logout_cookie, build_session_cookie, resolve_client_ip, sign_session_token,
        verify_session_token, AuthUser, OptionalAuth, SESSION_COOKIE_NAME,
    },
    state::AppState,
};

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/api/auth/login", post(login))
        .route("/api/auth/register", post(register))
        .route("/api/auth/logout", post(logout))
        .route("/api/auth/me", get(me))
        .route("/api/account/profile", put(update_profile))
        .route("/api/account/password", put(change_password))
        .route("/api/account", delete(delete_account))
}

async fn login(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer_addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    jar: CookieJar,
    Json(req): Json<LoginRequest>,
) -> AppResult<(CookieJar, Json<Value>)> {
    let ip = resolve_client_ip(&headers, Some(peer_addr), state.config.trust_proxy);
    let ip_key = format!("ip:{}", ip);
    let acct_key = format!("acct:{}", req.identifier.trim().to_lowercase());

    if state.security.is_banned(&ip_key) || state.security.is_banned(&acct_key) {
        return Err(AppError::Forbidden(
            "Terlalu banyak percobaan login gagal. Coba lagi dalam 15 menit.".to_string(),
        ));
    }

    let user = match repo::authenticate_user(&state.db, &req.identifier, &req.password).await {
        Ok(u) => {
            state.security.clear_login_failures(&ip_key);
            state.security.clear_login_failures(&acct_key);
            u
        }
        Err(err) => {
            state.security.record_login_failure(&ip_key);
            state.security.record_login_failure(&acct_key);
            return Err(err);
        }
    };

    let token = sign_session_token(&user.username, &user.role, &state.config.jwt_secret)?;
    let cookie = build_session_cookie(token, &state.config);
    let redirect = if user.role == "admin" { "/admin" } else { "/" };

    Ok((
        jar.add(cookie),
        Json(json!({
            "success": true,
            "redirect": redirect,
            "user": UserPublic::from(user)
        })),
    ))
}

async fn register(
    State(state): State<Arc<AppState>>,
    jar: CookieJar,
    Json(req): Json<RegisterRequest>,
) -> AppResult<(CookieJar, Json<Value>)> {
    let user = repo::register_user(&state.db, &req).await?;
    let token = sign_session_token(&user.username, &user.role, &state.config.jwt_secret)?;
    let cookie = build_session_cookie(token, &state.config);

    Ok((
        jar.add(cookie),
        Json(json!({
            "success": true,
            "redirect": "/",
            "user": UserPublic::from(user)
        })),
    ))
}

async fn logout(
    State(state): State<Arc<AppState>>,
    jar: CookieJar,
) -> (CookieJar, Json<Value>) {
    // Server-side revocation so stolen/copied tokens cannot be replayed after logout.
    if let Some(cookie) = jar.get(SESSION_COOKIE_NAME) {
        let raw = cookie.value();
        if let Some(claims) = verify_session_token(raw, &state.config.jwt_secret) {
            state.security.revoke_token(raw, claims.exp);
        }
    }

    let cookie = build_logout_cookie(&state.config);
    (
        jar.add(cookie),
        Json(json!({
            "success": true,
            "redirect": "/"
        })),
    )
}

async fn me(
    State(state): State<Arc<AppState>>,
    OptionalAuth(claims): OptionalAuth,
) -> AppResult<Json<Value>> {
    match claims {
        Some(c) => {
            let user = repo::get_user_by_username(&state.db, &c.sub).await?;
            Ok(Json(json!({
                "authenticated": user.is_some(),
                "user": user.map(UserPublic::from)
            })))
        }
        None => Ok(Json(json!({
            "authenticated": false,
            "user": null
        }))),
    }
}

async fn update_profile(
    State(state): State<Arc<AppState>>,
    AuthUser(claims): AuthUser,
    jar: CookieJar,
    Json(req): Json<UpdateProfileRequest>,
) -> AppResult<(CookieJar, Json<Value>)> {
    let updated = repo::update_user_profile(&state.db, &claims.sub, &req).await?;
    let token = sign_session_token(&updated.username, &updated.role, &state.config.jwt_secret)?;
    let cookie = build_session_cookie(token, &state.config);

    Ok((
        jar.add(cookie),
        Json(json!({
            "success": true,
            "message": "Profil berhasil diperbarui!",
            "user": UserPublic::from(updated)
        })),
    ))
}

async fn change_password(
    State(state): State<Arc<AppState>>,
    AuthUser(claims): AuthUser,
    jar: CookieJar,
    Json(req): Json<ChangePasswordRequest>,
) -> AppResult<(CookieJar, Json<Value>)> {
    repo::change_user_password(&state.db, &claims.sub, &req).await?;
    // Revoke all previously issued sessions for this account and issue a fresh token for the current device.
    state.security.invalidate_user_sessions(&claims.sub);
    let fresh_token = sign_session_token(&claims.sub, &claims.role, &state.config.jwt_secret)?;
    let cookie = build_session_cookie(fresh_token, &state.config);

    Ok((
        jar.add(cookie),
        Json(json!({
            "success": true,
            "message": "Password berhasil diperbarui dan sesi lama dicabut!"
        })),
    ))
}

async fn delete_account(
    State(state): State<Arc<AppState>>,
    AuthUser(claims): AuthUser,
    jar: CookieJar,
) -> AppResult<(CookieJar, Json<Value>)> {
    repo::delete_user_account(&state.db, &claims.sub).await?;
    state.security.invalidate_user_sessions(&claims.sub);
    let cookie = build_logout_cookie(&state.config);
    Ok((
        jar.add(cookie),
        Json(json!({
            "success": true,
            "redirect": "/",
            "message": "Akun Anda telah dihapus."
        })),
    ))
}
