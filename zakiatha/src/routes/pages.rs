use std::sync::Arc;

use askama::Template;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
    routing::get,
    Router,
};
use serde::Deserialize;

use crate::{
    db::repo,
    error::AppResult,
    models::{ApiConfigPublic, ApiLog, DashboardStats, Game, PaymentMethod, UserPublic, Voucher},
    security::{OptionalAuth, SessionClaims},
    state::AppState,
    utils::{
        category_label, compute_retail_code, compute_va_number, compute_voucher_sn, format_number,
        format_rupiah, format_wib, game_instructions, mask_phone,
    },
};

// ============================================================================
// SHARED NAV VIEW MODEL
// ============================================================================

#[derive(Clone)]
pub struct NavContext {
    pub is_logged_in: bool,
    pub is_admin: bool,
    pub username: String,
    pub active_nav: &'static str,
}

impl NavContext {
    fn from_claims(claims: Option<&SessionClaims>, active_nav: &'static str) -> Self {
        match claims {
            Some(c) => Self {
                is_logged_in: true,
                is_admin: c.role == "admin",
                username: c.sub.clone(),
                active_nav,
            },
            None => Self {
                is_logged_in: false,
                is_admin: false,
                username: String::new(),
                active_nav,
            },
        }
    }
}

fn render_template<T: Template>(tpl: T, status: StatusCode) -> AppResult<Response> {
    let html = tpl.render()?;
    Ok((status, Html(html)).into_response())
}

// ============================================================================
// TEMPLATE DEFINITIONS
// ============================================================================

pub struct HomeGameCard {
    pub name: String,
    pub slug: String,
    pub category: String,
    pub category_badge: &'static str,
    pub banner_url: String,
    pub logo_url: Option<String>,
    pub initials: String,
    pub min_price_text: Option<String>,
}

pub struct HomeCategoryGroup {
    pub key: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    pub games: Vec<HomeGameCard>,
}

pub struct FeedItem {
    pub user: &'static str,
    pub item: &'static str,
    pub amount: &'static str,
}

#[derive(Template)]
#[template(path = "home.html")]
struct HomeTemplate {
    page_title: String,
    nav: NavContext,
    feed: Vec<FeedItem>,
    groups: Vec<HomeCategoryGroup>,
}

pub struct DetailProductVm {
    pub id: String,
    pub name: String,
    pub price_formatted: String,
    pub original_price_formatted: String,
    pub has_discount: bool,
    pub is_popular: bool,
    pub is_best_value: bool,
    pub sub_category: &'static str,
}

#[derive(Template)]
#[template(path = "detail.html")]
struct DetailTemplate {
    page_title: String,
    nav: NavContext,
    game: Game,
    banner_url: String,
    instructions: &'static str,
    products: Vec<DetailProductVm>,
    user_points: i32,
    user_points_formatted: String,
    bootstrap_json: String,
}

#[derive(Template)]
#[template(path = "invoice.html")]
struct InvoiceTemplate {
    page_title: String,
    nav: NavContext,
    invoice_id: String,
    status: String,
    status_title: &'static str,
    status_class: &'static str,
    status_icon: &'static str,
    is_voucher_product: bool,
    game_name: String,
    product_name: String,
    account_target: String,
    payment_method_name: String,
    payment_method_type: String,
    whatsapp: String,
    created_at_wib: String,
    expires_at_iso: String,
    base_price_fmt: String,
    admin_fee_fmt: String,
    discount_amount: i32,
    discount_fmt: String,
    voucher_code: String,
    points_used: i32,
    points_used_fmt: String,
    points_earned: i32,
    points_earned_fmt: String,
    has_user: bool,
    total_amount_fmt: String,
    va_number: String,
    retail_code: String,
    voucher_sn: String,
    show_simulator: bool,
}

