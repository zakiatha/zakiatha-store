use serde_json::json;
use sqlx::PgPool;
use tracing::info;

use crate::{error::AppResult, security::hash_password};

/// Idempotently seeds default users (env-aware), 19 games/services, products, payment methods, vouchers, and API config.
pub async fn seed_if_needed(pool: &PgPool) -> AppResult<()> {
    // 1. Seed Users (skip weak default demo accounts in production unless explicitly configured)
    let is_production = std::env::var("APP_ENV")
        .map(|v| v.eq_ignore_ascii_case("production") || v.eq_ignore_ascii_case("prod"))
        .unwrap_or(false);

    let admin_exists: bool = crate::db::pg_query_scalar("SELECT EXISTS (SELECT 1 FROM users WHERE username = 'admin')")
        .fetch_one(pool)
        .await
        .unwrap_or(false);

    if !admin_exists {
        if let Ok(admin_pass) = std::env::var("ADMIN_INITIAL_PASSWORD") {
            let trimmed = admin_pass.trim();
            if trimmed.len() >= 10 {
                let admin_hash = hash_password(trimmed)?;
                crate::db::pg_query(
                    r#"
                    INSERT INTO users (username, gmail, phone, password, role, points)
                    VALUES ('admin', 'admin@gmail.com', '081234567890', $1, 'admin', 0)
                    ON CONFLICT (username) DO NOTHING
                    "#,
                )
                .bind(&admin_hash)
                .execute(pool)
                .await?;
            }
        } else if !is_production {
            let admin_hash = hash_password("adminpassword")?;
            let gamer_hash = hash_password("gamerpassword")?;
            let users = [
                ("admin", "admin@gmail.com", "081234567890", admin_hash.as_str(), "admin", 0_i32),
                ("gamer", "gamer@gmail.com", "089876543210", gamer_hash.as_str(), "user", 25_000_i32),
            ];
            for (username, gmail, phone, pass, role, points) in users {
                crate::db::pg_query(
                    r#"
                    INSERT INTO users (username, gmail, phone, password, role, points)
                    VALUES ($1, $2, $3, $4, $5, $6)
                    ON CONFLICT (username) DO NOTHING
                    "#,
                )
                .bind(username)
                .bind(gmail)
                .bind(phone)
                .bind(pass)
                .bind(role)
                .bind(points)
                .execute(pool)
                .await?;
            }
        }
    }

    // 2. Seed 19 Games / Services matching static/img assets
    let games = [
        (
            "g-mlbb", "Mobile Legends", "mobile-legends", "mobile", "mobilelgendsbangbang.jpg", "img/banner-mlbb.jpg",
            "Top up Diamond Mobile Legends: Bang Bang instan, murah, dan aman. Masukkan data akun Anda, pilih nominal, selesaikan pembayaran, dan Diamond langsung masuk!",
            json!([
                {"id": "userId", "label": "User ID", "placeholder": "Masukkan User ID", "type": "text", "required": true},
                {"id": "zoneId", "label": "Zone ID", "placeholder": "Masukkan Zone ID", "type": "text", "required": true}
            ]),
        ),
        (
            "g-ff", "Free Fire", "free-fire", "mobile", "freefire.jpg", "img/banner-ff.jpg",
            "Top up Diamond Free Fire instan, murah, dan terpercaya. Masukkan Player ID Free Fire Anda, pilih nominal Diamond, dan selesaikan pembayaran.",
            json!([
                {"id": "userId", "label": "Player ID", "placeholder": "Masukkan Player ID", "type": "text", "required": true}
            ]),
        ),
        (
            "g-pubg", "PUBG Mobile", "pubg-mobile", "mobile", "PUBGM.jpg", "img/banner-pubg.jpg",
            "Top up Unknown Cash (UC) PUBG Mobile instan dan murah. Masukkan Character ID Anda dan pilih jumlah UC.",
            json!([
                {"id": "userId", "label": "Character ID", "placeholder": "Masukkan Character ID", "type": "text", "required": true}
            ]),
        ),
        (
            "g-genshin", "Genshin Impact", "genshin-impact", "mobile", "gensinimpact.jpg", "img/banner-genshin.jpg",
            "Top up Genesis Crystals atau Welkin Moon Genshin Impact instan. Masukkan UID dan pilih Server yang sesuai.",
            json!([
                {"id": "userId", "label": "UID", "placeholder": "Masukkan UID Akun", "type": "text", "required": true},
                {"id": "server", "label": "Server", "type": "select", "required": true, "options": ["Asia", "America", "Europe", "TW/HK/MO"]}
            ]),
        ),
        (
            "g-valorant", "Valorant", "valorant", "pc", "valorant.jpg", "img/banner-valorant.jpg",
            "Top up Valorant Points (VP) murah dan cepat. Masukkan Riot ID + Tagline Anda (contoh: Username#1234).",
            json!([
                {"id": "userId", "label": "Riot ID (Username#Tagline)", "placeholder": "Contoh: GamerSejati#ID1", "type": "text", "required": true}
            ]),
        ),
        (
            "g-steam", "Steam Wallet IDR", "steam-wallet", "voucher", "steam.jpg", "img/banner-steam.jpg",
            "Beli Steam Wallet Code Rupiah instan untuk mengisi saldo akun Steam Anda.",
            json!([
                {"id": "gmail", "label": "Akun Gmail Pengguna", "placeholder": "Masukkan Akun Gmail Anda", "type": "text", "required": true},
                {"id": "phone", "label": "Nomor Handphone", "placeholder": "Contoh: 081234567890", "type": "text", "required": true}
            ]),
        ),
        (
            "g-googleplay", "Google Play Voucher", "google-play", "voucher", "googleplay.png", "img/banner-googleplay.jpg",
            "Beli Google Play Gift Card instan. Kode voucher Google Play diterbitkan langsung setelah pembayaran terverifikasi.",
            json!([
                {"id": "email", "label": "Akun Gmail Pengguna", "placeholder": "Masukkan Akun Gmail Anda", "type": "text", "required": true},
                {"id": "phone", "label": "Nomor Handphone", "placeholder": "Contoh: 081234567890", "type": "text", "required": true}
            ]),
        ),
        (
            "g-xl", "Pulsa XL Axiata", "xl", "pulsa", "XL.png", "img/banner-xl.jpg",
            "Isi ulang pulsa XL murah, cepat, dan otomatis 24 jam.",
            json!([{"id": "phone", "label": "Nomor Handphone XL", "placeholder": "Contoh: 081812345678", "type": "text", "required": true}]),
        ),
        (
            "g-axis", "Pulsa Axis", "axis", "pulsa", "axis.png", "img/banner-axis.jpg",
            "Isi ulang pulsa Axis murah, cepat, dan otomatis 24 jam.",
            json!([{"id": "phone", "label": "Nomor Handphone Axis", "placeholder": "Contoh: 083812345678", "type": "text", "required": true}]),
        ),
        (
            "g-byu", "Pulsa By.U", "byu", "pulsa", "by-u.png", "img/banner-byu.jpg",
            "Isi ulang pulsa by.U instan 24 jam.",
            json!([{"id": "phone", "label": "Nomor Handphone by.U", "placeholder": "Contoh: 085112345678", "type": "text", "required": true}]),
        ),
        (
            "g-telkomsel", "Pulsa Telkomsel", "telkomsel", "pulsa", "telkomsel.jpg", "img/banner-telkomsel.jpg",
            "Isi ulang pulsa Telkomsel murah, cepat, dan terpercaya.",
            json!([{"id": "phone", "label": "Nomor Handphone Telkomsel", "placeholder": "Contoh: 081212345678", "type": "text", "required": true}]),
        ),
        (
            "g-smartfren", "Pulsa Smartfren", "smartfren", "pulsa", "smartfren.jpg", "img/banner-smartfren.jpg",
            "Isi ulang pulsa Smartfren murah dan cepat.",
            json!([{"id": "phone", "label": "Nomor Handphone Smartfren", "placeholder": "Contoh: 088212345678", "type": "text", "required": true}]),
        ),
        (
            "g-indosat", "Pulsa Indosat IM3", "indosat", "pulsa", "indoosat.png", "img/banner-indosat.jpg",
            "Isi ulang pulsa Indosat Ooredoo murah dan cepat.",
            json!([{"id": "phone", "label": "Nomor Handphone Indosat", "placeholder": "Contoh: 085712345678", "type": "text", "required": true}]),
        ),
        (
            "g-shopeepay", "ShopeePay", "shopeepay", "ewallet", "shoopepay.png", "img/banner-shopeepay.jpg",
            "Top up saldo ShopeePay instan 24 jam.",
            json!([{"id": "phone", "label": "Nomor HP ShopeePay", "placeholder": "Contoh: 081234567890", "type": "text", "required": true}]),
        ),
        (
            "g-dana", "DANA", "dana", "ewallet", "dana.jpg", "img/banner-dana.jpg",
            "Top up saldo DANA instan dan murah 24 jam.",
            json!([{"id": "phone", "label": "Nomor HP DANA", "placeholder": "Contoh: 081234567890", "type": "text", "required": true}]),
        ),
        (
            "g-gopay", "GoPay", "gopay", "ewallet", "gopay.jpg", "img/banner-gopay.jpg",
            "Top up saldo GoPay instan 24 jam.",
            json!([{"id": "phone", "label": "Nomor HP GoPay", "placeholder": "Contoh: 081234567890", "type": "text", "required": true}]),
        ),
        (
            "g-ovo", "OVO", "ovo", "ewallet", "ovo.jpg", "img/banner-ovo.jpg",
            "Top up saldo OVO instan dan terpercaya 24 jam.",
            json!([{"id": "phone", "label": "Nomor HP OVO", "placeholder": "Contoh: 081234567890", "type": "text", "required": true}]),
        ),
        (
            "g-grabpay", "GrabPay", "grabpay", "ewallet", "grabpay.png", "img/banner-grabpay.jpg",
            "Top up saldo GrabPay instan 24 jam.",
            json!([{"id": "phone", "label": "Nomor HP Grab", "placeholder": "Contoh: 081234567890", "type": "text", "required": true}]),
        ),
        (
            "g-sakuku", "SakuKu", "sakuku", "ewallet", "sakuku.jpg", "img/banner-sakuku.jpg",
            "Top up saldo SakuKu (BCA) instan 24 jam.",
            json!([{"id": "phone", "label": "Nomor HP SakuKu", "placeholder": "Contoh: 081234567890", "type": "text", "required": true}]),
        ),
    ];

    for (id, name, slug, category, logo, banner, description, fields) in games {
        crate::db::pg_query(
            r#"
            INSERT INTO games (id, name, slug, category, logo, banner, description, fields, is_active)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, true)
            ON CONFLICT (id) DO NOTHING
            "#,
        )
        .bind(id)
        .bind(name)
        .bind(slug)
        .bind(category)
        .bind(logo)
        .bind(banner)
        .bind(description)
        .bind(fields)
        .execute(pool)
        .await?;
    }

    // 3. Seed Products
    let products: &[(&str, &str, &str, i32, i32, bool, &str)] = &[
        // Mobile Legends
        ("p-ml-5", "g-mlbb", "5 Diamonds", 1500, 2000, false, "ml5"),
        ("p-ml-12", "g-mlbb", "12 Diamonds", 3500, 4000, false, "ml12"),
        ("p-ml-50", "g-mlbb", "50 Diamonds", 14000, 16000, false, "ml50"),
        ("p-ml-86", "g-mlbb", "86 Diamonds", 20000, 24000, false, "ml86"),
        ("p-ml-wdp", "g-mlbb", "Weekly Diamond Pass", 28000, 32000, true, "mlwdp"),
        ("p-ml-257", "g-mlbb", "257 Diamonds (234 + 23 Bonus)", 60000, 70000, false, "ml257"),
        ("p-ml-706", "g-mlbb", "706 Diamonds (625 + 81 Bonus)", 165000, 180000, true, "ml706"),
        // Free Fire
        ("p-ff-5", "g-ff", "5 Diamonds", 1000, 1500, false, "ff5"),
        ("p-ff-12", "g-ff", "12 Diamonds", 2000, 2500, false, "ff12"),
        ("p-ff-50", "g-ff", "50 Diamonds", 7000, 9000, false, "ff50"),
        ("p-ff-70", "g-ff", "70 Diamonds", 10000, 12000, false, "ff70"),
        ("p-ff-140", "g-ff", "140 Diamonds", 19000, 22000, false, "ff140"),
        ("p-ff-355", "g-ff", "355 Diamonds", 47000, 55000, true, "ff355"),
        ("p-ff-720", "g-ff", "720 Diamonds", 95000, 110000, true, "ff720"),
        // PUBG Mobile
        ("p-pubg-60", "g-pubg", "60 UC", 14000, 16000, false, "pubg60"),
        ("p-pubg-325", "g-pubg", "325 UC", 69000, 79000, true, "pubg325"),
        ("p-pubg-660", "g-pubg", "660 UC", 139000, 155000, false, "pubg660"),
        ("p-pubg-1800", "g-pubg", "1800 UC", 349000, 399000, true, "pubg1800"),
        // Valorant
        ("p-val-125", "g-valorant", "125 Points", 15000, 18000, false, "val125"),
        ("p-val-375", "g-valorant", "375 Points", 45000, 50000, false, "val375"),
        ("p-val-700", "g-valorant", "700 Points", 79000, 85000, false, "val700"),
        ("p-val-1375", "g-valorant", "1375 Points", 149000, 165000, true, "val1375"),
        ("p-val-2400", "g-valorant", "2400 Points", 249000, 280000, true, "val2400"),
        // Genshin Impact
        ("p-gen-60", "g-genshin", "60 Genesis Crystals", 15000, 16500, false, "gen60"),
        ("p-gen-300", "g-genshin", "300 Crystals", 75000, 79000, false, "gen300"),
        ("p-gen-welkin", "g-genshin", "Blessing of the Welkin Moon", 79000, 89000, true, "genwelkin"),
        ("p-gen-980", "g-genshin", "980 Genesis Crystals", 220000, 249000, false, "gen980"),
        ("p-gen-1980", "g-genshin", "1980 Genesis Crystals", 439000, 489000, true, "gen1980"),
        // Steam Wallet
        ("p-steam-12", "g-steam", "Steam Wallet IDR 12.000", 15000, 16000, false, "steam12"),
        ("p-steam-45", "g-steam", "Steam Wallet IDR 45.000", 52000, 56000, false, "steam45"),
        ("p-steam-60", "g-steam", "Steam Wallet IDR 60.000", 69000, 75000, true, "steam60"),
        ("p-steam-120", "g-steam", "Steam Wallet IDR 120.000", 135000, 145000, true, "steam120"),
        // Google Play
        ("p-gp-20", "g-googleplay", "Google Play Gift Card Rp 20.000", 22000, 25000, false, "gp20"),
        ("p-gp-50", "g-googleplay", "Google Play Gift Card Rp 50.000", 53500, 59000, false, "gp50"),
        ("p-gp-100", "g-googleplay", "Google Play Gift Card Rp 100.000", 105000, 115000, true, "gp100"),
        ("p-gp-200", "g-googleplay", "Google Play Gift Card Rp 200.000", 208000, 220000, true, "gp200"),
        // Pulsa XL
        ("p-xl-5", "g-xl", "Pulsa XL Rp 5.000", 6000, 7000, false, "xl5"),
        ("p-xl-10", "g-xl", "Pulsa XL Rp 10.000", 11200, 12000, false, "xl10"),
        ("p-xl-25", "g-xl", "Pulsa XL Rp 25.000", 26000, 27000, true, "xl25"),
        ("p-xl-50", "g-xl", "Pulsa XL Rp 50.000", 50800, 52000, false, "xl50"),
        ("p-xl-100", "g-xl", "Pulsa XL Rp 100.000", 99500, 102000, true, "xl100"),
        // Pulsa Axis
        ("p-ax-5", "g-axis", "Pulsa Axis Rp 5.000", 6000, 7000, false, "ax5"),
        ("p-ax-10", "g-axis", "Pulsa Axis Rp 10.000", 11200, 12000, false, "ax10"),
        ("p-ax-25", "g-axis", "Pulsa Axis Rp 25.000", 26000, 27000, true, "ax25"),
        ("p-ax-50", "g-axis", "Pulsa Axis Rp 50.000", 50800, 52000, false, "ax50"),
        ("p-ax-100", "g-axis", "Pulsa Axis Rp 100.000", 99500, 102000, true, "ax100"),
        // Pulsa By.U
        ("p-byu-5", "g-byu", "Pulsa by.U Rp 5.000", 6000, 7000, false, "byu5"),
        ("p-byu-10", "g-byu", "Pulsa by.U Rp 10.000", 11200, 12000, false, "byu10"),
        ("p-byu-25", "g-byu", "Pulsa by.U Rp 25.000", 26000, 27000, true, "byu25"),
        ("p-byu-50", "g-byu", "Pulsa by.U Rp 50.000", 50800, 52000, false, "byu50"),
        ("p-byu-100", "g-byu", "Pulsa by.U Rp 100.000", 99500, 102000, true, "byu100"),
        // Pulsa Telkomsel
        ("p-ts-5", "g-telkomsel", "Pulsa Telkomsel Rp 5.000", 6000, 7000, false, "ts5"),
        ("p-ts-10", "g-telkomsel", "Pulsa Telkomsel Rp 10.000", 11200, 12000, false, "ts10"),
        ("p-ts-25", "g-telkomsel", "Pulsa Telkomsel Rp 25.000", 26000, 27000, true, "ts25"),
        ("p-ts-50", "g-telkomsel", "Pulsa Telkomsel Rp 50.000", 50800, 52000, false, "ts50"),
        ("p-ts-100", "g-telkomsel", "Pulsa Telkomsel Rp 100.000", 99500, 102000, true, "ts100"),
        // Pulsa Smartfren
        ("p-sf-5", "g-smartfren", "Pulsa Smartfren Rp 5.000", 6000, 7000, false, "sf5"),
        ("p-sf-10", "g-smartfren", "Pulsa Smartfren Rp 10.000", 11200, 12000, false, "sf10"),
        ("p-sf-25", "g-smartfren", "Pulsa Smartfren Rp 25.000", 26000, 27000, true, "sf25"),
        ("p-sf-50", "g-smartfren", "Pulsa Smartfren Rp 50.000", 50800, 52000, false, "sf50"),
        ("p-sf-100", "g-smartfren", "Pulsa Smartfren Rp 100.000", 99500, 102000, true, "sf100"),
        // Pulsa Indosat
        ("p-ind-5", "g-indosat", "Pulsa Indosat Rp 5.000", 6000, 7000, false, "ind5"),
        ("p-ind-10", "g-indosat", "Pulsa Indosat Rp 10.000", 11200, 12000, false, "ind10"),
        ("p-ind-25", "g-indosat", "Pulsa Indosat Rp 25.000", 26000, 27000, true, "ind25"),
        ("p-ind-50", "g-indosat", "Pulsa Indosat Rp 50.000", 50800, 52000, false, "ind50"),
        ("p-ind-100", "g-indosat", "Pulsa Indosat Rp 100.000", 99500, 102000, true, "ind100"),
        // E-Wallet ShopeePay
        ("p-spay-25", "g-shopeepay", "ShopeePay Rp 25.000", 26000, 27500, false, "spay25"),
        ("p-spay-50", "g-shopeepay", "ShopeePay Rp 50.000", 51000, 53000, true, "spay50"),
        ("p-spay-100", "g-shopeepay", "ShopeePay Rp 100.000", 101000, 105000, false, "spay100"),
        ("p-spay-200", "g-shopeepay", "ShopeePay Rp 200.000", 201000, 210000, true, "spay200"),
        ("p-spay-500", "g-shopeepay", "ShopeePay Rp 500.000", 501000, 520000, false, "spay500"),
        // E-Wallet DANA
        ("p-dana-25", "g-dana", "DANA Rp 25.000", 26000, 27500, false, "dana25"),
        ("p-dana-50", "g-dana", "DANA Rp 50.000", 51000, 53000, true, "dana50"),
        ("p-dana-100", "g-dana", "DANA Rp 100.000", 101000, 105000, false, "dana100"),
        ("p-dana-200", "g-dana", "DANA Rp 200.000", 201000, 210000, true, "dana200"),
        ("p-dana-500", "g-dana", "DANA Rp 500.000", 501000, 520000, false, "dana500"),
        // E-Wallet GoPay
        ("p-gopay-25", "g-gopay", "GoPay Rp 25.000", 26000, 27500, false, "gopay25"),
        ("p-gopay-50", "g-gopay", "GoPay Rp 50.000", 51000, 53000, true, "gopay50"),
        ("p-gopay-100", "g-gopay", "GoPay Rp 100.000", 101000, 105000, false, "gopay100"),
        ("p-gopay-200", "g-gopay", "GoPay Rp 200.000", 201000, 210000, true, "gopay200"),
        ("p-gopay-500", "g-gopay", "GoPay Rp 500.000", 501000, 520000, false, "gopay500"),
        // E-Wallet OVO
        ("p-ovo-25", "g-ovo", "OVO Rp 25.000", 26000, 27500, false, "ovo25"),
        ("p-ovo-50", "g-ovo", "OVO Rp 50.000", 51000, 53000, true, "ovo50"),
        ("p-ovo-100", "g-ovo", "OVO Rp 100.000", 101000, 105000, false, "ovo100"),
        ("p-ovo-200", "g-ovo", "OVO Rp 200.000", 201000, 210000, true, "ovo200"),
        ("p-ovo-500", "g-ovo", "OVO Rp 500.000", 501000, 520000, false, "ovo500"),
        // E-Wallet GrabPay
        ("p-grab-25", "g-grabpay", "GrabPay Rp 25.000", 26000, 27500, false, "grab25"),
        ("p-grab-50", "g-grabpay", "GrabPay Rp 50.000", 51000, 53000, true, "grab50"),
        ("p-grab-100", "g-grabpay", "GrabPay Rp 100.000", 101000, 105000, false, "grab100"),
        ("p-grab-200", "g-grabpay", "GrabPay Rp 200.000", 201000, 210000, true, "grab200"),
        ("p-grab-500", "g-grabpay", "GrabPay Rp 500.000", 501000, 520000, false, "grab500"),
        // E-Wallet SakuKu
        ("p-saku-25", "g-sakuku", "SakuKu Rp 25.000", 26500, 28000, false, "saku25"),
        ("p-saku-50", "g-sakuku", "SakuKu Rp 50.000", 51500, 54000, true, "saku50"),
        ("p-saku-100", "g-sakuku", "SakuKu Rp 100.000", 101500, 106000, false, "saku100"),
        ("p-saku-200", "g-sakuku", "SakuKu Rp 200.000", 202000, 212000, true, "saku200"),
        ("p-saku-500", "g-sakuku", "SakuKu Rp 500.000", 503000, 525000, false, "saku500"),
    ];

    for (id, game_id, name, price, original_price, is_popular, sku) in products {
        crate::db::pg_query(
            r#"
            INSERT INTO products (id, game_id, name, price, original_price, is_popular, is_active, buyer_sku_code)
            VALUES ($1, $2, $3, $4, $5, $6, true, $7)
            ON CONFLICT (id) DO NOTHING
            "#,
        )
        .bind(id)
        .bind(game_id)
        .bind(name)
        .bind(price)
        .bind(original_price)
        .bind(is_popular)
        .bind(sku)
        .execute(pool)
        .await?;
    }

    // 4. Seed Payment Methods
    let payments: &[(&str, &str, &str, &str, &str, f64, &str)] = &[
        ("pm-qris", "QRIS (All Payment)", "QRIS", "qris", "percent", 0.0, "Bayar instan via GoPay, DANA, OVO, LinkAja, ShopeePay"),
        ("pm-dana", "DANA", "DANA", "ewallet", "percent", 1.5, "Biaya admin 1.5%"),
        ("pm-ovo", "OVO", "OVO", "ewallet", "percent", 1.5, "Biaya admin 1.5%"),
        ("pm-shopeepay", "ShopeePay", "SHOPEEPAY", "ewallet", "percent", 2.0, "Biaya admin 2%"),
        ("pm-gopay", "GoPay", "GOPAY", "ewallet", "percent", 1.5, "Biaya admin 1.5%"),
        ("pm-linkaja", "LinkAja", "LINKAJA", "ewallet", "percent", 1.5, "Biaya admin 1.5%"),
        ("pm-bca", "BCA Virtual Account", "BCA_VA", "va", "flat", 3000.0, "Dicek otomatis 24 jam"),
        ("pm-mandiri", "Mandiri Virtual Account", "MANDIRI_VA", "va", "flat", 3000.0, "Dicek otomatis 24 jam"),
        ("pm-bni", "BNI Virtual Account", "BNI_VA", "va", "flat", 3000.0, "Dicek otomatis 24 jam"),
        ("pm-bri", "BRI Virtual Account", "BRI_VA", "va", "flat", 3000.0, "Dicek otomatis 24 jam"),
        ("pm-bsi", "BSI Virtual Account", "BSI_VA", "va", "flat", 3000.0, "Dicek otomatis 24 jam"),
        ("pm-cimb", "CIMB Virtual Account", "CIMB_VA", "va", "flat", 3000.0, "Dicek otomatis 24 jam"),
        ("pm-alfa", "Alfamart", "ALFAMART", "retail", "flat", 2500.0, "Bayar di kasir Alfamart terdekat"),
        ("pm-indomaret", "Indomaret", "INDOMARET", "retail", "flat", 2500.0, "Bayar di kasir Indomaret terdekat"),
    ];

    for (id, name, code, ptype, fee_type, fee_value, info) in payments {
        crate::db::pg_query(
            r#"
            INSERT INTO payment_methods (id, name, code, type, fee_type, fee_value, info, is_active)
            VALUES ($1, $2, $3, $4, $5, $6, $7, true)
            ON CONFLICT (id) DO NOTHING
            "#,
        )
        .bind(id)
        .bind(name)
        .bind(code)
        .bind(ptype)
        .bind(fee_type)
        .bind(fee_value)
        .bind(info)
        .execute(pool)
        .await?;
    }

    // 5. Seed Vouchers
    let vouchers = [
        ("v-promo10", "PROMO10", "percent", 10_i32, 100_i32),
        ("v-coba5k", "COBA5K", "flat", 5000_i32, 50_i32),
        ("v-zaki2026", "ZAKIATOPUP2026", "percent", 10_i32, 500_i32),
        ("v-ultrahemat", "ULTRAHEMAT", "flat", 5000_i32, 200_i32),
    ];
    for (id, code, vtype, value, max_usage) in vouchers {
        crate::db::pg_query(
            r#"
            INSERT INTO vouchers (id, code, type, value, max_usage, usage_count, is_active)
            VALUES ($1, $2, $3, $4, $5, 0, true)
            ON CONFLICT (code) DO NOTHING
            "#,
        )
        .bind(id)
        .bind(code)
        .bind(vtype)
        .bind(value)
        .bind(max_usage)
        .execute(pool)
        .await?;
    }

    // 6. Seed API Config
    crate::db::pg_query(
        r#"
        INSERT INTO api_config (id, api_url, api_key, secret_key, balance, provider_name)
        VALUES (1, 'https://api.digiflazz.com/v1', '', '', 7500000, 'Digiflazz')
        ON CONFLICT (id) DO NOTHING
        "#,
    )
    .execute(pool)
    .await?;

    info!("Database seed verification complete");
    Ok(())
}
