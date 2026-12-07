use super::Database;
use crate::{error::AppResult, models::*};

pub async fn get_user_by_username(db: &Database, username: &str) -> AppResult<Option<User>> {
    match db {
        Database::Postgres(pool) => pg::get_user_by_username(pool, username).await,
        Database::Local(store) => Ok(store.get_user_by_username(username)),
    }
}

pub async fn list_users(db: &Database) -> AppResult<Vec<UserPublic>> {
    match db {
        Database::Postgres(pool) => pg::list_users(pool).await,
        Database::Local(store) => Ok(store.list_users()),
    }
}

pub async fn authenticate_user(db: &Database, identifier: &str, password: &str) -> AppResult<User> {
    match db {
        Database::Postgres(pool) => pg::authenticate_user(pool, identifier, password).await,
        Database::Local(store) => store.authenticate_user(identifier, password),
    }
}

pub async fn register_user(db: &Database, req: &RegisterRequest) -> AppResult<User> {
    match db {
        Database::Postgres(pool) => pg::register_user(pool, req).await,
        Database::Local(store) => store.register_user(req),
    }
}

pub async fn update_user_profile(
    db: &Database,
    current_username: &str,
    req: &UpdateProfileRequest,
) -> AppResult<User> {
    match db {
        Database::Postgres(pool) => pg::update_user_profile(pool, current_username, req).await,
        Database::Local(store) => store.update_user_profile(current_username, req),
    }
}

pub async fn change_user_password(
    db: &Database,
    username: &str,
    req: &ChangePasswordRequest,
) -> AppResult<()> {
    match db {
        Database::Postgres(pool) => pg::change_user_password(pool, username, req).await,
        Database::Local(store) => store.change_user_password(username, req),
    }
}

pub async fn delete_user_account(db: &Database, username: &str) -> AppResult<()> {
    match db {
        Database::Postgres(pool) => pg::delete_user_account(pool, username).await,
        Database::Local(store) => store.delete_user_account(username),
    }
}

pub async fn admin_set_user_points(
    db: &Database,
    username: &str,
    points: i32,
) -> AppResult<UserPublic> {
    match db {
        Database::Postgres(pool) => pg::admin_set_user_points(pool, username, points).await,
        Database::Local(store) => store.admin_set_user_points(username, points),
    }
}

pub async fn list_games(db: &Database, include_inactive: bool) -> AppResult<Vec<Game>> {
    match db {
        Database::Postgres(pool) => pg::list_games(pool, include_inactive).await,
        Database::Local(store) => Ok(store.list_games(include_inactive)),
    }
}

pub async fn list_games_with_min_price(db: &Database) -> AppResult<Vec<GameWithMinPrice>> {
    match db {
        Database::Postgres(pool) => pg::list_games_with_min_price(pool).await,
        Database::Local(store) => Ok(store.list_games_with_min_price()),
    }
}

pub async fn get_game_by_slug(db: &Database, slug: &str) -> AppResult<Option<Game>> {
    match db {
        Database::Postgres(pool) => pg::get_game_by_slug(pool, slug).await,
        Database::Local(store) => Ok(store.get_game_by_slug(slug)),
    }
}

pub async fn save_game(db: &Database, req: &SaveGameRequest) -> AppResult<Game> {
    match db {
        Database::Postgres(pool) => pg::save_game(pool, req).await,
        Database::Local(store) => store.save_game(req),
    }
}

pub async fn toggle_game_active(db: &Database, id: &str, is_active: bool) -> AppResult<Game> {
    match db {
        Database::Postgres(pool) => pg::toggle_game_active(pool, id, is_active).await,
        Database::Local(store) => store.toggle_game_active(id, is_active),
    }
}

pub async fn delete_game(db: &Database, id: &str) -> AppResult<()> {
    match db {
        Database::Postgres(pool) => pg::delete_game(pool, id).await,
        Database::Local(store) => {
            store.delete_game(id);
            Ok(())
        }
    }
}

pub async fn list_products_by_game(
    db: &Database,
    game_id: &str,
    include_inactive: bool,
) -> AppResult<Vec<Product>> {
    match db {
        Database::Postgres(pool) => pg::list_products_by_game(pool, game_id, include_inactive).await,
        Database::Local(store) => Ok(store.list_products_by_game(game_id, include_inactive)),
    }
}

pub async fn list_all_products(db: &Database) -> AppResult<Vec<Product>> {
    match db {
        Database::Postgres(pool) => pg::list_all_products(pool).await,
        Database::Local(store) => Ok(store.list_all_products()),
    }
}

pub async fn save_product(db: &Database, req: &SaveProductRequest) -> AppResult<Product> {
    match db {
        Database::Postgres(pool) => pg::save_product(pool, req).await,
        Database::Local(store) => store.save_product(req),
    }
}

pub async fn toggle_product_active(db: &Database, id: &str, is_active: bool) -> AppResult<Product> {
    match db {
        Database::Postgres(pool) => pg::toggle_product_active(pool, id, is_active).await,
        Database::Local(store) => store.toggle_product_active(id, is_active),
    }
}

pub async fn delete_product(db: &Database, id: &str) -> AppResult<()> {
    match db {
        Database::Postgres(pool) => pg::delete_product(pool, id).await,
        Database::Local(store) => {
            store.delete_product(id);
            Ok(())
        }
    }
}

pub async fn list_payment_methods(
    db: &Database,
    include_inactive: bool,
) -> AppResult<Vec<PaymentMethod>> {
    match db {
        Database::Postgres(pool) => pg::list_payment_methods(pool, include_inactive).await,
        Database::Local(store) => Ok(store.list_payment_methods(include_inactive)),
    }
}

pub async fn save_payment_method(
    db: &Database,
    req: &SavePaymentRequest,
) -> AppResult<PaymentMethod> {
    match db {
        Database::Postgres(pool) => pg::save_payment_method(pool, req).await,
        Database::Local(store) => store.save_payment_method(req),
    }
}

pub async fn toggle_payment_active(
    db: &Database,
    id: &str,
    is_active: bool,
) -> AppResult<PaymentMethod> {
    match db {
        Database::Postgres(pool) => pg::toggle_payment_active(pool, id, is_active).await,
        Database::Local(store) => store.toggle_payment_active(id, is_active),
    }
}

pub async fn list_vouchers(db: &Database) -> AppResult<Vec<Voucher>> {
    match db {
        Database::Postgres(pool) => pg::list_vouchers(pool).await,
        Database::Local(store) => Ok(store.list_vouchers()),
    }
}

pub async fn check_voucher_code(db: &Database, raw_code: &str) -> AppResult<Voucher> {
    match db {
        Database::Postgres(pool) => pg::check_voucher_code(pool, raw_code).await,
        Database::Local(store) => store.check_voucher_code(raw_code),
    }
}

pub async fn save_voucher(db: &Database, req: &SaveVoucherRequest) -> AppResult<Voucher> {
    match db {
        Database::Postgres(pool) => pg::save_voucher(pool, req).await,
        Database::Local(store) => store.save_voucher(req),
    }
}

pub async fn delete_voucher(db: &Database, id: &str) -> AppResult<()> {
    match db {
        Database::Postgres(pool) => pg::delete_voucher(pool, id).await,
        Database::Local(store) => {
            store.delete_voucher(id);
            Ok(())
        }
    }
}

pub async fn create_transaction(
    db: &Database,
    req: &CreateOrderRequest,
    authenticated_username: Option<&str>,
) -> AppResult<TransactionDetail> {
    match db {
        Database::Postgres(pool) => pg::create_transaction(pool, req, authenticated_username).await,
        Database::Local(store) => store.create_transaction(req, authenticated_username),
    }
}

