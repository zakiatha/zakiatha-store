use std::env;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use rand::RngCore;
use tracing::warn;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub database_urls: Vec<String>,
    pub jwt_secret: String,
    pub secure_cookies: bool,
    pub trust_proxy: bool,
    pub enable_payment_simulator: bool,
    pub rate_limit_per_min: u32,
    pub allowed_origins: Vec<String>,
    pub is_vercel: bool,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let _ = dotenvy::dotenv();

        let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port = env::var("PORT")
            .ok()
            .and_then(|p| p.parse::<u16>().ok())
            .unwrap_or(3000);

        let is_vercel = env::var("VERCEL").is_ok();
        let is_production = env::var("APP_ENV")
            .map(|v| v.eq_ignore_ascii_case("production") || v.eq_ignore_ascii_case("prod"))
            .unwrap_or(false);

        // Support both standard DATABASE_URL and Vercel's Supabase integration env vars.
        // CRITICAL for SQLx 0.8 + Supabase Supavisor on Vercel:
        // - Port 6543 (Transaction Mode) breaks SQLx extended-query protocol on parameterized queries
        //   (`42P05` with persistent=true, or `26000 unnamed prepared statement does not exist` with persistent=false).
        // - IPv4 Supavisor Session Mode (`*.pooler.supabase.com:5432`) 100% supports SQLx prepared statements,
        //   and pairing it with `max_connections(1)` + `idle_timeout(5s)` prevents `EMAXCONNSESSION (pool_size: 15)`.
        let mut raw_env_urls: Vec<String> = Vec::new();
        for key in [
            "DATABASE_URL",
            "POSTGRES_URL",
            "POSTGRES_URL_NON_POOLING",
            "POSTGRES_PRISMA_URL",
            "SUPABASE_DB_URL",
        ] {
            if let Ok(val) = env::var(key) {
                let trimmed = val.trim().to_string();
                if !trimmed.is_empty() && !raw_env_urls.contains(&trimmed) {
                    raw_env_urls.push(trimmed);
                }
            }
        }

        let mut session_pooler_urls: Vec<String> = Vec::new();
        let mut other_urls: Vec<String> = Vec::new();
        let mut tx_pooler_urls: Vec<String> = Vec::new();

        for url in raw_env_urls {
            if url.contains(".pooler.supabase.com:6543/") {
                let session_url =
                    url.replacen(".pooler.supabase.com:6543/", ".pooler.supabase.com:5432/", 1);
                if !session_pooler_urls.contains(&session_url) {
                    session_pooler_urls.push(session_url);
                }
                if !tx_pooler_urls.contains(&url) {
                    tx_pooler_urls.push(url);
                }
            } else if url.contains(".pooler.supabase.com:5432/") {
                if !session_pooler_urls.contains(&url) {
                    session_pooler_urls.push(url);
                }
            } else if !other_urls.contains(&url) {
                other_urls.push(url);
            }
        }

        let mut database_urls: Vec<String> = Vec::new();
        for url in session_pooler_urls
            .into_iter()
            .chain(other_urls.into_iter())
            .chain(tx_pooler_urls.into_iter())
        {
            if !database_urls.contains(&url) {
                database_urls.push(url);
            }
        }
        let database_url = database_urls.first().cloned().unwrap_or_default();

        // Never hardcode a fallback secret literal in source code.
        let jwt_secret = match env::var("JWT_SECRET")
            .ok()
            .filter(|s| s.trim().len() >= 24)
            .or_else(|| {
                env::var("SUPABASE_JWT_SECRET")
                    .ok()
                    .filter(|s| s.trim().len() >= 24)
            })
            .or_else(|| {
                env::var("SUPABASE_SECRET_KEY")
                    .ok()
                    .filter(|s| s.trim().len() >= 24)
            })
            .or_else(|| {
                env::var("SUPABASE_SERVICE_ROLE_KEY")
                    .ok()
                    .filter(|s| s.trim().len() >= 24)
            }) {
            Some(secret) => secret,
            None => {
                if is_production && !is_vercel {
                    panic!("JWT_SECRET (minimal 24 karakter) wajib diatur saat APP_ENV=production!");
                }
                let mut key = [0u8; 32];
                rand::rngs::OsRng.fill_bytes(&mut key);
                warn!("JWT_SECRET tidak diatur; menggunakan kunci acak CSPRNG sementara untuk proses ini.");
                URL_SAFE_NO_PAD.encode(key)
            }
        };

        let secure_cookies = env::var("SECURE_COOKIES")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(is_production || is_vercel);

        let trust_proxy = env::var("TRUST_PROXY")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(is_vercel);

        let enable_payment_simulator = env::var("ENABLE_PAYMENT_SIMULATOR")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);

        let rate_limit_per_min = env::var("RATE_LIMIT_PER_MIN")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(90);

        let mut allowed_origins: Vec<String> = env::var("ALLOWED_ORIGINS")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .collect();

        for vercel_host_var in ["VERCEL_URL", "VERCEL_PROJECT_PRODUCTION_URL", "VERCEL_BRANCH_URL"] {
            if let Ok(h) = env::var(vercel_host_var) {
                let clean = h.trim().to_lowercase();
                if !clean.is_empty() {
                    let origin = if clean.starts_with("http") {
                        clean
                    } else {
                        format!("https://{}", clean)
                    };
                    if !allowed_origins.contains(&origin) {
                        allowed_origins.push(origin);
                    }
                }
            }
        }

        Self {
            host,
            port,
            database_url,
            database_urls,
            jwt_secret,
            secure_cookies,
            trust_proxy,
            enable_payment_simulator,
            rate_limit_per_min,
            allowed_origins,
            is_vercel,
        }
    }

    pub fn bind_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}
