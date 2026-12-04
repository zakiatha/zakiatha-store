use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    extract::{FromRequestParts, Request, State},
    http::{header, request::Parts, HeaderValue, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chrono::Utc;
use dashmap::DashMap;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::{config::AppConfig, error::AppError, state::AppState};

pub const SESSION_COOKIE_NAME: &str = "zakitopup_session";
const SESSION_TTL_SECS: i64 = 7 * 24 * 60 * 60; // 7 days
const LEGACY_SHA256_SALT: &str = "zaki_store_sec_2026_";
const MAX_LOGIN_FAILURES: u32 = 10;
const BAN_DURATION_SECS: u64 = 15 * 60; // 15 minutes

type HmacSha256 = Hmac<Sha256>;

// ============================================================================
// PASSWORD HASHING (ARGON2ID + TRANSPARENT LEGACY UPGRADE)
// ============================================================================

pub fn hash_password(plain: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(plain.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("Password hashing error: {}", e)))
}

/// Returns `(is_valid, should_upgrade_to_argon2)`.
pub fn verify_password(plain: &str, stored: &str) -> (bool, bool) {
    if plain.is_empty() || stored.is_empty() {
        return (false, false);
    }

    if stored.starts_with("$argon2") {
        let parsed = match PasswordHash::new(stored) {
            Ok(h) => h,
            Err(_) => return (false, false),
        };
        let valid = Argon2::default()
            .verify_password(plain.as_bytes(), &parsed)
            .is_ok();
        return (valid, false);
    }

    if let Some(expected_hex) = stored.strip_prefix("sha256_") {
        let mut hasher = Sha256::new();
        hasher.update(LEGACY_SHA256_SALT.as_bytes());
        hasher.update(plain.as_bytes());
        let computed = hex::encode(hasher.finalize());
        let valid = computed.as_bytes().ct_eq(expected_hex.as_bytes()).into();
        return (valid, valid);
    }

    // Legacy plaintext seed compatibility (auto-upgraded on first login)
    let valid = plain.as_bytes().ct_eq(stored.as_bytes()).into();
    (valid, valid)
}

// ============================================================================
// SIGNED HS256 JWT SESSION COOKIE
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionClaims {
    pub sub: String, // username
    pub role: String,
    pub iat: i64,
    pub exp: i64,
}

pub fn sign_session_token(username: &str, role: &str, secret: &str) -> Result<String, AppError> {
    let now = Utc::now().timestamp();
    let claims = SessionClaims {
        sub: username.to_string(),
        role: role.to_string(),
        iat: now,
        exp: now + SESSION_TTL_SECS,
    };

    let header_b64 = URL_SAFE_NO_PAD.encode(br#"{"alg":"HS256","typ":"JWT"}"#);
    let payload_json = serde_json::to_vec(&claims)
        .map_err(|e| AppError::Internal(format!("JWT serialize error: {}", e)))?;
    let payload_b64 = URL_SAFE_NO_PAD.encode(payload_json);

    let signing_input = format!("{}.{}", header_b64, payload_b64);
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|e| AppError::Internal(format!("HMAC init error: {}", e)))?;
    mac.update(signing_input.as_bytes());
    let sig_b64 = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());

    Ok(format!("{}.{}", signing_input, sig_b64))
}

pub fn verify_session_token(token: &str, secret: &str) -> Option<SessionClaims> {
    let mut parts = token.split('.');
    let header_b64 = parts.next()?;
    let payload_b64 = parts.next()?;
    let sig_b64 = parts.next()?;
    if parts.next().is_some() {
        return None;
    }

    let signing_input = format!("{}.{}", header_b64, payload_b64);
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).ok()?;
    mac.update(signing_input.as_bytes());
    let expected_sig = mac.finalize().into_bytes();
    let provided_sig = URL_SAFE_NO_PAD.decode(sig_b64).ok()?;

    if expected_sig.len() != provided_sig.len() {
        return None;
    }
    if !bool::from(expected_sig.as_slice().ct_eq(provided_sig.as_slice())) {
        return None;
    }

    let payload_bytes = URL_SAFE_NO_PAD.decode(payload_b64).ok()?;
    let claims: SessionClaims = serde_json::from_slice(&payload_bytes).ok()?;
    if claims.exp < Utc::now().timestamp() {
        return None;
    }
    Some(claims)
}

pub fn build_session_cookie(token: String, config: &AppConfig) -> Cookie<'static> {
    Cookie::build((SESSION_COOKIE_NAME, token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(config.secure_cookies)
        .max_age(time::Duration::seconds(SESSION_TTL_SECS))
        .build()
}

pub fn build_logout_cookie(config: &AppConfig) -> Cookie<'static> {
    Cookie::build((SESSION_COOKIE_NAME, ""))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(config.secure_cookies)
        .max_age(time::Duration::seconds(0))
        .build()
}

// ============================================================================
// AXUM AUTH EXTRACTORS
// ============================================================================

#[derive(Debug, Clone)]
pub struct OptionalAuth(pub Option<SessionClaims>);

#[derive(Debug, Clone)]
pub struct AuthUser(pub SessionClaims);