pub struct TxRowVm {
    pub invoice_id: String,
    pub created_at_wib: String,
    pub created_date_iso: String,
    pub game_name: String,
    pub product_name: String,
    pub account_target: String,
    pub whatsapp: String,
    pub total_amount_fmt: String,
    pub status: String,
    pub status_label: &'static str,
    pub status_badge_class: &'static str,
}

#[derive(Template)]
#[template(path = "track.html")]
struct TrackTemplate {
    page_title: String,
    nav: NavContext,
    query: String,
    has_searched: bool,
    results: Vec<TxRowVm>,
}

#[derive(Template)]
#[template(path = "login.html")]
struct LoginTemplate {
    page_title: String,
    nav: NavContext,
}

#[derive(Template)]
#[template(path = "register.html")]
struct RegisterTemplate {
    page_title: String,
    nav: NavContext,
}

#[derive(Template)]
#[template(path = "settings.html")]
struct SettingsTemplate {
    page_title: String,
    nav: NavContext,
    user: UserPublic,
    points_formatted: String,
    total_tx: usize,
    success_tx: usize,
    total_spent_fmt: String,
    transactions: Vec<TxRowVm>,
}

pub struct AdminProductRow {
    pub id: String,
    pub game_id: String,
    pub name: String,
    pub buyer_sku_code: String,
    pub price_fmt: String,
    pub original_price_fmt: String,
    pub is_popular: bool,
    pub is_active: bool,
}

pub struct AdminPaymentRow {
    pub id: String,
    pub name: String,
    pub code: String,
    pub method_type: String,
    pub fee_display: String,
    pub info: String,
    pub is_active: bool,
}

pub struct AdminUserRow {
    pub username: String,
    pub gmail: String,
    pub phone: String,
    pub role: String,
    pub points: i32,
    pub points_fmt: String,
}

pub struct AdminVoucherRow {
    pub id: String,
    pub code: String,
    pub voucher_type: String,
    pub value_display: String,
    pub usage_count: i32,
    pub max_usage: i32,
    pub is_active: bool,
}

pub struct AdminApiLogRow {
    pub timestamp_wib: String,
    pub action: String,
    pub request: String,
    pub response: String,
}

#[derive(Template)]
#[template(path = "admin.html")]
struct AdminTemplate {
    page_title: String,
    nav: NavContext,
    stats: DashboardStats,
    total_revenue_fmt: String,
    api_balance_fmt: String,
    api_config: ApiConfigPublic,
    transactions: Vec<TxRowVm>,
    games: Vec<Game>,
    selected_game_id: String,
    products: Vec<AdminProductRow>,
    payments: Vec<AdminPaymentRow>,
    users: Vec<AdminUserRow>,
    vouchers: Vec<AdminVoucherRow>,
    api_logs: Vec<AdminApiLogRow>,
    games_json: String,
    products_json: String,
}

#[derive(Template)]
#[template(path = "error.html")]
struct ErrorTemplate {
    page_title: String,
    nav: NavContext,
    code: u16,
    heading: String,
    message: String,
    cta_href: String,
    cta_label: String,
}

// ============================================================================
// ROUTER & HANDLERS
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct TrackQuery {
    pub q: Option<String>,
}

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(home_page))
        .route("/api/index", get(home_page))
        .route("/game/{slug}", get(detail_page))
        .route("/invoice/{invoice_id}", get(invoice_page))
        .route("/track", get(track_page))
        .route("/login", get(login_page))
        .route("/register", get(register_page))
        .route("/settings", get(settings_page))
        .route("/admin", get(admin_page))
        .fallback(not_found_page)
}