pub async fn get_transaction_by_invoice(
    db: &Database,
    id_or_invoice: &str,
) -> AppResult<Option<TransactionDetail>> {
    match db {
        Database::Postgres(pool) => pg::get_transaction_by_invoice(pool, id_or_invoice).await,
        Database::Local(store) => Ok(store.get_transaction_by_invoice(id_or_invoice)),
    }
}

pub async fn list_transactions(db: &Database) -> AppResult<Vec<TransactionDetail>> {
    match db {
        Database::Postgres(pool) => pg::list_transactions(pool).await,
        Database::Local(store) => Ok(store.list_transactions()),
    }
}

pub async fn list_user_transactions(
    db: &Database,
    username: &str,
) -> AppResult<Vec<TransactionDetail>> {
    match db {
        Database::Postgres(pool) => pg::list_user_transactions(pool, username).await,
        Database::Local(store) => Ok(store.list_user_transactions(username)),
    }
}

pub async fn search_transactions(db: &Database, query: &str) -> AppResult<Vec<TransactionDetail>> {
    match db {
        Database::Postgres(pool) => pg::search_transactions(pool, query).await,
        Database::Local(store) => Ok(store.search_transactions(query)),
    }
}

pub async fn update_transaction_status(
    db: &Database,
    id_or_invoice: &str,
    new_status: &str,
    note_opt: Option<&str>,
) -> AppResult<TransactionDetail> {
    match db {
        Database::Postgres(pool) => {
            pg::update_transaction_status(pool, id_or_invoice, new_status, note_opt).await
        }
        Database::Local(store) => store.update_transaction_status(id_or_invoice, new_status, note_opt),
    }
}

pub async fn update_transaction_note(
    db: &Database,
    id_or_invoice: &str,
    note: &str,
) -> AppResult<TransactionDetail> {
    match db {
        Database::Postgres(pool) => pg::update_transaction_note(pool, id_or_invoice, note).await,
        Database::Local(store) => store.update_transaction_note(id_or_invoice, note),
    }
}

pub async fn get_dashboard_stats(db: &Database) -> AppResult<DashboardStats> {
    match db {
        Database::Postgres(pool) => pg::get_dashboard_stats(pool).await,
        Database::Local(store) => Ok(store.get_dashboard_stats()),
    }
}

pub async fn get_api_config(db: &Database) -> AppResult<ApiConfig> {
    match db {
        Database::Postgres(pool) => pg::get_api_config(pool).await,
        Database::Local(store) => Ok(store.get_api_config()),
    }
}

pub async fn save_api_config(db: &Database, req: &SaveApiConfigRequest) -> AppResult<ApiConfig> {
    match db {
        Database::Postgres(pool) => pg::save_api_config(pool, req).await,
        Database::Local(store) => Ok(store.save_api_config(req)),
    }
}

pub async fn list_api_logs(db: &Database) -> AppResult<Vec<ApiLog>> {
    match db {
        Database::Postgres(pool) => pg::list_api_logs(pool).await,
        Database::Local(store) => Ok(store.list_api_logs()),
    }
}

pub async fn clear_api_logs(db: &Database) -> AppResult<()> {
    match db {
        Database::Postgres(pool) => pg::clear_api_logs(pool).await,
        Database::Local(store) => {
            store.clear_api_logs();
            Ok(())
        }
    }
}

pub async fn sync_third_party_products(db: &Database) -> AppResult<usize> {
    match db {
        Database::Postgres(pool) => pg::sync_third_party_products(pool).await,
        Database::Local(store) => Ok(store.sync_third_party_products()),
    }
}

// ============================================================================
// PRIMARY POSTGRESQL (SUPABASE SQLX) IMPLEMENTATION
// ============================================================================

mod pg {
    use chrono::{Duration, Utc};
    use serde_json::{json, Value};
    use sqlx::{PgPool, Row};

    use crate::{
        error::{AppError, AppResult},
        models::*,
        security::{hash_password, verify_password},
        utils::{
            generate_invoice_id, generate_short_id, is_valid_email, is_valid_phone,
            is_valid_username, normalize_phone, validate_pulsa_prefix,
        },
    };

    fn map_user(row: &sqlx::postgres::PgRow) -> AppResult<User> {
        Ok(User {
            username: row.try_get("username")?,
            gmail: row.try_get("gmail")?,
            phone: row.try_get("phone")?,
            password: row.try_get("password")?,
            role: row
                .try_get::<Option<String>, _>("role")?
                .unwrap_or_else(|| "user".to_string()),
            points: row.try_get::<Option<i32>, _>("points")?.unwrap_or(0),
            created_at: row
                .try_get::<Option<chrono::DateTime<Utc>>, _>("created_at")?
                .unwrap_or_else(Utc::now),
        })
    }

    fn map_game(row: &sqlx::postgres::PgRow) -> AppResult<Game> {
        let fields_json: Option<Value> = row.try_get("fields")?;
        let fields: Vec<GameField> = fields_json
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();

        Ok(Game {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            slug: row.try_get("slug")?,
            category: row.try_get("category")?,
            logo: row.try_get::<Option<String>, _>("logo")?.unwrap_or_default(),
            banner: row.try_get::<Option<String>, _>("banner")?.unwrap_or_default(),
            description: row
                .try_get::<Option<String>, _>("description")?
                .unwrap_or_default(),
            fields,
            is_active: row.try_get::<Option<bool>, _>("is_active")?.unwrap_or(true),
            created_at: row
                .try_get::<Option<chrono::DateTime<Utc>>, _>("created_at")?
                .unwrap_or_else(Utc::now),
        })
    }

    fn map_product(row: &sqlx::postgres::PgRow) -> AppResult<Product> {
        let price: i32 = row.try_get("price")?;
        let original_price = row
            .try_get::<Option<i32>, _>("original_price")?
            .unwrap_or(price);

        Ok(Product {
            id: row.try_get("id")?,
            game_id: row.try_get("game_id")?,
            name: row.try_get("name")?,
            price,
            original_price,
            is_popular: row.try_get::<Option<bool>, _>("is_popular")?.unwrap_or(false),
            is_active: row.try_get::<Option<bool>, _>("is_active")?.unwrap_or(true),
            buyer_sku_code: row
                .try_get::<Option<String>, _>("buyer_sku_code")?
                .unwrap_or_default(),
            created_at: row
                .try_get::<Option<chrono::DateTime<Utc>>, _>("created_at")?
                .unwrap_or_else(Utc::now),
        })
    }

    fn map_voucher(row: &sqlx::postgres::PgRow) -> AppResult<Voucher> {
        Ok(Voucher {
            id: row.try_get("id")?,
            code: row.try_get("code")?,
            voucher_type: row.try_get("type")?,
            value: row.try_get("value")?,
            max_usage: row.try_get::<Option<i32>, _>("max_usage")?.unwrap_or(100),
            usage_count: row.try_get::<Option<i32>, _>("usage_count")?.unwrap_or(0),
            is_active: row.try_get::<Option<bool>, _>("is_active")?.unwrap_or(true),
            created_at: row
                .try_get::<Option<chrono::DateTime<Utc>>, _>("created_at")?
                .unwrap_or_else(Utc::now),
        })
    }

    fn map_payment(row: &sqlx::postgres::PgRow) -> AppResult<PaymentMethod> {
        Ok(PaymentMethod {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            code: row.try_get("code")?,
            method_type: row.try_get("type")?,
            fee_type: row
                .try_get::<Option<String>, _>("fee_type")?
                .unwrap_or_else(|| "flat".to_string()),
            fee_value: row.try_get::<Option<f64>, _>("fee_value")?.unwrap_or(0.0),
            info: row.try_get::<Option<String>, _>("info")?.unwrap_or_default(),
            is_active: row.try_get::<Option<bool>, _>("is_active")?.unwrap_or(true),
            created_at: row
                .try_get::<Option<chrono::DateTime<Utc>>, _>("created_at")?
                .unwrap_or_else(Utc::now),
        })
    }

