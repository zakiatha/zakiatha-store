use std::{
    net::SocketAddr,
    sync::Arc,
    time::{Duration, Instant},
};

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    extract::{ConnectInfo, FromRequestParts, Request, State},
    http::{header, request::Parts, HeaderValue, Method, StatusCode},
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

use crate::{config::AppConfig, db::repo, error::AppError, state::AppState};

pub const SESSION_COOKIE_NAME: &str = "zakitopup_session";
const SESSION_TTL_SECS: i64 = 24 * 60 * 60; // Hardened: 24 hours instead of 7 days
const LEGACY_SHA256_SALT: &str = "zaki_store_sec_2026_";
const MAX_LOGIN_FAILURES: u32 = 10;
const BAN_DURATION_SECS: u64 = 15 * 60; // 15 minutes
const MAX_TRACKED_KEYS: usize = 10_000;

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
// SIGNED HS256 JWT SESSION COOKIE (STRICT HEADER CHECK + REVOCATION)
// ============================================================================

#[derive(Debug, Deserialize)]
struct JwtHeader {
    alg: String,
    typ: Option<String>,
}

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

    // Explicitly validate JWT header to prevent algorithm confusion / alg:none tampering
    let header_bytes = URL_SAFE_NO_PAD.decode(header_b64).ok()?;
    let hdr: JwtHeader = serde_json::from_slice(&header_bytes).ok()?;
    if hdr.alg != "HS256" {
        return None;
    }
    if let Some(typ) = hdr.typ {
        if !typ.eq_ignore_ascii_case("JWT") {
            return None;
        }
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
    let now = Utc::now().timestamp();
    if claims.exp < now || claims.iat > now + 60 {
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
// AXUM AUTH EXTRACTORS (WITH REVOCATION & FRESH DB ROLE CHECK)
// ============================================================================

#[derive(Debug, Clone)]
pub struct OptionalAuth(pub Option<SessionClaims>);

#[derive(Debug, Clone)]
pub struct AuthUser(pub SessionClaims);

#[derive(Debug, Clone)]
pub struct AdminUser(#[allow(dead_code)] pub SessionClaims);

/// Extracts client IP safely in both standard Axum (`ConnectInfo<SocketAddr>`) and Vercel serverless runtimes.
#[derive(Debug, Clone)]
pub struct ClientIp(pub String);

impl FromRequestParts<Arc<AppState>> for ClientIp {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let peer_addr = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|c| c.0);
        let ip = resolve_client_ip(&parts.headers, peer_addr, state.config.trust_proxy);
        Ok(ClientIp(ip))
    }
}

impl FromRequestParts<Arc<AppState>> for OptionalAuth {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);
        let maybe_cookie = jar.get(SESSION_COOKIE_NAME).map(|c| c.value().to_string());
        let claims = match maybe_cookie {
            Some(raw_token) => {
                if state.security.is_token_revoked(&raw_token) {
                    None
                } else {
                    verify_session_token(&raw_token, &state.config.jwt_secret).filter(|c| {
                        !state
                            .security
                            .is_user_token_invalidated(&c.sub, c.iat)
                    })
                }
            }
            None => None,
        };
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

        // Fresh database verification: ensures demoted or deleted admin accounts lose access immediately.
        let db_user = repo::get_user_by_username(&state.db, &claims.sub).await?;
        match db_user {
            Some(u) if u.role == "admin" => Ok(AdminUser(claims)),
            _ => Err(AppError::Forbidden(
                "Akses Administrator tidak lagi aktif untuk akun ini.".to_string(),
            )),
        }
    }
}

// ============================================================================
// BOUNDED RATE LIMITER, ACCOUNT LOCKOUT & TOKEN REVOCATION STORE
// ============================================================================

struct RateEntry {
    count: u32,
    window_start: Instant,
}

struct FailEntry {
    failures: u32,
    banned_until: Option<Instant>,
    last_seen: Instant,
}