async fn home_page(
    State(state): State<Arc<AppState>>,
    OptionalAuth(claims): OptionalAuth,
) -> AppResult<Response> {
    let all_games = repo::list_games_with_min_price(&state.db).await?;

    let group_defs: &[(&str, &str, &str)] = &[
        (
            "mobile",
            "Game Mobile",
            "Isi Diamond, Token, dan Crystal game mobile favorit Anda secara instan.",
        ),
        (
            "pc",
            "Game PC",
            "Top-up Points & Wallet Game PC terbaik dengan harga paling kompetitif.",
        ),
        (
            "voucher",
            "Voucher Digital",
            "Beli Kode Voucher Google Play dan Steam Wallet secara aman.",
        ),
        (
            "pulsa",
            "Isi Pulsa",
            "Isi ulang pulsa XL, Axis, By.U, Telkomsel, Smartfren, Indosat otomatis 24 Jam.",
        ),
        (
            "ewallet",
            "E-Wallet",
            "Top up saldo digital ShopeePay, DANA, GoPay, OVO, GrabPay, dan SakuKu.",
        ),
    ];

    let mut groups = Vec::new();
    for (key, title, desc) in group_defs {
        let matched: Vec<HomeGameCard> = all_games
            .iter()
            .filter(|g| g.game.category == *key)
            .map(|g| HomeGameCard {
                name: g.game.name.clone(),
                slug: g.game.slug.clone(),
                category: g.game.category.clone(),
                category_badge: category_label(&g.game.category),
                banner_url: g.game.banner_url(),
                logo_url: g.game.logo_url(),
                initials: g.game.initials(),
                min_price_text: if g.min_price > 0 {
                    Some(format!("Mulai {}", format_rupiah(g.min_price)))
                } else {
                    None
                },
            })
            .collect();

        if !matched.is_empty() {
            groups.push(HomeCategoryGroup {
                key,
                title,
                desc,
                games: matched,
            });
        }
    }

    let base_feed = [
        FeedItem { user: "Budi***", item: "Diamond MLBB", amount: "86 Diamonds" },
        FeedItem { user: "Lutfi***", item: "Pulsa Telkomsel", amount: "Rp 50.000" },
        FeedItem { user: "Sultan***", item: "Steam Wallet", amount: "IDR 120.000" },
        FeedItem { user: "Rian***", item: "Free Fire", amount: "355 Diamonds" },
        FeedItem { user: "Zaki***", item: "Valorant Points", amount: "1375 Points" },
        FeedItem { user: "Gamer***", item: "Pulsa XL", amount: "Rp 100.000" },
        FeedItem { user: "Dewi***", item: "Google Play Gift Card", amount: "Rp 50.000" },
    ];
    let mut feed = Vec::with_capacity(base_feed.len() * 2);
    for _ in 0..2 {
        for f in &base_feed {
            feed.push(FeedItem {
                user: f.user,
                item: f.item,
                amount: f.amount,
            });
        }
    }

    let tpl = HomeTemplate {
        page_title: "ZakiTopup - Store Top-Up Game Tercepat & Terpercaya".to_string(),
        nav: NavContext::from_claims(claims.as_ref(), "home"),
        feed,
        groups,
    };

    render_template(tpl, StatusCode::OK)
}