    fn map_tx_detail(row: &sqlx::postgres::PgRow) -> AppResult<TransactionDetail> {
        let created_at = row
            .try_get::<Option<chrono::DateTime<Utc>>, _>("created_at")?
            .unwrap_or_else(Utc::now);
        let expires_at = created_at + Duration::hours(24);
        let history_json: Option<Value> = row.try_get("status_history")?;
        let status_history: Vec<StatusHistoryEntry> = history_json
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();

        let base_price: i32 = row.try_get("base_price")?;
        let total_amount: i32 = row.try_get("total_amount")?;
        let points_used: i32 = row.try_get::<Option<i32>, _>("points_used")?.unwrap_or(0);
        let stored_fee: i32 = row.try_get::<Option<i32>, _>("admin_fee")?.unwrap_or(0);
        let discount_amount: i32 = row.try_get::<Option<i32>, _>("discount_amount")?.unwrap_or(0);

        let admin_fee = if stored_fee > 0 {
            stored_fee
        } else {
            (total_amount + points_used + discount_amount - base_price).max(0)
        };

        Ok(TransactionDetail {
            id: row.try_get("id")?,
            invoice_id: row.try_get("invoice_id")?,
            username: row.try_get("username")?,
            whatsapp: row.try_get("whatsapp")?,
            account_data: row.try_get::<Value, _>("account_data")?,
            product_id: row
                .try_get::<Option<String>, _>("product_id")?
                .unwrap_or_default(),
            product_name: row
                .try_get::<Option<String>, _>("product_name")?
                .unwrap_or_else(|| "Produk Dihapus".to_string()),
            game_id: row
                .try_get::<Option<String>, _>("game_id")?
                .unwrap_or_default(),
            game_name: row
                .try_get::<Option<String>, _>("game_name")?
                .unwrap_or_else(|| "Layanan".to_string()),
            game_category: row
                .try_get::<Option<String>, _>("game_category")?
                .unwrap_or_else(|| "mobile".to_string()),
            base_price,
            admin_fee,
            discount_amount,
            total_amount,
            points_earned: row.try_get::<Option<i32>, _>("points_earned")?.unwrap_or(0),
            points_used,
            payment_method_id: row.try_get("payment_method_id")?,
            payment_method_name: row
                .try_get::<Option<String>, _>("payment_method_name")?
                .unwrap_or_else(|| "Metode Pembayaran".to_string()),
            payment_method_code: row
                .try_get::<Option<String>, _>("payment_method_code")?
                .unwrap_or_else(|| "QRIS".to_string()),
            payment_method_type: row
                .try_get::<Option<String>, _>("payment_method_type")?
                .unwrap_or_else(|| "qris".to_string()),
            voucher_code: row.try_get("voucher_code")?,
            status: row
                .try_get::<Option<String>, _>("status")?
                .unwrap_or_else(|| "PENDING".to_string()),
            status_history,
            purchase_note: row
                .try_get::<Option<String>, _>("purchase_note")?
                .unwrap_or_default(),
            created_at,
            expires_at,
        })
    }

    const TX_SELECT_JOIN: &str = r#"
        SELECT
            t.id, t.invoice_id, t.username, t.whatsapp, t.account_data, t.product_id,
            p.name AS product_name, p.game_id AS game_id, g.name AS game_name, g.category AS game_category,
            t.base_price, COALESCE(t.admin_fee, 0) AS admin_fee, COALESCE(t.discount_amount, 0) AS discount_amount,
            t.total_amount, t.points_earned, t.points_used, t.payment_method_id,
            pm.name AS payment_method_name, pm.code AS payment_method_code, pm.type AS payment_method_type,
            t.voucher_code, t.status, t.status_history, t.purchase_note, t.created_at
        FROM transactions t
        LEFT JOIN products p ON p.id = t.product_id
        LEFT JOIN games g ON g.id = p.game_id
        LEFT JOIN payment_methods pm ON pm.id = t.payment_method_id
    "#;

    pub async fn get_user_by_username(pool: &PgPool, username: &str) -> AppResult<Option<User>> {
        let row = crate::db::pg_query(
            "SELECT username, gmail, phone, password, role, points, created_at FROM users WHERE LOWER(username) = LOWER($1)",
        )
        .bind(username)
        .fetch_optional(pool)
        .await?;
        row.as_ref().map(map_user).transpose()
    }

    pub async fn list_users(pool: &PgPool) -> AppResult<Vec<UserPublic>> {
        let rows = crate::db::pg_query(
            "SELECT username, gmail, phone, password, role, points, created_at FROM users ORDER BY created_at DESC",
        )
        .fetch_all(pool)
        .await?;
        rows.iter().map(|r| map_user(r).map(UserPublic::from)).collect()
    }

    pub async fn authenticate_user(pool: &PgPool, identifier: &str, password: &str) -> AppResult<User> {
        let clean = identifier.trim();
        if clean.is_empty() || password.is_empty() {
            return Err(AppError::BadRequest("Username/Email dan password wajib diisi.".into()));
        }
        let row = crate::db::pg_query(
            "SELECT username, gmail, phone, password, role, points, created_at FROM users WHERE LOWER(username) = LOWER($1) OR LOWER(gmail) = LOWER($1) LIMIT 1",
        )
        .bind(clean)
        .fetch_optional(pool)
        .await?;

        let user = match row {
            Some(r) => map_user(&r)?,
            None => return Err(AppError::Unauthorized("Username/Email atau Password salah!".into())),
        };
        let (valid, should_upgrade) = verify_password(password, &user.password);
        if !valid {
            return Err(AppError::Unauthorized("Username/Email atau Password salah!".into()));
        }
        if should_upgrade {
            if let Ok(new_hash) = hash_password(password) {
                let _ = crate::db::pg_query("UPDATE users SET password = $1 WHERE username = $2")
                    .bind(&new_hash)
                    .bind(&user.username)
                    .execute(pool)
                    .await;
            }
        }
        Ok(user)
    }

    pub async fn register_user(pool: &PgPool, req: &RegisterRequest) -> AppResult<User> {
        let username = req.username.trim();
        let gmail = req.gmail.trim().to_lowercase();
        let phone = req.phone.trim();
        if !is_valid_username(username) {
            return Err(AppError::BadRequest("Username hanya boleh berisi huruf, angka, dan garis bawah (3-24 karakter)!".into()));
        }
        if !is_valid_email(&gmail) {
            return Err(AppError::BadRequest("Format email tidak valid!".into()));
        }
        if !is_valid_phone(phone) {
            return Err(AppError::BadRequest("Nomor HP tidak valid (9-16 digit)!".into()));
        }
        if req.password.len() < 6 {
            return Err(AppError::BadRequest("Password minimal 6 karakter!".into()));
        }
        if req.password != req.password_confirm_1 || req.password != req.password_confirm_2 {
            return Err(AppError::BadRequest("Password dan Konfirmasi Ulang (Verifikasi 1 & 2) harus sama!".into()));
        }

        let exists: bool = crate::db::pg_query_scalar(
            "SELECT EXISTS(SELECT 1 FROM users WHERE LOWER(username) = LOWER($1) OR LOWER(gmail) = LOWER($2))",
        )
        .bind(username)
        .bind(&gmail)
        .fetch_one(pool)
        .await?;
        if exists {
            return Err(AppError::Conflict("Username atau Email sudah terdaftar!".into()));
        }

        let password_hash = hash_password(&req.password)?;
        let row = crate::db::pg_query(
            "INSERT INTO users (username, gmail, phone, password, role, points) VALUES ($1, $2, $3, $4, 'user', 0) RETURNING username, gmail, phone, password, role, points, created_at",
        )
        .bind(username)
        .bind(&gmail)
        .bind(phone)
        .bind(&password_hash)
        .fetch_one(pool)
        .await?;
        map_user(&row)
    }

