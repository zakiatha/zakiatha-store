use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

// ============================================================================
// CORE DOMAIN MODELS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub username: String,
    pub gmail: String,
    pub phone: Option<String>,
    #[serde(skip_serializing)]
    pub password: String,
    pub role: String,
    pub points: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPublic {
    pub username: String,
    pub gmail: String,
    pub phone: String,
    pub role: String,
    pub points: i32,
    pub created_at: DateTime<Utc>,
}

impl From<User> for UserPublic {
    fn from(u: User) -> Self {
        Self {
            username: u.username,
            gmail: u.gmail,
            phone: u.phone.unwrap_or_default(),
            role: u.role,
            points: u.points,
            created_at: u.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameField {
    pub id: String,
    pub label: String,
    #[serde(rename = "type", default = "default_field_type")]
    pub field_type: String,
    #[serde(default)]
    pub placeholder: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub options: Vec<String>,
}

fn default_field_type() -> String {
    "text".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub category: String,
    pub logo: String,
    pub banner: String,
    pub description: String,
    pub fields: Vec<GameField>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

impl Game {
    pub fn banner_url(&self) -> String {
        if self.banner.starts_with("http://")
            || self.banner.starts_with("https://")
            || self.banner.starts_with('/')
        {
            self.banner.clone()
        } else {
            format!("/{}", self.banner)
        }
    }

    pub fn logo_url(&self) -> Option<String> {
        let lower = self.logo.to_lowercase();
        if lower.ends_with(".jpg")
            || lower.ends_with(".jpeg")
            || lower.ends_with(".png")
            || lower.ends_with(".webp")
        {
            if self.logo.starts_with("http://")
                || self.logo.starts_with("https://")
                || self.logo.starts_with('/')
            {
                Some(self.logo.clone())
            } else if self.logo.starts_with("img/") {
                Some(format!("/{}", self.logo))
            } else {
                Some(format!("/img/{}", self.logo))
            }
        } else {
            None
        }
    }

    pub fn initials(&self) -> String {
        self.name.chars().take(2).collect::<String>().to_uppercase()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameWithMinPrice {
    pub game: Game,
    pub min_price: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: String,
    pub game_id: String,
    pub name: String,
    pub price: i32,
    pub original_price: i32,
    pub is_popular: bool,
    pub is_active: bool,
    pub buyer_sku_code: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Voucher {
    pub id: String,
    pub code: String,
    #[serde(rename = "type")]
    pub voucher_type: String,
    pub value: i32,
    pub max_usage: i32,
    pub usage_count: i32,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentMethod {
    pub id: String,
    pub name: String,
    pub code: String,
    #[serde(rename = "type")]
    pub method_type: String,
    pub fee_type: String,
    pub fee_value: f64,
    pub info: String,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

impl PaymentMethod {
    pub fn calculate_fee(&self, base_price: i64) -> i64 {
        if self.fee_type == "percent" {
            ((base_price as f64) * (self.fee_value / 100.0)).round() as i64
        } else {
            self.fee_value.round() as i64
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusHistoryEntry {
    pub status: String,
    pub date: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionDetail {
    pub id: String,
    pub invoice_id: String,
    pub username: Option<String>,
    pub whatsapp: String,
    pub account_data: Value,
    pub product_id: String,
    pub product_name: String,
    pub game_id: String,
    pub game_name: String,
    pub game_category: String,
    pub base_price: i32,
    pub admin_fee: i32,
    pub discount_amount: i32,
    pub total_amount: i32,
    pub points_earned: i32,
    pub points_used: i32,
    pub payment_method_id: Option<String>,
    pub payment_method_name: String,
    pub payment_method_code: String,
    pub payment_method_type: String,
    pub voucher_code: Option<String>,
    pub status: String,
    pub status_history: Vec<StatusHistoryEntry>,
    pub purchase_note: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

impl TransactionDetail {
    pub fn account_target_display(&self) -> String {
        if let Some(obj) = self.account_data.as_object() {
            if self.game_id == "g-mlbb" {
                let uid = obj.get("userId").and_then(Value::as_str).unwrap_or("-");
                let zid = obj.get("zoneId").and_then(Value::as_str).unwrap_or("-");
                return format!("{} ({})", uid, zid);
            }
            if self.game_id == "g-genshin" {
                let uid = obj.get("userId").and_then(Value::as_str).unwrap_or("-");
                let srv = obj.get("server").and_then(Value::as_str).unwrap_or("-");
                return format!("{} [Server: {}]", uid, srv);
            }
            let vals: Vec<String> = obj
                .values()
                .filter_map(|v| v.as_str().map(ToOwned::to_owned))
                .collect();
            if !vals.is_empty() {
                return vals.join(" / ");
            }
        }
        "-".to_string()
    }

    pub fn is_voucher_product(&self) -> bool {
        self.game_category == "voucher"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiConfig {
    pub id: i32,
    pub api_url: String,
    pub api_key: String,
    pub secret_key: String,
    pub balance: i64,
    pub provider_name: String,
}

/// Redacted API config safe to serialize to Admin UI (write-only secrets).
#[derive(Debug, Clone, Serialize)]
pub struct ApiConfigPublic {
    pub id: i32,
    pub api_url: String,
    pub api_key_masked: String,
    pub secret_key_masked: String,
    pub has_api_key: bool,
    pub has_secret_key: bool,
    pub balance: i64,
    pub provider_name: String,
}

impl From<&ApiConfig> for ApiConfigPublic {
    fn from(c: &ApiConfig) -> Self {
        Self {
            id: c.id,
            api_url: c.api_url.clone(),
            api_key_masked: crate::utils::mask_secret(&c.api_key),
            secret_key_masked: crate::utils::mask_secret(&c.secret_key),
            has_api_key: !c.api_key.trim().is_empty(),
            has_secret_key: !c.secret_key.trim().is_empty(),
            balance: c.balance,
            provider_name: c.provider_name.clone(),
        }
    }
}

/// Publicly safe redacted order summary (strips PII like full WhatsApp, username, and raw account_data).
#[derive(Debug, Clone, Serialize)]
pub struct PublicOrderSummary {
    pub invoice_id: String,
    pub game_name: String,
    pub product_name: String,
    pub payment_method_name: String,
    pub whatsapp_masked: String,
    pub total_amount: i32,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

impl From<&TransactionDetail> for PublicOrderSummary {
    fn from(tx: &TransactionDetail) -> Self {
        Self {
            invoice_id: tx.invoice_id.clone(),
            game_name: tx.game_name.clone(),
            product_name: tx.product_name.clone(),
            payment_method_name: tx.payment_method_name.clone(),
            whatsapp_masked: crate::utils::mask_phone(&tx.whatsapp),
            total_amount: tx.total_amount,
            status: tx.status.clone(),
            created_at: tx.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiLog {
    pub id: i32,
    pub timestamp: DateTime<Utc>,
    pub action: String,
    pub request: String,
    pub response: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardStats {
    pub total_revenue: i64,
    pub success_count: i64,
    pub pending_count: i64,
    pub total_count: i64,
    pub games_count: i64,
}

// ============================================================================
// REQUEST / RESPONSE DTOS
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub identifier: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub gmail: String,
    pub phone: String,
    pub password: String,
    pub password_confirm_1: String,
    pub password_confirm_2: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProfileRequest {
    pub username: String,
    pub gmail: String,
    pub phone: String,
}

#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
    pub confirm_password: String,
}

#[derive(Debug, Deserialize)]
pub struct CheckVoucherRequest {
    pub code: String,
    pub product_id: Option<String>,
    pub payment_method_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateOrderRequest {
    pub game_id: String,
    pub product_id: String,
    pub payment_method_id: String,
    pub account_data: Value,
    pub whatsapp: String,
    #[serde(default)]
    pub use_points: bool,
    pub voucher_code: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SimulateStatusRequest {
    pub status: String,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateNoteRequest {
    pub note: String,
}

#[derive(Debug, Deserialize)]
pub struct SaveGameRequest {
    pub id: Option<String>,
    pub name: String,
    pub slug: String,
    pub category: String,
    pub logo: Option<String>,
    pub banner: String,
    pub description: String,
    pub fields: Vec<GameField>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct ToggleActiveRequest {
    pub is_active: bool,
}

#[derive(Debug, Deserialize)]
pub struct SaveProductRequest {
    pub id: Option<String>,
    pub game_id: String,
    pub name: String,
    pub price: i32,
    pub original_price: Option<i32>,
    pub buyer_sku_code: String,
    #[serde(default)]
    pub is_popular: bool,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct SavePaymentRequest {
    pub id: Option<String>,
    pub name: String,
    pub code: String,
    pub r#type: String,
    pub fee_type: String,
    pub fee_value: f64,
    pub info: String,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateUserPointsRequest {
    pub points: i32,
}

#[derive(Debug, Deserialize)]
pub struct SaveVoucherRequest {
    pub id: Option<String>,
    pub code: String,
    pub r#type: String,
    pub value: i32,
    pub max_usage: i32,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct SaveApiConfigRequest {
    pub api_url: String,
    pub api_key: String,
    pub secret_key: String,
    pub balance: i64,
    pub provider_name: String,
}