async fn detail_page(
    State(state): State<Arc<AppState>>,
    OptionalAuth(claims): OptionalAuth,
    Path(slug): Path<String>,
) -> AppResult<Response> {
    let nav = NavContext::from_claims(claims.as_ref(), "");
    let game = match repo::get_game_by_slug(&state.db, &slug).await? {
        Some(g) if g.is_active => g,
        _ => {
            return render_template(
                ErrorTemplate {
                    page_title: "Game Tidak Ditemukan - ZakiTopup".to_string(),
                    nav,
                    code: 404,
                    heading: "Game Tidak Ditemukan".to_string(),
                    message: "Maaf, layanan atau game yang Anda cari tidak terdaftar atau sedang nonaktif."
                        .to_string(),
                    cta_href: "/".to_string(),
                    cta_label: "Kembali ke Home".to_string(),
                },
                StatusCode::NOT_FOUND,
            );
        }
    };

    let (raw_products, payment_methods, maybe_user) = tokio::try_join!(
        repo::list_products_by_game(&state.db, &game.id, false),
        repo::list_payment_methods(&state.db, false),
        async {
            if let Some(ref c) = claims {
                repo::get_user_by_username(&state.db, &c.sub).await
            } else {
                Ok(None)
            }
        }
    )?;
    let user_points = maybe_user.map(|u| u.points).unwrap_or(0);

    let products: Vec<DetailProductVm> = raw_products
        .iter()
        .map(|p| {
            let lower = p.name.to_lowercase();
            let sub_category = if lower.contains("pass")
                || lower.contains("membership")
                || lower.contains("weekly")
                || lower.contains("starlight")
                || lower.contains("welkin")
            {
                "pass"
            } else {
                "reguler"
            };
            let has_discount = p.original_price > p.price;
            let is_best_value = has_discount && (p.original_price - p.price > 5000);
            DetailProductVm {
                id: p.id.clone(),
                name: p.name.clone(),
                price_formatted: format_rupiah(p.price as i64),
                original_price_formatted: format_rupiah(p.original_price as i64),
                has_discount,
                is_popular: p.is_popular,
                is_best_value,
                sub_category,
            }
        })
        .collect();

    let bootstrap = serde_json::json!({
        "game": game,
        "products": raw_products,
        "paymentMethods": payment_methods,
        "userPoints": user_points,
        "isLoggedIn": claims.is_some()
    });

    let tpl = DetailTemplate {
        page_title: format!("Top Up {} - ZakiTopup", game.name),
        nav,
        banner_url: game.banner_url(),
        instructions: game_instructions(&game.slug),
        game,
        products,
        user_points,
        user_points_formatted: format_number(user_points as i64),
        bootstrap_json: serde_json::to_string(&bootstrap).unwrap_or_else(|_| "{}".to_string()),
    };

    render_template(tpl, StatusCode::OK)
}

async fn invoice_page(
    State(state): State<Arc<AppState>>,
    OptionalAuth(claims): OptionalAuth,
    Path(invoice_id): Path<String>,
) -> AppResult<Response> {
    let nav = NavContext::from_claims(claims.as_ref(), "");
    let tx = match repo::get_transaction_by_invoice(&state.db, &invoice_id).await? {
        Some(t) => t,
        None => {
            return render_template(
                ErrorTemplate {
                    page_title: "Invoice Tidak Ditemukan - ZakiTopup".to_string(),
                    nav,
                    code: 404,
                    heading: "Invoice Tidak Ditemukan".to_string(),
                    message: format!(
                        "Maaf, data transaksi dengan ID {} tidak ditemukan di sistem kami.",
                        invoice_id
                    ),
                    cta_href: "/".to_string(),
                    cta_label: "Kembali ke Home".to_string(),
                },
                StatusCode::NOT_FOUND,
            );
        }
    };

    let is_voucher = tx.is_voucher_product();
    let (status_title, status_class, status_icon) = match tx.status.as_str() {
        "PENDING" => ("Menunggu Pembayaran", "pending", "clock"),
        "SUCCESS" => (
            if is_voucher {
                "Pembayaran Sukses"
            } else {
                "Pesanan di Proses"
            },
            "success",
            "check-circle",
        ),
        _ => ("Pesanan Gagal", "failed", "x-circle"),
    };

    let va_number = compute_va_number(&tx.payment_method_code, &tx.whatsapp);
    let retail_code = compute_retail_code(&tx.invoice_id);
    let voucher_sn = compute_voucher_sn(&tx.game_id, &tx.invoice_id);
    let account_target = tx.account_target_display();

    let is_admin = claims.as_ref().is_some_and(|c| c.role == "admin");
    let is_owner = claims.as_ref().is_some_and(|c| {
        tx.username
            .as_deref()
            .is_some_and(|u| u.eq_ignore_ascii_case(&c.sub))
    });
    let display_whatsapp = if is_admin || is_owner {
        tx.whatsapp.clone()
    } else {
        mask_phone(&tx.whatsapp)
    };
    let show_simulator = is_admin && state.config.enable_payment_simulator;

    let tpl = InvoiceTemplate {
        page_title: format!("Invoice {} - ZakiTopup", tx.invoice_id),
        nav,
        invoice_id: tx.invoice_id,
        status: tx.status,
        status_title,
        status_class,
        status_icon,
        is_voucher_product: is_voucher,
        game_name: tx.game_name,
        product_name: tx.product_name,
        account_target,
        payment_method_name: tx.payment_method_name,
        payment_method_type: tx.payment_method_type,
        whatsapp: display_whatsapp,
        created_at_wib: format_wib(tx.created_at),
        expires_at_iso: tx.expires_at.to_rfc3339(),
        base_price_fmt: format_rupiah(tx.base_price as i64),
        admin_fee_fmt: format_rupiah(tx.admin_fee as i64),
        discount_amount: tx.discount_amount,
        discount_fmt: format_rupiah(tx.discount_amount as i64),
        voucher_code: tx.voucher_code.unwrap_or_default(),
        points_used: tx.points_used,
        points_used_fmt: format_rupiah(tx.points_used as i64),
        points_earned: tx.points_earned,
        points_earned_fmt: format_number(tx.points_earned as i64),
        has_user: tx.username.is_some(),
        total_amount_fmt: format_rupiah(tx.total_amount as i64),
        va_number,
        retail_code,
        voucher_sn,
        show_simulator,
    };

    render_template(tpl, StatusCode::OK)
}

