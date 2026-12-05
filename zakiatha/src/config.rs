use std::env;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use rand::RngCore;
use tracing::warn;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub secure_cookies: bool,
    pub trust_proxy: bool,
    pub enable_payment_simulator: bool,
    pub rate_limit_per_min: u32,
    pub allowed_origins: Vec<String>,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let _ = dotenvy::dotenv();

        let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port = env::var("PORT")
            .ok()
            .and_then(|p| p.parse::<u16>().ok())
            .unwrap_or(3000);

        let database_url = env::var("DATABASE_URL")
            .expect("DATABASE_URL harus diatur di file .env atau environment variable");

        let is_production = env::var("APP_ENV")
            .map(|v| v.eq_ignore_ascii_case("production") || v.eq_ignore_ascii_case("prod"))
            .unwrap_or(false);

        // Never use a hardcoded secret literal in source code.
        // Prefer JWT_SECRET, then SUPABASE_SECRET_KEY, otherwise generate a fresh 32-byte CSPRNG key.
        let jwt_secret = match env::var("JWT_SECRET")
            .ok()
            .filter(|s| s.trim().len() >= 24)
            .or_else(|| {
                env::var("SUPABASE_SECRET_KEY")
                    .ok()
                    .filter(|s| s.trim().len() >= 24)
            }) {
            Some(secret) => secret,
            None => {
                if is_production {
                    panic!("JWT_SECRET (minimal 24 karakter) wajib diatur saat APP_ENV=production!");
                }
                let mut key = [0u8; 32];
                rand::rngs::OsRng.fill_bytes(&mut key);
                warn!("JWT_SECRET tidak diatur; menggunakan kunci acak CSPRNG sementara untuk sesi proses ini.");
                URL_SAFE_NO_PAD.encode(key)
            }
        };

        let secure_cookies = env::var("SECURE_COOKIES")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(is_production);

        let trust_proxy = env::var("TRUST_PROXY")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);

        // Payment simulator is strictly OFF by default for security.
        let enable_payment_simulator = env::var("ENABLE_PAYMENT_SIMULATOR")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);

        let rate_limit_per_min = env::var("RATE_LIMIT_PER_MIN")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(90);

        let allowed_origins = env::var("ALLOWED_ORIGINS")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .collect();

        Self {
            host,
            port,
            database_url,
            jwt_secret,
            secure_cookies,
            trust_proxy,
            enable_payment_simulator,
            rate_limit_per_min,
            allowed_origins,
        }
    }

    pub fn bind_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}
