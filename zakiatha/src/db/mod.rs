pub mod local;
pub mod repo;
pub mod seed;

use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::PgPool;
use tracing::{info, warn};

use crate::error::AppResult;
use local::LocalStore;

/// SQLx query helper (cached on Session Mode :5432 for 1-RTT speed).
#[inline]
pub(crate) fn pg_query(
    sql: &str,
) -> sqlx::query::Query<'_, sqlx::Postgres, sqlx::postgres::PgArguments> {
    sqlx::query(sql)
}

/// SQLx scalar query helper (cached on Session Mode :5432 for 1-RTT speed).
#[inline]
pub(crate) fn pg_query_scalar<'q, O>(
    sql: &'q str,
) -> sqlx::query::QueryScalar<'q, sqlx::Postgres, O, sqlx::postgres::PgArguments>
where
    (O,): for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow>,
{
    sqlx::query_scalar(sql)
}

#[derive(Clone)]
pub enum Database {
    Postgres(PgPool),
    Local(Arc<LocalStore>),
}

impl Database {
    pub fn backend_name(&self) -> &'static str {
        match self {
            Database::Postgres(_) => "postgresql-supabase",
            Database::Local(_) => "local-json-fallback",
        }
    }

    pub async fn ping(&self) -> AppResult<()> {
        match self {
            Database::Postgres(pool) => {
                pg_query_scalar::<i32>("SELECT 1")
                    .fetch_one(pool)
                    .await?;
                Ok(())
            }
            Database::Local(_) => Ok(()),
        }
    }
}

pub async fn init_database(database_url: &str) -> AppResult<Database> {
    let candidates: Vec<String> = if database_url.trim().is_empty() {
        Vec::new()
    } else {
        vec![database_url.trim().to_string()]
    };
    init_database_candidates(&candidates).await
}

pub async fn init_database_candidates(candidates: &[String]) -> AppResult<Database> {
    let is_vercel = std::env::var("VERCEL").is_ok();
    let max_attempts = if is_vercel { 3 } else { candidates.len() };

    if !candidates.is_empty() {
        for (idx, raw_url) in candidates.iter().take(max_attempts).enumerate() {
            let cleaned = sanitize_postgres_url(raw_url);
            match try_init_postgres(&cleaned, is_vercel).await {
                Ok(pool) => return Ok(Database::Postgres(pool)),
                Err(err) => {
                    warn!(
                        candidate_index = idx,
                        error = %err,
                        "Koneksi PostgreSQL kandidat gagal (cek DATABASE_URL / POSTGRES_URL). Mencoba kandidat berikutnya atau fallback lokal."
                    );
                }
            }
        }
    } else {
        warn!("DATABASE_URL / POSTGRES_URL kosong. Mengaktifkan fallback lokal.");
    }

    let fallback_path = if is_vercel {
        "/tmp/zakitopup-local.json"
    } else {
        "data/zakitopup-local.json"
    };
    let local = LocalStore::open_or_seed(fallback_path)?;
    Ok(Database::Local(Arc::new(local)))
}

/// Strip non-libpq / Vercel-Supabase / Prisma query parameters (`supa`, `pgbouncer`, etc.)
/// that can cause `sqlx::postgres::PgConnectOptions::from_str` or Supavisor startup handshakes to fail.
fn sanitize_postgres_url(raw: &str) -> String {
    let trimmed = raw.trim();
    let Some((base, query)) = trimmed.split_once('?') else {
        if trimmed.contains(".supabase.co") || trimmed.contains(".supabase.com") {
            return format!("{}?sslmode=require", trimmed);
        }
        return trimmed.to_string();
    };

    let mut has_sslmode = false;
    let mut kept: Vec<&str> = Vec::new();
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let key = pair.split('=').next().unwrap_or("").to_ascii_lowercase();
        if matches!(
            key.as_str(),
            "supa" | "pgbouncer" | "connection_limit" | "pool_timeout" | "schema"
        ) {
            continue;
        }
        if key == "sslmode" {
            has_sslmode = true;
        }
        kept.push(pair);
    }

    if !has_sslmode && (base.contains(".supabase.co") || base.contains(".supabase.com")) {
        kept.push("sslmode=require");
    }

    if kept.is_empty() {
        base.to_string()
    } else {
        format!("{}?{}", base, kept.join("&"))
    }
}