    pub async fn update_user_profile(
        pool: &PgPool,
        current_username: &str,
        req: &UpdateProfileRequest,
    ) -> AppResult<User> {
        let new_username = req.username.trim();
        let new_gmail = req.gmail.trim().to_lowercase();
        let new_phone = req.phone.trim();
        if !is_valid_username(new_username) {
            return Err(AppError::BadRequest("Username hanya boleh berisi huruf, angka, dan garis bawah (3-24 karakter)!".into()));
        }
        if !is_valid_email(&new_gmail) {
            return Err(AppError::BadRequest("Format email tidak valid!".into()));
        }
        if !new_phone.is_empty() && !is_valid_phone(new_phone) {
            return Err(AppError::BadRequest("Nomor HP tidak valid (9-16 digit)!".into()));
        }

        let conflict: bool = crate::db::pg_query_scalar(
            "SELECT EXISTS(SELECT 1 FROM users WHERE LOWER(username) <> LOWER($1) AND (LOWER(username) = LOWER($2) OR LOWER(gmail) = LOWER($3)))",
        )
        .bind(current_username)
        .bind(new_username)
        .bind(&new_gmail)
        .fetch_one(pool)
        .await?;
        if conflict {
            return Err(AppError::Conflict("Username atau Email sudah digunakan oleh akun lain!".into()));
        }

        let mut tx = pool.begin().await?;
        if !current_username.eq_ignore_ascii_case(new_username) {
            let current = crate::db::pg_query(
                "SELECT username, gmail, phone, password, role, points, created_at FROM users WHERE username = $1",
            )
            .bind(current_username)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or_else(|| AppError::NotFound("Pengguna tidak ditemukan.".into()))?;
            let u = map_user(&current)?;

            crate::db::pg_query("UPDATE transactions SET username = NULL WHERE username = $1")
                .bind(&u.username)
                .execute(&mut *tx)
                .await?;
            crate::db::pg_query("DELETE FROM users WHERE username = $1")
                .bind(&u.username)
                .execute(&mut *tx)
                .await?;
            let inserted = crate::db::pg_query(
                "INSERT INTO users (username, gmail, phone, password, role, points, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING username, gmail, phone, password, role, points, created_at",
            )
            .bind(new_username)
            .bind(&new_gmail)
            .bind(new_phone)
            .bind(&u.password)
            .bind(&u.role)
            .bind(u.points)
            .bind(u.created_at)
            .fetch_one(&mut *tx)
            .await?;
            tx.commit().await?;
            return map_user(&inserted);
        }

        let row = crate::db::pg_query(
            "UPDATE users SET gmail = $1, phone = $2 WHERE username = $3 RETURNING username, gmail, phone, password, role, points, created_at",
        )
        .bind(&new_gmail)
        .bind(new_phone)
        .bind(current_username)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::NotFound("Pengguna tidak ditemukan.".into()))?;
        tx.commit().await?;
        map_user(&row)
    }

    pub async fn change_user_password(
        pool: &PgPool,
        username: &str,
        req: &ChangePasswordRequest,
    ) -> AppResult<()> {
        if req.new_password.len() < 6 {
            return Err(AppError::BadRequest("Password baru minimal 6 karakter!".into()));
        }
        if req.new_password != req.confirm_password {
            return Err(AppError::BadRequest("Konfirmasi password baru tidak cocok!".into()));
        }
        let user = get_user_by_username(pool, username)
            .await?
            .ok_or_else(|| AppError::NotFound("Pengguna tidak ditemukan.".into()))?;
        let (valid, _) = verify_password(&req.current_password, &user.password);
        if !valid {
            return Err(AppError::Unauthorized("Password saat ini salah!".into()));
        }
        let new_hash = hash_password(&req.new_password)?;
        crate::db::pg_query("UPDATE users SET password = $1 WHERE username = $2")
            .bind(&new_hash)
            .bind(&user.username)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn delete_user_account(pool: &PgPool, username: &str) -> AppResult<()> {
        let user = get_user_by_username(pool, username)
            .await?
            .ok_or_else(|| AppError::NotFound("Pengguna tidak ditemukan.".into()))?;
        if user.role == "admin" {
            return Err(AppError::Forbidden("Akun Administrator utama tidak dapat dihapus.".into()));
        }
        crate::db::pg_query("DELETE FROM users WHERE username = $1")
            .bind(&user.username)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn admin_set_user_points(
        pool: &PgPool,
        username: &str,
        points: i32,
    ) -> AppResult<UserPublic> {
        if points < 0 {
            return Err(AppError::BadRequest("Poin tidak boleh negatif!".into()));
        }
        let row = crate::db::pg_query(
            "UPDATE users SET points = $1 WHERE LOWER(username) = LOWER($2) RETURNING username, gmail, phone, password, role, points, created_at",
        )
        .bind(points)
        .bind(username)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Pengguna tidak ditemukan.".into()))?;
        Ok(UserPublic::from(map_user(&row)?))
    }

    pub async fn list_games(pool: &PgPool, include_inactive: bool) -> AppResult<Vec<Game>> {
        let sql = if include_inactive {
            "SELECT id, name, slug, category, logo, banner, description, fields, is_active, created_at FROM games ORDER BY name ASC"
        } else {
            "SELECT id, name, slug, category, logo, banner, description, fields, is_active, created_at FROM games WHERE is_active = true ORDER BY name ASC"
        };
        let rows = crate::db::pg_query(sql).fetch_all(pool).await?;
        rows.iter().map(map_game).collect()
    }

    pub async fn list_games_with_min_price(pool: &PgPool) -> AppResult<Vec<GameWithMinPrice>> {
        let rows = crate::db::pg_query(
            r#"
            SELECT
                g.id, g.name, g.slug, g.category, g.logo, g.banner, g.description, g.fields, g.is_active, g.created_at,
                COALESCE(MIN(p.price) FILTER (WHERE p.is_active = true), 0) AS min_price
            FROM games g
            LEFT JOIN products p ON p.game_id = g.id
            WHERE g.is_active = true
            GROUP BY g.id
            ORDER BY g.name ASC
            "#,
        )
        .fetch_all(pool)
        .await?;
        let mut out = Vec::with_capacity(rows.len());
        for row in &rows {
            let game = map_game(row)?;
            let min_price: i64 = row.try_get::<Option<i32>, _>("min_price")?.unwrap_or(0) as i64;
            out.push(GameWithMinPrice { game, min_price });
        }
        Ok(out)
    }

    pub async fn get_game_by_slug(pool: &PgPool, slug: &str) -> AppResult<Option<Game>> {
        let row = crate::db::pg_query(
            "SELECT id, name, slug, category, logo, banner, description, fields, is_active, created_at FROM games WHERE slug = $1",
        )
        .bind(slug)
        .fetch_optional(pool)
        .await?;
        row.as_ref().map(map_game).transpose()
    }

    pub async fn save_game(pool: &PgPool, req: &SaveGameRequest) -> AppResult<Game> {
        let name = req.name.trim();
        let slug = req.slug.trim().to_lowercase();
        let category = req.category.trim().to_lowercase();
        if name.is_empty() || slug.is_empty() {
            return Err(AppError::BadRequest("Nama game dan slug wajib diisi!".into()));
        }
        let id = req
            .id
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| generate_short_id("g"));
        let slug_exists: bool = crate::db::pg_query_scalar(
            "SELECT EXISTS(SELECT 1 FROM games WHERE LOWER(slug) = LOWER($1) AND id <> $2)",
        )
        .bind(&slug)
        .bind(&id)
        .fetch_one(pool)
        .await?;
        if slug_exists {
            return Err(AppError::Conflict(format!("Slug '{}' sudah digunakan game lain!", slug)));
        }
        let fields_json = serde_json::to_value(&req.fields)
            .map_err(|e| AppError::BadRequest(format!("Format fields tidak valid: {}", e)))?;
        let logo = req.logo.clone().unwrap_or_default();
        let is_active = req.is_active.unwrap_or(true);

        let row = crate::db::pg_query(
            r#"
            INSERT INTO games (id, name, slug, category, logo, banner, description, fields, is_active)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            ON CONFLICT (id) DO UPDATE SET
                name = EXCLUDED.name, slug = EXCLUDED.slug, category = EXCLUDED.category,
                logo = CASE WHEN EXCLUDED.logo <> '' THEN EXCLUDED.logo ELSE games.logo END,
                banner = EXCLUDED.banner, description = EXCLUDED.description,
                fields = EXCLUDED.fields, is_active = EXCLUDED.is_active
            RETURNING id, name, slug, category, logo, banner, description, fields, is_active, created_at
            "#,
        )
        .bind(&id)
        .bind(name)
        .bind(&slug)
        .bind(&category)
        .bind(&logo)
        .bind(req.banner.trim())
        .bind(req.description.trim())
        .bind(fields_json)
        .bind(is_active)
        .fetch_one(pool)
        .await?;
        map_game(&row)
    }

    pub async fn toggle_game_active(pool: &PgPool, id: &str, is_active: bool) -> AppResult<Game> {
        let row = crate::db::pg_query(
            "UPDATE games SET is_active = $1 WHERE id = $2 RETURNING id, name, slug, category, logo, banner, description, fields, is_active, created_at",
        )
        .bind(is_active)
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Game tidak ditemukan.".into()))?;
        map_game(&row)
    }

    pub async fn delete_game(pool: &PgPool, id: &str) -> AppResult<()> {
        crate::db::pg_query("DELETE FROM games WHERE id = $1").bind(id).execute(pool).await?;
        Ok(())
    }

    pub async fn list_products_by_game(
        pool: &PgPool,
        game_id: &str,
        include_inactive: bool,
    ) -> AppResult<Vec<Product>> {
        let sql = if include_inactive {
            "SELECT id, game_id, name, price, original_price, is_popular, is_active, buyer_sku_code, created_at FROM products WHERE game_id = $1 ORDER BY price ASC"
        } else {
            "SELECT id, game_id, name, price, original_price, is_popular, is_active, buyer_sku_code, created_at FROM products WHERE game_id = $1 AND is_active = true ORDER BY price ASC"
        };
        let rows = crate::db::pg_query(sql).bind(game_id).fetch_all(pool).await?;
        rows.iter().map(map_product).collect()
    }

    pub async fn list_all_products(pool: &PgPool) -> AppResult<Vec<Product>> {
        let rows = crate::db::pg_query(
            "SELECT id, game_id, name, price, original_price, is_popular, is_active, buyer_sku_code, created_at FROM products ORDER BY game_id ASC, price ASC",
        )
        .fetch_all(pool)
        .await?;
        rows.iter().map(map_product).collect()
    }

    pub async fn save_product(pool: &PgPool, req: &SaveProductRequest) -> AppResult<Product> {
        let name = req.name.trim();
        let sku = req.buyer_sku_code.trim();
        if name.is_empty() || req.price <= 0 {
            return Err(AppError::BadRequest("Nama produk dan harga positif wajib diisi!".into()));
        }
        let id = req
            .id
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| generate_short_id("p"));
        if !sku.is_empty() {
            let dup: Option<String> = crate::db::pg_query_scalar(
                "SELECT name FROM products WHERE LOWER(buyer_sku_code) = LOWER($1) AND id <> $2 LIMIT 1",
            )
            .bind(sku)
            .bind(&id)
            .fetch_optional(pool)
            .await?;
            if let Some(other) = dup {
                return Err(AppError::Conflict(format!("Kode SKU '{}' sudah digunakan oleh '{}'!", sku, other)));
            }
        }
        let original_price = req
            .original_price
            .unwrap_or_else(|| ((req.price as f64) * 1.15).round() as i32);
        let is_active = req.is_active.unwrap_or(true);
        let row = crate::db::pg_query(
            r#"
            INSERT INTO products (id, game_id, name, price, original_price, is_popular, is_active, buyer_sku_code)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            ON CONFLICT (id) DO UPDATE SET
                game_id = EXCLUDED.game_id, name = EXCLUDED.name, price = EXCLUDED.price,
                original_price = EXCLUDED.original_price, is_popular = EXCLUDED.is_popular,
                is_active = EXCLUDED.is_active, buyer_sku_code = EXCLUDED.buyer_sku_code
            RETURNING id, game_id, name, price, original_price, is_popular, is_active, buyer_sku_code, created_at
            "#,
        )
        .bind(&id)
        .bind(&req.game_id)
        .bind(name)
        .bind(req.price)
        .bind(original_price)
        .bind(req.is_popular)
        .bind(is_active)
        .bind(sku)
        .fetch_one(pool)
        .await?;
        map_product(&row)
    }

    pub async fn toggle_product_active(pool: &PgPool, id: &str, is_active: bool) -> AppResult<Product> {
        let row = crate::db::pg_query(
            "UPDATE products SET is_active = $1 WHERE id = $2 RETURNING id, game_id, name, price, original_price, is_popular, is_active, buyer_sku_code, created_at",
        )
        .bind(is_active)
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Produk tidak ditemukan.".into()))?;
        map_product(&row)
    }

    pub async fn delete_product(pool: &PgPool, id: &str) -> AppResult<()> {
        crate::db::pg_query("DELETE FROM products WHERE id = $1").bind(id).execute(pool).await?;
        Ok(())
    }

    pub async fn list_payment_methods(
        pool: &PgPool,
        include_inactive: bool,
    ) -> AppResult<Vec<PaymentMethod>> {
        let sql = if include_inactive {
            "SELECT id, name, code, type, fee_type, fee_value, info, is_active, created_at FROM payment_methods ORDER BY type ASC, name ASC"
        } else {
            "SELECT id, name, code, type, fee_type, fee_value, info, is_active, created_at FROM payment_methods WHERE is_active = true ORDER BY type ASC, name ASC"
        };
        let rows = crate::db::pg_query(sql).fetch_all(pool).await?;
        rows.iter().map(map_payment).collect()
    }

    pub async fn save_payment_method(pool: &PgPool, req: &SavePaymentRequest) -> AppResult<PaymentMethod> {
        let name = req.name.trim();
        let code = req.code.trim().to_uppercase();
        if name.is_empty() || code.is_empty() {
            return Err(AppError::BadRequest("Nama dan kode metode pembayaran wajib diisi!".into()));
        }
        let id = req
            .id
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| generate_short_id("pm"));
        let is_active = req.is_active.unwrap_or(true);
        let row = crate::db::pg_query(
            r#"
            INSERT INTO payment_methods (id, name, code, type, fee_type, fee_value, info, is_active)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            ON CONFLICT (id) DO UPDATE SET
                name = EXCLUDED.name, code = EXCLUDED.code, type = EXCLUDED.type,
                fee_type = EXCLUDED.fee_type, fee_value = EXCLUDED.fee_value,
                info = EXCLUDED.info, is_active = EXCLUDED.is_active
            RETURNING id, name, code, type, fee_type, fee_value, info, is_active, created_at
            "#,
        )
        .bind(&id)
        .bind(name)
        .bind(&code)
        .bind(req.r#type.trim())
        .bind(req.fee_type.trim())
        .bind(req.fee_value)
        .bind(req.info.trim())
        .bind(is_active)
        .fetch_one(pool)
        .await?;
        map_payment(&row)
    }

    pub async fn toggle_payment_active(
        pool: &PgPool,
        id: &str,
        is_active: bool,
    ) -> AppResult<PaymentMethod> {
        let row = crate::db::pg_query(
            "UPDATE payment_methods SET is_active = $1 WHERE id = $2 RETURNING id, name, code, type, fee_type, fee_value, info, is_active, created_at",
        )
        .bind(is_active)
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Metode pembayaran tidak ditemukan.".into()))?;
        map_payment(&row)
    }

    pub async fn list_vouchers(pool: &PgPool) -> AppResult<Vec<Voucher>> {
        let rows = crate::db::pg_query(
            "SELECT id, code, type, value, max_usage, usage_count, is_active, created_at FROM vouchers ORDER BY created_at DESC",
        )
        .fetch_all(pool)
        .await?;
        rows.iter().map(map_voucher).collect()
    }

    pub async fn check_voucher_code(pool: &PgPool, raw_code: &str) -> AppResult<Voucher> {
        let code = raw_code.trim().to_uppercase();
        if code.is_empty() {
            return Err(AppError::BadRequest("Masukkan kode voucher terlebih dahulu!".into()));
        }
        let row = crate::db::pg_query(
            "SELECT id, code, type, value, max_usage, usage_count, is_active, created_at FROM vouchers WHERE UPPER(code) = $1 LIMIT 1",
        )
        .bind(&code)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Kode voucher tidak ditemukan!".into()))?;
        let voucher = map_voucher(&row)?;
        if !voucher.is_active {
            return Err(AppError::BadRequest("Voucher sudah tidak aktif!".into()));
        }
        if voucher.usage_count >= voucher.max_usage {
            return Err(AppError::BadRequest("Voucher sudah melebihi batas penggunaan!".into()));
        }
        Ok(voucher)
    }

    pub async fn save_voucher(pool: &PgPool, req: &SaveVoucherRequest) -> AppResult<Voucher> {
        let code = req.code.trim().to_uppercase();
        if code.is_empty() || req.value <= 0 {
            return Err(AppError::BadRequest("Kode voucher dan nilai potongan positif wajib diisi!".into()));
        }
        let id = req
            .id
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| generate_short_id("v"));
        let dup: bool = crate::db::pg_query_scalar(
            "SELECT EXISTS(SELECT 1 FROM vouchers WHERE UPPER(code) = $1 AND id <> $2)",
        )
        .bind(&code)
        .bind(&id)
        .fetch_one(pool)
        .await?;
        if dup {
            return Err(AppError::Conflict(format!("Kode voucher '{}' sudah digunakan!", code)));
        }
        let is_active = req.is_active.unwrap_or(true);
        let row = crate::db::pg_query(
            r#"
            INSERT INTO vouchers (id, code, type, value, max_usage, usage_count, is_active)
            VALUES ($1, $2, $3, $4, $5, 0, $6)
            ON CONFLICT (id) DO UPDATE SET
                code = EXCLUDED.code, type = EXCLUDED.type, value = EXCLUDED.value,
                max_usage = EXCLUDED.max_usage, is_active = EXCLUDED.is_active
            RETURNING id, code, type, value, max_usage, usage_count, is_active, created_at
            "#,
        )
        .bind(&id)
        .bind(&code)
        .bind(req.r#type.trim())
        .bind(req.value)
        .bind(req.max_usage.max(1))
        .bind(is_active)
        .fetch_one(pool)
        .await?;
        map_voucher(&row)
    }

    pub async fn delete_voucher(pool: &PgPool, id: &str) -> AppResult<()> {
        crate::db::pg_query("DELETE FROM vouchers WHERE id = $1").bind(id).execute(pool).await?;
        Ok(())
    }

    pub async fn create_transaction(
        pool: &PgPool,
        req: &CreateOrderRequest,
        authenticated_username: Option<&str>,
    ) -> AppResult<TransactionDetail> {
        let whatsapp = normalize_phone(&req.whatsapp);
        if !is_valid_phone(&whatsapp) {
            return Err(AppError::BadRequest("Nomor WhatsApp tidak valid (minimal 9 digit angka)!".into()));
        }

        let mut tx = pool.begin().await?;
        let game_row = crate::db::pg_query(
            "SELECT id, name, slug, category, logo, banner, description, fields, is_active, created_at FROM games WHERE id = $1 AND is_active = true",
        )
        .bind(&req.game_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::NotFound("Game/Layanan tidak tersedia.".into()))?;
        let game = map_game(&game_row)?;

        let acc_obj = req
            .account_data
            .as_object()
            .ok_or_else(|| AppError::BadRequest("Data akun tujuan wajib diisi.".into()))?;
        for field in &game.fields {
            if field.required {
                let val = acc_obj
                    .get(&field.id)
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .unwrap_or("");
                if val.is_empty() {
                    return Err(AppError::BadRequest(format!("Field '{}' wajib diisi!", field.label)));
                }
            }
        }
        if game.category == "pulsa" {
            if let Some(phone_val) = acc_obj.get("phone").and_then(Value::as_str) {
                if !validate_pulsa_prefix(&game.slug, phone_val) {
                    return Err(AppError::BadRequest(format!("Nomor HP tidak sesuai dengan prefix operator {}!", game.name)));
                }
            }
        }

        let prod_row = crate::db::pg_query(
            "SELECT id, game_id, name, price, original_price, is_popular, is_active, buyer_sku_code, created_at FROM products WHERE id = $1 AND game_id = $2 AND is_active = true",
        )
        .bind(&req.product_id)
        .bind(&game.id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::NotFound("Nominal produk tidak tersedia.".into()))?;
        let product = map_product(&prod_row)?;

        let pm_row = crate::db::pg_query(
            "SELECT id, name, code, type, fee_type, fee_value, info, is_active, created_at FROM payment_methods WHERE id = $1 AND is_active = true",
        )
        .bind(&req.payment_method_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::NotFound("Metode pembayaran tidak tersedia.".into()))?;
        let pm = map_payment(&pm_row)?;

        let base_price = product.price as i64;
        let admin_fee = pm.calculate_fee(base_price);
        let subtotal = base_price + admin_fee;

        let mut discount_amount: i64 = 0;
        let mut applied_voucher_code: Option<String> = None;
        if let Some(raw_code) = req.voucher_code.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            let v_row = crate::db::pg_query(
                "SELECT id, code, type, value, max_usage, usage_count, is_active, created_at FROM vouchers WHERE UPPER(code) = UPPER($1) FOR UPDATE",
            )
            .bind(raw_code)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or_else(|| AppError::BadRequest("Kode voucher tidak ditemukan!".into()))?;
            let voucher = map_voucher(&v_row)?;
            if !voucher.is_active || voucher.usage_count >= voucher.max_usage {
                return Err(AppError::BadRequest("Voucher tidak aktif atau kuota telah habis!".into()));
            }
            discount_amount = if voucher.voucher_type == "percent" {
                ((subtotal as f64) * (voucher.value as f64 / 100.0)).round() as i64
            } else {
                (voucher.value as i64).min(subtotal)
            };
            crate::db::pg_query("UPDATE vouchers SET usage_count = usage_count + 1 WHERE id = $1")
                .bind(&voucher.id)
                .execute(&mut *tx)
                .await?;
            applied_voucher_code = Some(voucher.code);
        }

        let mut points_used: i64 = 0;
        let mut points_earned: i64 = 0;
        if let Some(username) = authenticated_username {
            let user_points: Option<i32> =
                crate::db::pg_query_scalar("SELECT points FROM users WHERE username = $1 FOR UPDATE")
                    .bind(username)
                    .fetch_optional(&mut *tx)
                    .await?;
            if let Some(avail) = user_points {
                let after_voucher = (subtotal - discount_amount).max(0);
                if req.use_points && avail > 0 {
                    points_used = (avail as i64).min(after_voucher);
                    crate::db::pg_query("UPDATE users SET points = points - $1 WHERE username = $2")
                        .bind(points_used as i32)
                        .bind(username)
                        .execute(&mut *tx)
                        .await?;
                }
                points_earned = ((base_price as f64) * 0.01).round() as i64;
            }
        }

        let total_amount = (subtotal - discount_amount - points_used).max(0);
        let tx_id = generate_short_id("tx");
        let invoice_id = generate_invoice_id();
        let now = Utc::now();
        let history = vec![StatusHistoryEntry {
            status: "PENDING".into(),
            date: now.to_rfc3339(),
            note: "Pesanan dibuat. Menunggu pembayaran.".into(),
        }];

        crate::db::pg_query(
            r#"
            INSERT INTO transactions (
                id, invoice_id, username, whatsapp, account_data, product_id,
                base_price, admin_fee, discount_amount, total_amount,
                points_earned, points_used, payment_method_id, voucher_code,
                status, status_history, purchase_note, created_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, 'PENDING', $15, '', $16)
            "#,
        )
        .bind(&tx_id)
        .bind(&invoice_id)
        .bind(authenticated_username)
        .bind(&whatsapp)
        .bind(&req.account_data)
        .bind(&product.id)
        .bind(base_price as i32)
        .bind(admin_fee as i32)
        .bind(discount_amount as i32)
        .bind(total_amount as i32)
        .bind(points_earned as i32)
        .bind(points_used as i32)
        .bind(&pm.id)
        .bind(&applied_voucher_code)
        .bind(serde_json::to_value(&history).unwrap_or_else(|_| json!([])))
        .bind(now)
        .execute(&mut *tx)
        .await?;

        let current_balance: i64 = crate::db::pg_query_scalar(
            "UPDATE api_config SET balance = GREATEST(0, balance - $1) WHERE id = 1 RETURNING balance",
        )
        .bind(base_price)
        .fetch_optional(&mut *tx)
        .await?
        .unwrap_or(0);

        let customer_no: String = acc_obj
            .values()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join("");

        let log_req = json!({
            "username": "zakitopup_rust_reseller",
            "buyer_sku_code": product.buyer_sku_code,
            "customer_no": customer_no,
            "ref_id": invoice_id
        });
        let log_resp = json!({
            "data": { "ref_id": invoice_id, "status": "PROSES", "price": base_price, "balance": current_balance }
        });
        crate::db::pg_query("INSERT INTO api_logs (action, request, response) VALUES ($1, $2, $3)")
            .bind("DIGIFLAZZ_TRX_POST")
            .bind(serde_json::to_string_pretty(&log_req).unwrap_or_default())
            .bind(serde_json::to_string_pretty(&log_resp).unwrap_or_default())
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        get_transaction_by_invoice(pool, &invoice_id)
            .await?
            .ok_or_else(|| AppError::Internal("Gagal memuat transaksi baru.".into()))
    }

    pub async fn get_transaction_by_invoice(
        pool: &PgPool,
        id_or_invoice: &str,
    ) -> AppResult<Option<TransactionDetail>> {
        let sql = format!("{} WHERE t.invoice_id = $1 OR t.id = $1 LIMIT 1", TX_SELECT_JOIN);
        let row = crate::db::pg_query(&sql)
            .bind(id_or_invoice.trim())
            .fetch_optional(pool)
            .await?;
        row.as_ref().map(map_tx_detail).transpose()
    }

    pub async fn list_transactions(pool: &PgPool) -> AppResult<Vec<TransactionDetail>> {
        let sql = format!("{} ORDER BY t.created_at DESC", TX_SELECT_JOIN);
        let rows = crate::db::pg_query(&sql).fetch_all(pool).await?;
        rows.iter().map(map_tx_detail).collect()
    }

    pub async fn list_user_transactions(
        pool: &PgPool,
        username: &str,
    ) -> AppResult<Vec<TransactionDetail>> {
        let sql = format!("{} WHERE LOWER(t.username) = LOWER($1) ORDER BY t.created_at DESC", TX_SELECT_JOIN);
        let rows = crate::db::pg_query(&sql).bind(username).fetch_all(pool).await?;
        rows.iter().map(map_tx_detail).collect()
    }

    /// Hardened exact-match transaction search to eliminate cross-tenant PII scraping.
    pub async fn search_transactions(pool: &PgPool, query: &str) -> AppResult<Vec<TransactionDetail>> {
        let clean = query.trim();
        if clean.len() < 10 {
            return Ok(vec![]);
        }
        let upper = clean.to_uppercase();
        if upper.starts_with("INV-") {
            if upper.len() < 12 {
                return Ok(vec![]);
            }
            let sql = format!(
                "{} WHERE UPPER(t.invoice_id) = $1 ORDER BY t.created_at DESC LIMIT 10",
                TX_SELECT_JOIN
            );
            let rows = crate::db::pg_query(&sql).bind(&upper).fetch_all(pool).await?;
            return rows.iter().map(map_tx_detail).collect();
        }

        let norm_phone = normalize_phone(clean);
        if norm_phone.len() < 10 || !norm_phone.chars().all(|c| c.is_ascii_digit()) {
            return Ok(vec![]);
        }
        let sql = format!(
            "{} WHERE t.whatsapp = $1 ORDER BY t.created_at DESC LIMIT 20",
            TX_SELECT_JOIN
        );
        let rows = crate::db::pg_query(&sql).bind(&norm_phone).fetch_all(pool).await?;
        rows.iter().map(map_tx_detail).collect()
    }

    pub async fn update_transaction_status(
        pool: &PgPool,
        id_or_invoice: &str,
        new_status: &str,
        note_opt: Option<&str>,
    ) -> AppResult<TransactionDetail> {
        let normalized = new_status.trim().to_uppercase();
        if !matches!(normalized.as_str(), "PENDING" | "SUCCESS" | "FAILED") {
            return Err(AppError::BadRequest("Status harus PENDING, SUCCESS, atau FAILED.".into()));
        }

        let mut tx = pool.begin().await?;
        let row = crate::db::pg_query(
            "SELECT id, invoice_id, username, base_price, points_earned, points_used, voucher_code, status, status_history FROM transactions WHERE invoice_id = $1 OR id = $1 FOR UPDATE",
        )
        .bind(id_or_invoice.trim())
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::NotFound("Transaksi tidak ditemukan.".into()))?;

        let tx_id: String = row.try_get("id")?;
        let invoice_id: String = row.try_get("invoice_id")?;
        let username: Option<String> = row.try_get("username")?;
        let base_price: i32 = row.try_get("base_price")?;
        let points_earned: i32 = row.try_get::<Option<i32>, _>("points_earned")?.unwrap_or(0);
        let points_used: i32 = row.try_get::<Option<i32>, _>("points_used")?.unwrap_or(0);
        let voucher_code: Option<String> = row.try_get("voucher_code")?;
        let old_status: String = row
            .try_get::<Option<String>, _>("status")?
            .unwrap_or_else(|| "PENDING".to_string());
        let mut history: Vec<StatusHistoryEntry> = row
            .try_get::<Option<Value>, _>("status_history")?
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();

        history.push(StatusHistoryEntry {
            status: normalized.clone(),
            date: Utc::now().to_rfc3339(),
            note: note_opt.unwrap_or("Status diperbarui.").to_string(),
        });

        crate::db::pg_query("UPDATE transactions SET status = $1, status_history = $2 WHERE id = $3")
            .bind(&normalized)
            .bind(serde_json::to_value(&history).unwrap_or_else(|_| json!([])))
            .bind(&tx_id)
            .execute(&mut *tx)
            .await?;

        if old_status == "PENDING" && normalized == "SUCCESS" {
            if let Some(ref uname) = username {
                if points_earned > 0 {
                    crate::db::pg_query("UPDATE users SET points = points + $1 WHERE username = $2")
                        .bind(points_earned)
                        .bind(uname)
                        .execute(&mut *tx)
                        .await?;
                }
            }
        } else if old_status == "PENDING" && normalized == "FAILED" {
            if let Some(ref uname) = username {
                if points_used > 0 {
                    crate::db::pg_query("UPDATE users SET points = points + $1 WHERE username = $2")
                        .bind(points_used)
                        .bind(uname)
                        .execute(&mut *tx)
                        .await?;
                }
            }
            crate::db::pg_query("UPDATE api_config SET balance = balance + $1 WHERE id = 1")
                .bind(base_price as i64)
                .execute(&mut *tx)
                .await?;
            if let Some(ref vcode) = voucher_code {
                crate::db::pg_query("UPDATE vouchers SET usage_count = GREATEST(0, usage_count - 1) WHERE UPPER(code) = UPPER($1)")
                    .bind(vcode)
                    .execute(&mut *tx)
                    .await?;
            }
        }

        tx.commit().await?;
        get_transaction_by_invoice(pool, &invoice_id)
            .await?
            .ok_or_else(|| AppError::Internal("Gagal memuat transaksi.".into()))
    }

    pub async fn update_transaction_note(
        pool: &PgPool,
        id_or_invoice: &str,
        note: &str,
    ) -> AppResult<TransactionDetail> {
        let inv: String = crate::db::pg_query_scalar(
            "UPDATE transactions SET purchase_note = $1 WHERE invoice_id = $2 OR id = $2 RETURNING invoice_id",
        )
        .bind(note.trim())
        .bind(id_or_invoice.trim())
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Transaksi tidak ditemukan.".into()))?;
        get_transaction_by_invoice(pool, &inv)
            .await?
            .ok_or_else(|| AppError::Internal("Gagal memuat transaksi.".into()))
    }

    pub async fn get_dashboard_stats(pool: &PgPool) -> AppResult<DashboardStats> {
        let row = crate::db::pg_query(
            r#"
            SELECT
                COALESCE(SUM(total_amount) FILTER (WHERE status = 'SUCCESS'), 0)::BIGINT AS total_revenue,
                COUNT(*) FILTER (WHERE status = 'SUCCESS')::BIGINT AS success_count,
                COUNT(*) FILTER (WHERE status = 'PENDING')::BIGINT AS pending_count,
                COUNT(*)::BIGINT AS total_count
            FROM transactions
            "#,
        )
        .fetch_one(pool)
        .await?;
        let games_count: i64 =
            crate::db::pg_query_scalar("SELECT COUNT(*)::BIGINT FROM games WHERE is_active = true")
                .fetch_one(pool)
                .await?;
        Ok(DashboardStats {
            total_revenue: row.try_get("total_revenue")?,
            success_count: row.try_get("success_count")?,
            pending_count: row.try_get("pending_count")?,
            total_count: row.try_get("total_count")?,
            games_count,
        })
    }

    pub async fn get_api_config(pool: &PgPool) -> AppResult<ApiConfig> {
        let row = crate::db::pg_query(
            "SELECT id, api_url, api_key, secret_key, balance, provider_name FROM api_config WHERE id = 1",
        )
        .fetch_optional(pool)
        .await?;
        match row {
            Some(r) => Ok(ApiConfig {
                id: r.try_get("id")?,
                api_url: r.try_get::<Option<String>, _>("api_url")?.unwrap_or_default(),
                api_key: r.try_get::<Option<String>, _>("api_key")?.unwrap_or_default(),
                secret_key: r.try_get::<Option<String>, _>("secret_key")?.unwrap_or_default(),
                balance: r.try_get::<Option<i64>, _>("balance")?.unwrap_or(0),
                provider_name: r
                    .try_get::<Option<String>, _>("provider_name")?
                    .unwrap_or_else(|| "Digiflazz".into()),
            }),
            None => Ok(ApiConfig {
                id: 1,
                api_url: "https://api.digiflazz.com/v1".into(),
                api_key: String::new(),
                secret_key: String::new(),
                balance: 7_500_000,
                provider_name: "Digiflazz".into(),
            }),
        }
    }

    pub async fn save_api_config(pool: &PgPool, req: &SaveApiConfigRequest) -> AppResult<ApiConfig> {
        // Write-only secret hygiene: empty key fields preserve existing stored secrets.
        crate::db::pg_query(
            r#"
            INSERT INTO api_config (id, api_url, api_key, secret_key, balance, provider_name)
            VALUES (1, $1, $2, $3, $4, $5)
            ON CONFLICT (id) DO UPDATE SET
                api_url = EXCLUDED.api_url,
                api_key = CASE WHEN EXCLUDED.api_key <> '' THEN EXCLUDED.api_key ELSE api_config.api_key END,
                secret_key = CASE WHEN EXCLUDED.secret_key <> '' THEN EXCLUDED.secret_key ELSE api_config.secret_key END,
                balance = EXCLUDED.balance,
                provider_name = EXCLUDED.provider_name
            "#,
        )
        .bind(req.api_url.trim())
        .bind(req.api_key.trim())
        .bind(req.secret_key.trim())
        .bind(req.balance.max(0))
        .bind(req.provider_name.trim())
        .execute(pool)
        .await?;
        get_api_config(pool).await
    }

    pub async fn list_api_logs(pool: &PgPool) -> AppResult<Vec<ApiLog>> {
        let rows = crate::db::pg_query(
            "SELECT id, timestamp, action, request, response FROM api_logs ORDER BY id DESC LIMIT 100",
        )
        .fetch_all(pool)
        .await?;
        let mut out = Vec::with_capacity(rows.len());
        for r in &rows {
            out.push(ApiLog {
                id: r.try_get("id")?,
                timestamp: r
                    .try_get::<Option<chrono::DateTime<Utc>>, _>("timestamp")?
                    .unwrap_or_else(Utc::now),
                action: r.try_get::<Option<String>, _>("action")?.unwrap_or_default(),
                request: r.try_get::<Option<String>, _>("request")?.unwrap_or_default(),
                response: r.try_get::<Option<String>, _>("response")?.unwrap_or_default(),
            });
        }
        Ok(out)
    }

    pub async fn clear_api_logs(pool: &PgPool) -> AppResult<()> {
        crate::db::pg_query("DELETE FROM api_logs").execute(pool).await?;
        Ok(())
    }

    pub async fn sync_third_party_products(pool: &PgPool) -> AppResult<usize> {
        let items: &[(&str, &str, i32, bool, &str)] = &[
            ("mobile-legends", "86 Diamonds (API)", 19500, false, "api_ml86"),
            ("mobile-legends", "172 Diamonds (API)", 38000, true, "api_ml172"),
            ("free-fire", "140 Diamonds (API)", 18200, false, "api_ff140"),
            ("pubg-mobile", "325 UC (API)", 65000, true, "api_pubg325"),
        ];
        let mut added = 0_usize;
        for (slug, name, price, pop, sku) in items {
            let gid: Option<String> = crate::db::pg_query_scalar("SELECT id FROM games WHERE slug = $1 LIMIT 1")
                .bind(slug)
                .fetch_optional(pool)
                .await?;
            if let Some(game_id) = gid {
                let exists: bool = crate::db::pg_query_scalar(
                    "SELECT EXISTS(SELECT 1 FROM products WHERE game_id = $1 AND name = $2)",
                )
                .bind(&game_id)
                .bind(name)
                .fetch_one(pool)
                .await?;
                if !exists {
                    crate::db::pg_query(
                        "INSERT INTO products (id, game_id, name, price, original_price, is_popular, is_active, buyer_sku_code) VALUES ($1, $2, $3, $4, $5, $6, true, $7)",
                    )
                    .bind(generate_short_id("p-api"))
                    .bind(&game_id)
                    .bind(name)
                    .bind(price)
                    .bind(((*price as f64) * 1.15).round() as i32)
                    .bind(pop)
                    .bind(sku)
                    .execute(pool)
                    .await?;
                    added += 1;
                }
            }
        }
        Ok(added)
    }
}