#[derive(Debug, Clone)]
pub struct AdminUser(#[allow(dead_code)] pub SessionClaims);

impl FromRequestParts<Arc<AppState>> for OptionalAuth {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);
        let claims = jar
            .get(SESSION_COOKIE_NAME)
            .and_then(|c| verify_session_token(c.value(), &state.config.jwt_secret));
        Ok(OptionalAuth(claims))
    }
}

impl FromRequestParts<Arc<AppState>> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let OptionalAuth(maybe) = OptionalAuth::from_request_parts(parts, state).await?;
        match maybe {
            Some(claims) => Ok(AuthUser(claims)),
            None => Err(AppError::Unauthorized(
                "Sesi tidak valid atau telah berakhir. Silakan login kembali.".to_string(),
            )),
        }
    }
}

impl FromRequestParts<Arc<AppState>> for AdminUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let AuthUser(claims) = AuthUser::from_request_parts(parts, state).await?;
        if claims.role != "admin" {
            return Err(AppError::Forbidden(
                "Akses ditolak. Endpoint ini khusus Administrator.".to_string(),
            ));
        }
        Ok(AdminUser(claims))
    }
}

// ============================================================================
// SLIDING-WINDOW RATE LIMITER & AUTOMATED BRUTE-FORCE IP BAN
// ============================================================================

struct RateEntry {
    count: u32,
    window_start: Instant,
}

struct FailEntry {
    failures: u32,
    banned_until: Option<Instant>,
}

pub struct SecurityGuard {
    requests: DashMap<String, RateEntry>,
    login_failures: DashMap<String, FailEntry>,
    limit_per_min: u32,
}

impl SecurityGuard {
    pub fn new(limit_per_min: u32) -> Self {
        Self {
            requests: DashMap::new(),
            login_failures: DashMap::new(),
            limit_per_min,
        }
    }

    pub fn is_banned(&self, ip: &str) -> bool {
        if let Some(entry) = self.login_failures.get(ip) {
            if let Some(until) = entry.banned_until {
                if Instant::now() < until {
                    return true;
                }
            }
        }
        false
    }

    pub fn check_rate_limit(&self, ip: &str) -> bool {
        let now = Instant::now();
        let window = Duration::from_secs(60);
        let mut entry = self.requests.entry(ip.to_string()).or_insert(RateEntry {
            count: 0,
            window_start: now,
        });
        if now.duration_since(entry.window_start) >= window {
            entry.count = 1;
            entry.window_start = now;
            return true;
        }
        entry.count += 1;
        entry.count <= self.limit_per_min
    }

    pub fn record_login_failure(&self, ip: &str) {
        let mut entry = self
            .login_failures
            .entry(ip.to_string())
            .or_insert(FailEntry {
                failures: 0,
                banned_until: None,
            });
        entry.failures += 1;
        if entry.failures >= MAX_LOGIN_FAILURES {
            entry.banned_until = Some(Instant::now() + Duration::from_secs(BAN_DURATION_SECS));
        }
    }

    pub fn clear_login_failures(&self, ip: &str) {
        self.login_failures.remove(ip);
    }
}

pub fn extract_client_ip(headers: &axum::http::HeaderMap) -> String {
    if let Some(cf) = headers.get("cf-connecting-ip").and_then(|v| v.to_str().ok()) {
        let clean = cf.trim();
        if !clean.is_empty() {
            return clean.to_string();
        }
    }
    if let Some(xff) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
        if let Some(first) = xff.split(',').next() {
            let clean = first.trim();
            if !clean.is_empty() {
                return clean.to_string();
            }
        }
    }
    "127.0.0.1".to_string()
}

pub async fn security_middleware(
    State(state): State<Arc<AppState>>,
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path().to_string();
    let is_static = path.starts_with("/static/") || path.starts_with("/img/");

    if !is_static {
        let ip = extract_client_ip(req.headers());
        if state.security.is_banned(&ip) {
            return (
                StatusCode::FORBIDDEN,
                Json(json!({
                    "success": false,
                    "message": "Akses dibatasi sementara karena terlalu banyak percobaan gagal."
                })),
            )
                .into_response();
        }

        if path.starts_with("/api/") && !state.security.check_rate_limit(&ip) {
            return (
                StatusCode::TOO_MANY_REQUESTS,
                Json(json!({
                    "success": false,
                    "message": "Terlalu banyak permintaan. Silakan tunggu sebentar dan coba kembali."
                })),
            )
                .into_response();
        }
    }

    let mut response = next.run(req).await;
    let headers = response.headers_mut();

    headers.insert(
        header::STRICT_TRANSPORT_SECURITY,
        HeaderValue::from_static("max-age=63072000; includeSubDomains; preload"),
    );
    headers.insert(
        header::X_FRAME_OPTIONS,
        HeaderValue::from_static("DENY"),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        header::HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'self'; script-src 'self' https://unpkg.com; style-src 'self' 'unsafe-inline' https://fonts.googleapis.com; font-src 'self' https://fonts.gstatic.com data:; img-src 'self' https: data:; connect-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'self'",
        ),
    );

    response
}