async fn try_init_postgres(database_url: &str, is_vercel: bool) -> AppResult<PgPool> {
    let is_tx_pooler = database_url.contains(":6543/");
    let options = PgConnectOptions::from_str(database_url)?
        .statement_cache_capacity(if is_tx_pooler { 0 } else { 64 });

    // CRITICAL for Vercel Serverless + Supabase Free Tier Session Mode (pool_size: 15):
    // Keep max_connections=1 per Lambda + 5s idle_timeout + 45s max_lifetime so each Lambda
    // holds at most 1 session slot and returns it immediately after serving a request.
    let max_conns = if is_vercel { 1 } else { 10 };
    let acquire_secs = if is_vercel { 4 } else { 8 };

    let pool = PgPoolOptions::new()
        .max_connections(max_conns)
        .min_connections(0)
        .idle_timeout(Duration::from_secs(if is_vercel { 5 } else { 300 }))
        .max_lifetime(Duration::from_secs(if is_vercel { 45 } else { 1800 }))
        .acquire_timeout(Duration::from_secs(acquire_secs))
        .connect_with(options)
        .await?;

    info!(
        mode = if is_tx_pooler { "transaction-pooler-6543" } else { "session-mode-5432-lean" },
        max_conns = max_conns,
        "PostgreSQL connection pool initialized"
    );

    // Fast-path cold start: avoid 130+ sequential DDL/seed WAN round-trips on every serverless invocation.
    let schema_ready: bool = pg_query_scalar(
        "SELECT to_regclass('public.users') IS NOT NULL \
         AND to_regclass('public.games') IS NOT NULL \
         AND to_regclass('public.products') IS NOT NULL \
         AND to_regclass('public.transactions') IS NOT NULL \
         AND to_regclass('public.payment_methods') IS NOT NULL \
         AND to_regclass('public.vouchers') IS NOT NULL \
         AND to_regclass('public.api_config') IS NOT NULL \
         AND to_regclass('public.api_logs') IS NOT NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap_or(false);

    if !schema_ready {
        ensure_schema(&pool).await?;
    }

    let data_seeded: bool = pg_query_scalar(
        "SELECT EXISTS (SELECT 1 FROM games LIMIT 1) \
         AND EXISTS (SELECT 1 FROM products LIMIT 1) \
         AND EXISTS (SELECT 1 FROM payment_methods LIMIT 1)",
    )
    .fetch_one(&pool)
    .await
    .unwrap_or(false);

    if !data_seeded {
        seed::seed_if_needed(&pool).await?;
    }

    Ok(pool)
}

async fn ensure_schema(pool: &PgPool) -> AppResult<()> {
    let statements = [
        r#"
        CREATE TABLE IF NOT EXISTS users (
            username VARCHAR PRIMARY KEY,
            gmail VARCHAR UNIQUE NOT NULL,
            phone VARCHAR,
            password VARCHAR NOT NULL,
            role VARCHAR DEFAULT 'user',
            points INT DEFAULT 0,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
        )
        "#,
        r#"
        CREATE TABLE IF NOT EXISTS games (
            id VARCHAR PRIMARY KEY,
            name VARCHAR NOT NULL,
            slug VARCHAR UNIQUE NOT NULL,
            category VARCHAR NOT NULL,
            logo VARCHAR,
            banner VARCHAR,
            description TEXT,
            fields JSONB,
            is_active BOOLEAN DEFAULT TRUE,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
        )
        "#,
        r#"
        CREATE TABLE IF NOT EXISTS products (
            id VARCHAR PRIMARY KEY,
            game_id VARCHAR REFERENCES games(id) ON DELETE CASCADE,
            name VARCHAR NOT NULL,
            price INT NOT NULL,
            original_price INT,
            is_popular BOOLEAN DEFAULT FALSE,
            is_active BOOLEAN DEFAULT TRUE,
            buyer_sku_code VARCHAR,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
        )
        "#,
        r#"
        CREATE TABLE IF NOT EXISTS vouchers (
            id VARCHAR PRIMARY KEY,
            code VARCHAR UNIQUE NOT NULL,
            type VARCHAR NOT NULL,
            value INT NOT NULL,
            max_usage INT DEFAULT 100,
            usage_count INT DEFAULT 0,
            is_active BOOLEAN DEFAULT TRUE,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
        )
        "#,
        r#"
        CREATE TABLE IF NOT EXISTS payment_methods (
            id VARCHAR PRIMARY KEY,
            name VARCHAR NOT NULL,
            code VARCHAR UNIQUE NOT NULL,
            type VARCHAR NOT NULL,
            fee_type VARCHAR DEFAULT 'flat',
            fee_value DOUBLE PRECISION DEFAULT 0,
            info VARCHAR,
            is_active BOOLEAN DEFAULT TRUE,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
        )
        "#,
        r#"
        ALTER TABLE payment_methods
        ALTER COLUMN fee_value TYPE DOUBLE PRECISION USING fee_value::DOUBLE PRECISION
        "#,
        r#"
        CREATE TABLE IF NOT EXISTS transactions (
            id VARCHAR PRIMARY KEY,
            invoice_id VARCHAR UNIQUE NOT NULL,
            username VARCHAR REFERENCES users(username) ON DELETE SET NULL,
            whatsapp VARCHAR NOT NULL,
            account_data JSONB NOT NULL,
            product_id VARCHAR REFERENCES products(id) ON DELETE CASCADE,
            base_price INT NOT NULL,
            total_amount INT NOT NULL,
            points_earned INT DEFAULT 0,
            points_used INT DEFAULT 0,
            payment_method_id VARCHAR REFERENCES payment_methods(id) ON DELETE SET NULL,
            voucher_code VARCHAR,
            status VARCHAR DEFAULT 'PENDING',
            status_history JSONB,
            purchase_note TEXT,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
        )
        "#,
        r#"ALTER TABLE transactions ADD COLUMN IF NOT EXISTS admin_fee INT DEFAULT 0"#,
        r#"ALTER TABLE transactions ADD COLUMN IF NOT EXISTS discount_amount INT DEFAULT 0"#,
        r#"
        CREATE TABLE IF NOT EXISTS api_config (
            id INT PRIMARY KEY CHECK (id = 1) DEFAULT 1,
            api_url VARCHAR,
            api_key VARCHAR,
            secret_key VARCHAR,
            balance BIGINT DEFAULT 7500000,
            provider_name VARCHAR DEFAULT 'Digiflazz'
        )
        "#,
        r#"ALTER TABLE api_config ALTER COLUMN balance TYPE BIGINT USING balance::BIGINT"#,
        r#"
        CREATE TABLE IF NOT EXISTS api_logs (
            id SERIAL PRIMARY KEY,
            timestamp TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            action VARCHAR,
            request TEXT,
            response TEXT
        )
        "#,
        "CREATE INDEX IF NOT EXISTS idx_products_game_id ON products(game_id)",
        "CREATE INDEX IF NOT EXISTS idx_transactions_username ON transactions(username)",
        "CREATE INDEX IF NOT EXISTS idx_transactions_invoice_id ON transactions(invoice_id)",
        "CREATE INDEX IF NOT EXISTS idx_games_slug ON games(slug)",
        "CREATE INDEX IF NOT EXISTS idx_vouchers_code ON vouchers(code)",
    ];

    for sql in statements {
        pg_query(sql).execute(pool).await?;
    }

    info!("Database schema verified and migrated");
    Ok(())
}