pub struct SecurityGuard {
    requests: DashMap<String, RateEntry>,
    login_failures: DashMap<String, FailEntry>,
    revoked_tokens: DashMap<String, i64>,
    user_revoked_before: DashMap<String, i64>,
    limit_per_min: u32,
}

impl SecurityGuard {
    pub fn new(limit_per_min: u32) -> Self {
        Self {
            requests: DashMap::new(),
            login_failures: DashMap::new(),
            revoked_tokens: DashMap::new(),
            user_revoked_before: DashMap::new(),
            limit_per_min,
        }
    }

    fn token_fingerprint(token: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(token.as_bytes());
        hex::encode(hasher.finalize())
    }

    pub fn revoke_token(&self, token: &str, exp: i64) {
        let now = Utc::now().timestamp();
        if self.revoked_tokens.len() > MAX_TRACKED_KEYS {
            self.revoked_tokens.retain(|_, v| *v > now);
        }
        self.revoked_tokens
            .insert(Self::token_fingerprint(token), exp);
    }

    pub fn is_token_revoked(&self, token: &str) -> bool {
        let fp = Self::token_fingerprint(token);
        if let Some(exp) = self.revoked_tokens.get(&fp) {
            return *exp >= Utc::now().timestamp();
        }
        false
    }

    /// Invalidate all tokens issued strictly before now for a given username (password change / account delete).
    pub fn invalidate_user_sessions(&self, username: &str) {
        self.user_revoked_before
            .insert(username.to_lowercase(), Utc::now().timestamp() + 1);
    }

    pub fn is_user_token_invalidated(&self, username: &str, token_iat: i64) -> bool {
        if let Some(cutoff) = self.user_revoked_before.get(&username.to_lowercase()) {
            return token_iat < *cutoff;
        }
        false
    }