fn map_tx_row(tx: crate::models::TransactionDetail) -> TxRowVm {
    let (status_label, status_badge_class) = match tx.status.as_str() {
        "PENDING" => ("PENDING", "status-pending"),
        "SUCCESS" => (
            if tx.is_voucher_product() {
                "PEMBAYARAN SUKSES"
            } else {
                "PESANAN DI PROSES"
            },
            "status-success",
        ),
        _ => ("PESANAN GAGAL", "status-failed"),
    };
    let account_target = tx.account_target_display();
    TxRowVm {
        invoice_id: tx.invoice_id,
        created_at_wib: format_wib(tx.created_at),
        created_date_iso: tx.created_at.format("%Y-%m-%d").to_string(),
        game_name: tx.game_name,
        product_name: tx.product_name,
        account_target,
        whatsapp: tx.whatsapp,
        total_amount_fmt: format_rupiah(tx.total_amount as i64),
        status: tx.status,
        status_label,
        status_badge_class,
    }
}

async fn track_page(
    State(state): State<Arc<AppState>>,
    OptionalAuth(claims): OptionalAuth,
    Query(query): Query<TrackQuery>,
) -> AppResult<Response> {
    let q = query.q.unwrap_or_default().trim().to_string();
    let has_searched = !q.is_empty();
    let results = if has_searched {
        repo::search_transactions(&state.db, &q)
            .await?
            .into_iter()
            .map(map_tx_row)
            .collect()
    } else {
        vec![]
    };

    let tpl = TrackTemplate {
        page_title: "Lacak Pesanan - ZakiTopup".to_string(),
        nav: NavContext::from_claims(claims.as_ref(), "track"),
        query: q,
        has_searched,
        results,
    };

    render_template(tpl, StatusCode::OK)
}

async fn login_page(OptionalAuth(claims): OptionalAuth) -> AppResult<Response> {
    if let Some(c) = claims {
        let dest = if c.role == "admin" { "/admin" } else { "/" };
        return Ok(Redirect::to(dest).into_response());
    }
    let tpl = LoginTemplate {
        page_title: "Masuk Akun - ZakiTopup".to_string(),
        nav: NavContext::from_claims(None, ""),
    };
    render_template(tpl, StatusCode::OK)
}

