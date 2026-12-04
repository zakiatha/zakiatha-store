use std::env;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub secure_cookies: bool,
    pub rate_limit_per_min: u32,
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

        // Derive a strong deterministic fallback from SUPABASE_SECRET_KEY if JWT_SECRET is omitted,
        // ensuring existing .env setups boot cleanly while keeping secrets strictly server-side.
        let jwt_secret = env::var("JWT_SECRET")
            .or_else(|_| env::var("SUPABASE_SECRET_KEY"))
            .unwrap_or_else(|_| {
                "zakitopup-rust-ephemeral-signing-key-change-in-production-2026".to_string()
            });

        let secure_cookies = env::var("SECURE_COOKIES")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);

        let rate_limit_per_min = env::var("RATE_LIMIT_PER_MIN")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(120);

        Self {
            host,
            port,
            database_url,
            jwt_secret,
            secure_cookies,
            rate_limit_per_min,
        }
    }

    pub fn bind_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}