    pub fn is_banned(&self, key: &str) -> bool {
        if let Some(entry) = self.login_failures.get(key) {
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

        // Prevent unbounded memory growth from IP rotation floods
        if self.requests.len() > MAX_TRACKED_KEYS {
            self.requests
                .retain(|_, v| now.duration_since(v.window_start) < window);
        }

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

    pub fn record_login_failure(&self, key: &str) {
        let now = Instant::now();
        if self.login_failures.len() > MAX_TRACKED_KEYS {
            self.login_failures.retain(|_, v| {
                now.duration_since(v.last_seen) < Duration::from_secs(BAN_DURATION_SECS)
            });
        }

        let mut entry = self
            .login_failures
            .entry(key.to_string())
            .or_insert(FailEntry {
                failures: 0,
                banned_until: None,
                last_seen: now,
            });
        entry.last_seen = now;
        entry.failures += 1;
        if entry.failures >= MAX_LOGIN_FAILURES {
            entry.banned_until = Some(now + Duration::from_secs(BAN_DURATION_SECS));
        }
    }

    pub fn clear_login_failures(&self, key: &str) {
        self.login_failures.remove(key);
    }
}

/// Extract client IP using authoritative peer SocketAddr by default.
/// Only honors reverse-proxy headers when `TRUST_PROXY=true`.
pub fn resolve_client_ip(
    headers: &axum::http::HeaderMap,
    peer_addr: Option<SocketAddr>,
    trust_proxy: bool,
) -> String {
    if trust_proxy {
        for hdr in ["x-vercel-forwarded-for", "cf-connecting-ip", "x-forwarded-for"] {
            if let Some(val) = headers.get(hdr).and_then(|v| v.to_str().ok()) {
                if let Some(first) = val.split(',').next() {
                    let clean = first.trim();
                    if !clean.is_empty() && clean.len() <= 64 {
                        return clean.to_string();
                    }
                }
            }
        }
    }
    peer_addr
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|| "127.0.0.1".to_string())
}

fn is_state_changing_method(method: &Method) -> bool {
    matches!(
        *method,
        Method::POST | Method::PUT | Method::PATCH | Method::DELETE
    )
}

fn origin_matches_host(origin: &str, host: &str, allowed_origins: &[String]) -> bool {
    let origin_lower = origin.trim().to_lowercase();
    if allowed_origins.iter().any(|a| a == &origin_lower) {
        return true;
    }
    let origin_host = origin_lower
        .strip_prefix("https://")
        .or_else(|| origin_lower.strip_prefix("http://"))
        .unwrap_or(&origin_lower)
        .trim_end_matches('/');
    origin_host == host.trim().to_lowercase()
}

pub async fn security_middleware(
    State(state): State<Arc<AppState>>,
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path().to_string();
    let method = req.method().clone();
    let is_static = path.starts_with("/static/") || path.starts_with("/img/");

    if !is_static {
        let peer_addr = req.extensions().get::<ConnectInfo<SocketAddr>>().map(|c| c.0);
        let ip = resolve_client_ip(req.headers(), peer_addr, state.config.trust_proxy);

        if state.security.is_banned(&format!("ip:{}", ip)) {
            return (
                StatusCode::FORBIDDEN,
                Json(json!({
                    "success": false,
                    "message": "Akses dibatasi sementara karena terlalu banyak percobaan gagal."
                })),
            )
                .into_response();
        }

        if path.starts_with("/api/") {
            if !state.security.check_rate_limit(&ip) {
                return (
                    StatusCode::TOO_MANY_REQUESTS,
                    Json(json!({
                        "success": false,
                        "message": "Terlalu banyak permintaan. Silakan tunggu sebentar dan coba kembali."
                    })),
                )
                    .into_response();
            }

            // CSRF / Same-Origin verification on state-changing API requests
            if is_state_changing_method(&method) {
                if let Some(sec_fetch) = req
                    .headers()
                    .get("sec-fetch-site")
                    .and_then(|v| v.to_str().ok())
                {
                    if sec_fetch.eq_ignore_ascii_case("cross-site") {
                        return (
                            StatusCode::FORBIDDEN,
                            Json(json!({
                                "success": false,
                                "message": "Permintaan lintas-origin (CSRF) ditolak."
                            })),
                        )
                            .into_response();
                    }
                }

                if let Some(origin) = req.headers().get(header::ORIGIN).and_then(|v| v.to_str().ok()) {
                    let host = req
                        .headers()
                        .get(header::HOST)
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or("");
                    if !origin_matches_host(origin, host, &state.config.allowed_origins) {
                        return (
                            StatusCode::FORBIDDEN,
                            Json(json!({
                                "success": false,
                                "message": "Origin permintaan tidak diizinkan."
                            })),
                        )
                            .into_response();
                    }
                }
            }
        }
    }

    let mut response = next.run(req).await;
    let headers = response.headers_mut();

    headers.insert(
        header::STRICT_TRANSPORT_SECURITY,
        HeaderValue::from_static("max-age=63072000; includeSubDomains; preload"),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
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
        HeaderValue::from_static("camera=(), microphone=(), geolocation=(), payment=(), usb=()"),
    );
    headers.insert(
        header::HeaderName::from_static("cross-origin-opener-policy"),
        HeaderValue::from_static("same-origin"),
    );
    headers.insert(
        header::HeaderName::from_static("cross-origin-resource-policy"),
        HeaderValue::from_static("same-origin"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'self'; script-src 'self' https://unpkg.com/lucide@1.88.0/dist/umd/lucide.min.js; style-src 'self' 'unsafe-inline' https://fonts.googleapis.com; font-src 'self' https://fonts.gstatic.com data:; img-src 'self' https: data:; connect-src 'self'; object-src 'none'; frame-ancestors 'none'; base-uri 'self'; form-action 'self'; upgrade-insecure-requests",
        ),
    );

    response
}