async fn register_page(OptionalAuth(claims): OptionalAuth) -> AppResult<Response> {
    if claims.is_some() {
        return Ok(Redirect::to("/").into_response());
    }
    let tpl = RegisterTemplate {
        page_title: "Daftar Akun - ZakiTopup".to_string(),
        nav: NavContext::from_claims(None, ""),
    };
    render_template(tpl, StatusCode::OK)
}

async fn settings_page(
    State(state): State<Arc<AppState>>,
    OptionalAuth(claims): OptionalAuth,
) -> AppResult<Response> {
    let Some(c) = claims else {
        return Ok(Redirect::to("/login").into_response());
    };

    let Some(user_model) = repo::get_user_by_username(&state.db, &c.sub).await? else {
        return Ok(Redirect::to("/login").into_response());
    };
    let user = UserPublic::from(user_model);
    let txs = repo::list_user_transactions(&state.db, &user.username).await?;

    let total_tx = txs.len();
    let success_tx = txs.iter().filter(|t| t.status == "SUCCESS").count();
    let total_spent: i64 = txs
        .iter()
        .filter(|t| t.status == "SUCCESS")
        .map(|t| t.total_amount as i64)
        .sum();

    let transactions: Vec<TxRowVm> = txs.into_iter().map(map_tx_row).collect();

    let tpl = SettingsTemplate {
        page_title: "Pengaturan Akun - ZakiTopup".to_string(),
        nav: NavContext::from_claims(Some(&c), "settings"),
        points_formatted: format_number(user.points as i64),
        user,
        total_tx,
        success_tx,
        total_spent_fmt: format_rupiah(total_spent),
        transactions,
    };

    render_template(tpl, StatusCode::OK)
}

async fn admin_page(
    State(state): State<Arc<AppState>>,
    OptionalAuth(claims): OptionalAuth,
) -> AppResult<Response> {
    let nav = NavContext::from_claims(claims.as_ref(), "admin");
    let is_fresh_admin = match claims.as_ref() {
        Some(c) if c.role == "admin" => repo::get_user_by_username(&state.db, &c.sub)
            .await?
            .is_some_and(|u| u.role == "admin"),
        _ => false,
    };
    if !is_fresh_admin {
        return render_template(
            ErrorTemplate {
                page_title: "403 Akses Ditolak - ZakiTopup".to_string(),
                nav,
                code: 403,
                heading: "403 - Akses Ditolak".to_string(),
                message: "Halaman Control Panel Administrator hanya dapat dibuka oleh akun resmi dengan status Administrator."
                    .to_string(),
                cta_href: "/login".to_string(),
                cta_label: "Login sebagai Admin".to_string(),
            },
            StatusCode::FORBIDDEN,
        );
    }

    // Run all 8 independent admin queries concurrently instead of sequentially (~4-5x faster on WAN/Supabase).
    let (
        api_config_raw,
        raw_transactions,
        games,
        raw_products,
        raw_payments,
        raw_users,
        raw_vouchers,
        raw_logs,
    ) = tokio::try_join!(
        repo::get_api_config(&state.db),
        repo::list_transactions(&state.db),
        repo::list_games(&state.db, true),
        repo::list_all_products(&state.db),
        repo::list_payment_methods(&state.db, true),
        repo::list_users(&state.db),
        repo::list_vouchers(&state.db),
        repo::list_api_logs(&state.db),
    )?;

    // Compute dashboard stats in-memory from already-fetched rows (saves 2 extra DB round-trips).
    let mut total_revenue: i64 = 0;
    let mut success_count: i64 = 0;
    let mut pending_count: i64 = 0;
    for tx in &raw_transactions {
        match tx.status.as_str() {
            "SUCCESS" => {
                success_count += 1;
                total_revenue += tx.total_amount as i64;
            }
            "PENDING" => pending_count += 1,
            _ => {}
        }
    }
    let stats = DashboardStats {
        total_revenue,
        success_count,
        pending_count,
        total_count: raw_transactions.len() as i64,
        games_count: games.iter().filter(|g| g.is_active).count() as i64,
    };

    let api_config = ApiConfigPublic::from(&api_config_raw);
    let transactions: Vec<TxRowVm> = raw_transactions.into_iter().map(map_tx_row).collect();
    let selected_game_id = games.first().map(|g| g.id.clone()).unwrap_or_default();

    let products: Vec<AdminProductRow> = raw_products
        .iter()
        .map(|p| AdminProductRow {
            id: p.id.clone(),
            game_id: p.game_id.clone(),
            name: p.name.clone(),
            buyer_sku_code: p.buyer_sku_code.clone(),
            price_fmt: format_rupiah(p.price as i64),
            original_price_fmt: format_rupiah(p.original_price as i64),
            is_popular: p.is_popular,
            is_active: p.is_active,
        })
        .collect();

    let payments: Vec<AdminPaymentRow> = raw_payments
        .into_iter()
        .map(|pm: PaymentMethod| {
            let fee_display = if pm.fee_type == "percent" {
                format!("{}%", pm.fee_value)
            } else {
                format_rupiah(pm.fee_value.round() as i64)
            };
            AdminPaymentRow {
                id: pm.id,
                name: pm.name,
                code: pm.code,
                method_type: pm.method_type,
                fee_display,
                info: pm.info,
                is_active: pm.is_active,
            }
        })
        .collect();

    let users: Vec<AdminUserRow> = raw_users
        .into_iter()
        .map(|u| AdminUserRow {
            username: u.username,
            gmail: u.gmail,
            phone: if u.phone.is_empty() {
                "-".to_string()
            } else {
                u.phone
            },
            role: u.role,
            points: u.points,
            points_fmt: format_number(u.points as i64),
        })
        .collect();

    let vouchers: Vec<AdminVoucherRow> = raw_vouchers
        .into_iter()
        .map(|v: Voucher| {
            let value_display = if v.voucher_type == "percent" {
                format!("{}%", v.value)
            } else {
                format_rupiah(v.value as i64)
            };
            AdminVoucherRow {
                id: v.id,
                code: v.code,
                voucher_type: v.voucher_type,
                value_display,
                usage_count: v.usage_count,
                max_usage: v.max_usage,
                is_active: v.is_active,
            }
        })
        .collect();

    let api_logs: Vec<AdminApiLogRow> = raw_logs
        .into_iter()
        .map(|l: ApiLog| AdminApiLogRow {
            timestamp_wib: format_wib(l.timestamp),
            action: l.action,
            request: l.request,
            response: l.response,
        })
        .collect();

    let games_json = serde_json::to_string(&games).unwrap_or_else(|_| "[]".to_string());
    let products_json = serde_json::to_string(&raw_products).unwrap_or_else(|_| "[]".to_string());

    let tpl = AdminTemplate {
        page_title: "Control Panel Administrator - ZakiTopup".to_string(),
        nav,
        total_revenue_fmt: format_rupiah(stats.total_revenue),
        api_balance_fmt: format_rupiah(api_config.balance),
        stats,
        api_config,
        transactions,
        games,
        selected_game_id,
        products,
        payments,
        users,
        vouchers,
        api_logs,
        games_json,
        products_json,
    };

    render_template(tpl, StatusCode::OK)
}

async fn not_found_page(OptionalAuth(claims): OptionalAuth) -> AppResult<Response> {
    render_template(
        ErrorTemplate {
            page_title: "404 Halaman Tidak Ditemukan - ZakiTopup".to_string(),
            nav: NavContext::from_claims(claims.as_ref(), ""),
            code: 404,
            heading: "Halaman Tidak Ditemukan".to_string(),
            message: "Maaf, halaman yang Anda cari tidak dapat ditemukan atau telah dipindahkan."
                .to_string(),
            cta_href: "/".to_string(),
            cta_label: "Kembali ke Home".to_string(),
        },
        StatusCode::NOT_FOUND,
    )
}
