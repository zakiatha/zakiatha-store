use std::{
    fs,
    path::{Path, PathBuf},
    sync::RwLock,
};

use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tracing::warn;

use crate::{
    error::{AppError, AppResult},
    models::*,
    security::{hash_password, verify_password},
    utils::{
        generate_invoice_id, generate_short_id, is_valid_email, is_valid_phone, is_valid_username,
        normalize_phone, validate_pulsa_prefix,
    },
};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LocalData {
    users: Vec<User>,
    games: Vec<Game>,
    products: Vec<Product>,
    payment_methods: Vec<PaymentMethod>,
    vouchers: Vec<Voucher>,
    transactions: Vec<TransactionDetail>,
    api_config: ApiConfig,
    api_logs: Vec<ApiLog>,
    next_log_id: i32,
}

pub struct LocalStore {
    path: PathBuf,
    data: RwLock<LocalData>,
}

impl LocalStore {
    pub fn open_or_seed<P: AsRef<Path>>(path: P) -> AppResult<Self> {
        let path_buf = path.as_ref().to_path_buf();
        if path_buf.exists() {
            if let Ok(raw) = fs::read_to_string(&path_buf) {
                if let Ok(parsed) = serde_json::from_str::<LocalData>(&raw) {
                    return Ok(Self {
                        path: path_buf,
                        data: RwLock::new(parsed),
                    });
                }
            }
        }

        let seeded = Self::default_seed()?;
        let store = Self {
            path: path_buf,
            data: RwLock::new(seeded),
        };
        store.persist();
        Ok(store)
    }

    fn persist(&self) {
        if let Some(parent) = self.path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(guard) = self.data.read() {
            if let Ok(json_str) = serde_json::to_string_pretty(&*guard) {
                if let Err(e) = fs::write(&self.path, json_str) {
                    warn!(error = %e, "Failed to persist local fallback database");
                }
            }
        }
    }

    fn default_seed() -> AppResult<LocalData> {
        let now = Utc::now();
        let admin_hash = hash_password("adminpassword")?;
        let gamer_hash = hash_password("gamerpassword")?;

        let users = vec![
            User {
                username: "admin".to_string(),
                gmail: "admin@gmail.com".to_string(),
                phone: Some("081234567890".to_string()),
                password: admin_hash,
                role: "admin".to_string(),
                points: 0,
                created_at: now,
            },
            User {
                username: "gamer".to_string(),
                gmail: "gamer@gmail.com".to_string(),
                phone: Some("089876543210".to_string()),
                password: gamer_hash,
                role: "user".to_string(),
                points: 25_000,
                created_at: now,
            },
        ];

        let mk_field = |id: &str, label: &str, ftype: &str, ph: &str, opts: &[&str]| GameField {
            id: id.to_string(),
            label: label.to_string(),
            field_type: ftype.to_string(),
            placeholder: ph.to_string(),
            required: true,
            options: opts.iter().map(|s| (*s).to_string()).collect(),
        };

        let mk_game = |id: &str, name: &str, slug: &str, cat: &str, logo: &str, banner: &str, desc: &str, fields: Vec<GameField>| Game {
            id: id.to_string(),
            name: name.to_string(),
            slug: slug.to_string(),
            category: cat.to_string(),
            logo: logo.to_string(),
            banner: banner.to_string(),
            description: desc.to_string(),
            fields,
            is_active: true,
            created_at: now,
        };

        let games = vec![
            mk_game("g-mlbb", "Mobile Legends", "mobile-legends", "mobile", "mobilelgendsbangbang.jpg", "img/banner-mlbb.jpg", "Top up Diamond Mobile Legends: Bang Bang instan, murah, dan aman.", vec![mk_field("userId", "User ID", "text", "Masukkan User ID", &[]), mk_field("zoneId", "Zone ID", "text", "Masukkan Zone ID", &[])]),
            mk_game("g-ff", "Free Fire", "free-fire", "mobile", "freefire.jpg", "img/banner-ff.jpg", "Top up Diamond Free Fire instan, murah, dan terpercaya.", vec![mk_field("userId", "Player ID", "text", "Masukkan Player ID", &[])]),
            mk_game("g-pubg", "PUBG Mobile", "pubg-mobile", "mobile", "PUBGM.jpg", "img/banner-pubg.jpg", "Top up Unknown Cash (UC) PUBG Mobile instan dan murah.", vec![mk_field("userId", "Character ID", "text", "Masukkan Character ID", &[])]),
            mk_game("g-genshin", "Genshin Impact", "genshin-impact", "mobile", "gensinimpact.jpg", "img/banner-genshin.jpg", "Top up Genesis Crystals & Blessing of the Welkin Moon instan.", vec![mk_field("userId", "UID", "text", "Masukkan UID Akun", &[]), mk_field("server", "Server", "select", "", &["Asia", "America", "Europe", "TW/HK/MO"])]),
            mk_game("g-valorant", "Valorant", "valorant", "pc", "valorant.jpg", "img/banner-valorant.jpg", "Top up Valorant Points (VP) murah dan cepat.", vec![mk_field("userId", "Riot ID (Username#Tagline)", "text", "Contoh: GamerSejati#ID1", &[])]),
            mk_game("g-steam", "Steam Wallet IDR", "steam-wallet", "voucher", "steam.jpg", "img/banner-steam.jpg", "Beli Steam Wallet Code Rupiah instan.", vec![mk_field("gmail", "Akun Gmail Pengguna", "text", "Masukkan Akun Gmail", &[]), mk_field("phone", "Nomor Handphone", "text", "Contoh: 081234567890", &[])]),
            mk_game("g-googleplay", "Google Play Voucher", "google-play", "voucher", "googleplay.png", "img/banner-googleplay.jpg", "Beli Google Play Gift Card instan.", vec![mk_field("email", "Akun Gmail Pengguna", "text", "Masukkan Akun Gmail", &[]), mk_field("phone", "Nomor Handphone", "text", "Contoh: 081234567890", &[])]),
            mk_game("g-xl", "Pulsa XL Axiata", "xl", "pulsa", "XL.png", "img/banner-xl.jpg", "Isi ulang pulsa XL otomatis 24 jam.", vec![mk_field("phone", "Nomor Handphone XL", "text", "Contoh: 081812345678", &[])]),
            mk_game("g-axis", "Pulsa Axis", "axis", "pulsa", "axis.png", "img/banner-axis.jpg", "Isi ulang pulsa Axis otomatis 24 jam.", vec![mk_field("phone", "Nomor Handphone Axis", "text", "Contoh: 083812345678", &[])]),
            mk_game("g-byu", "Pulsa By.U", "byu", "pulsa", "by-u.png", "img/banner-byu.jpg", "Isi ulang pulsa by.U instan 24 jam.", vec![mk_field("phone", "Nomor Handphone by.U", "text", "Contoh: 085112345678", &[])]),
            mk_game("g-telkomsel", "Pulsa Telkomsel", "telkomsel", "pulsa", "telkomsel.jpg", "img/banner-telkomsel.jpg", "Isi ulang pulsa Telkomsel murah dan cepat.", vec![mk_field("phone", "Nomor Handphone Telkomsel", "text", "Contoh: 081212345678", &[])]),
            mk_game("g-smartfren", "Pulsa Smartfren", "smartfren", "pulsa", "smartfren.jpg", "img/banner-smartfren.jpg", "Isi ulang pulsa Smartfren murah dan cepat.", vec![mk_field("phone", "Nomor Handphone Smartfren", "text", "Contoh: 088212345678", &[])]),
            mk_game("g-indosat", "Pulsa Indosat IM3", "indosat", "pulsa", "indoosat.png", "img/banner-indosat.jpg", "Isi ulang pulsa Indosat Ooredoo murah dan cepat.", vec![mk_field("phone", "Nomor Handphone Indosat", "text", "Contoh: 085712345678", &[])]),
            mk_game("g-shopeepay", "ShopeePay", "shopeepay", "ewallet", "shoopepay.png", "img/banner-shopeepay.jpg", "Top up saldo ShopeePay instan 24 jam.", vec![mk_field("phone", "Nomor HP ShopeePay", "text", "Contoh: 081234567890", &[])]),
            mk_game("g-dana", "DANA", "dana", "ewallet", "dana.jpg", "img/banner-dana.jpg", "Top up saldo DANA instan 24 jam.", vec![mk_field("phone", "Nomor HP DANA", "text", "Contoh: 081234567890", &[])]),
            mk_game("g-gopay", "GoPay", "gopay", "ewallet", "gopay.jpg", "img/banner-gopay.jpg", "Top up saldo GoPay instan 24 jam.", vec![mk_field("phone", "Nomor HP GoPay", "text", "Contoh: 081234567890", &[])]),
            mk_game("g-ovo", "OVO", "ovo", "ewallet", "ovo.jpg", "img/banner-ovo.jpg", "Top up saldo OVO instan 24 jam.", vec![mk_field("phone", "Nomor HP OVO", "text", "Contoh: 081234567890", &[])]),
            mk_game("g-grabpay", "GrabPay", "grabpay", "ewallet", "grabpay.png", "img/banner-grabpay.jpg", "Top up saldo GrabPay instan 24 jam.", vec![mk_field("phone", "Nomor HP Grab", "text", "Contoh: 081234567890", &[])]),
            mk_game("g-sakuku", "SakuKu", "sakuku", "ewallet", "sakuku.jpg", "img/banner-sakuku.jpg", "Top up saldo SakuKu (BCA) instan 24 jam.", vec![mk_field("phone", "Nomor HP SakuKu", "text", "Contoh: 081234567890", &[])]),
        ];

        let raw_products: &[(&str, &str, &str, i32, i32, bool, &str)] = &[
            ("p-ml-5", "g-mlbb", "5 Diamonds", 1500, 2000, false, "ml5"),
            ("p-ml-12", "g-mlbb", "12 Diamonds", 3500, 4000, false, "ml12"),
            ("p-ml-50", "g-mlbb", "50 Diamonds", 14000, 16000, false, "ml50"),
            ("p-ml-86", "g-mlbb", "86 Diamonds", 20000, 24000, false, "ml86"),
            ("p-ml-wdp", "g-mlbb", "Weekly Diamond Pass", 28000, 32000, true, "mlwdp"),
            ("p-ml-257", "g-mlbb", "257 Diamonds (234 + 23 Bonus)", 60000, 70000, false, "ml257"),
            ("p-ml-706", "g-mlbb", "706 Diamonds (625 + 81 Bonus)", 165000, 180000, true, "ml706"),
            ("p-ff-50", "g-ff", "50 Diamonds", 7000, 9000, false, "ff50"),
            ("p-ff-140", "g-ff", "140 Diamonds", 19000, 22000, false, "ff140"),
            ("p-ff-355", "g-ff", "355 Diamonds", 47000, 55000, true, "ff355"),
            ("p-ff-720", "g-ff", "720 Diamonds", 95000, 110000, true, "ff720"),
            ("p-pubg-60", "g-pubg", "60 UC", 14000, 16000, false, "pubg60"),
            ("p-pubg-325", "g-pubg", "325 UC", 69000, 79000, true, "pubg325"),
            ("p-pubg-660", "g-pubg", "660 UC", 139000, 155000, false, "pubg660"),
            ("p-val-125", "g-valorant", "125 Points", 15000, 18000, false, "val125"),
            ("p-val-700", "g-valorant", "700 Points", 79000, 85000, false, "val700"),
            ("p-val-1375", "g-valorant", "1375 Points", 149000, 165000, true, "val1375"),
            ("p-gen-60", "g-genshin", "60 Genesis Crystals", 15000, 16500, false, "gen60"),
            ("p-gen-welkin", "g-genshin", "Blessing of the Welkin Moon", 79000, 89000, true, "genwelkin"),
            ("p-steam-45", "g-steam", "Steam Wallet IDR 45.000", 52000, 56000, false, "steam45"),
            ("p-steam-60", "g-steam", "Steam Wallet IDR 60.000", 69000, 75000, true, "steam60"),
            ("p-gp-50", "g-googleplay", "Google Play Gift Card Rp 50.000", 53500, 59000, false, "gp50"),
            ("p-gp-100", "g-googleplay", "Google Play Gift Card Rp 100.000", 105000, 115000, true, "gp100"),
            ("p-xl-25", "g-xl", "Pulsa XL Rp 25.000", 26000, 27000, true, "xl25"),
            ("p-ax-25", "g-axis", "Pulsa Axis Rp 25.000", 26000, 27000, true, "ax25"),
            ("p-byu-25", "g-byu", "Pulsa by.U Rp 25.000", 26000, 27000, true, "byu25"),
            ("p-ts-25", "g-telkomsel", "Pulsa Telkomsel Rp 25.000", 26000, 27000, true, "ts25"),
            ("p-sf-25", "g-smartfren", "Pulsa Smartfren Rp 25.000", 26000, 27000, true, "sf25"),
            ("p-ind-25", "g-indosat", "Pulsa Indosat Rp 25.000", 26000, 27000, true, "ind25"),
            ("p-spay-50", "g-shopeepay", "ShopeePay Rp 50.000", 51000, 53000, true, "spay50"),
            ("p-dana-50", "g-dana", "DANA Rp 50.000", 51000, 53000, true, "dana50"),
            ("p-gopay-50", "g-gopay", "GoPay Rp 50.000", 51000, 53000, true, "gopay50"),
            ("p-ovo-50", "g-ovo", "OVO Rp 50.000", 51000, 53000, true, "ovo50"),
            ("p-grab-50", "g-grabpay", "GrabPay Rp 50.000", 51000, 53000, true, "grab50"),
            ("p-saku-50", "g-sakuku", "SakuKu Rp 50.000", 51500, 54000, true, "saku50"),
        ];

        let products = raw_products
            .iter()
            .map(|(id, gid, name, price, orig, pop, sku)| Product {
                id: (*id).to_string(),
                game_id: (*gid).to_string(),
                name: (*name).to_string(),
                price: *price,
                original_price: *orig,
                is_popular: *pop,
                is_active: true,
                buyer_sku_code: (*sku).to_string(),
                created_at: now,
            })
            .collect();

        let raw_pms: &[(&str, &str, &str, &str, &str, f64, &str)] = &[
            ("pm-qris", "QRIS (All Payment)", "QRIS", "qris", "percent", 0.0, "Bayar instan via GoPay, DANA, OVO, LinkAja, ShopeePay"),
            ("pm-dana", "DANA", "DANA", "ewallet", "percent", 1.5, "Biaya admin 1.5%"),
            ("pm-ovo", "OVO", "OVO", "ewallet", "percent", 1.5, "Biaya admin 1.5%"),
            ("pm-shopeepay", "ShopeePay", "SHOPEEPAY", "ewallet", "percent", 2.0, "Biaya admin 2%"),
            ("pm-gopay", "GoPay", "GOPAY", "ewallet", "percent", 1.5, "Biaya admin 1.5%"),
            ("pm-bca", "BCA Virtual Account", "BCA_VA", "va", "flat", 3000.0, "Dicek otomatis 24 jam"),
            ("pm-mandiri", "Mandiri Virtual Account", "MANDIRI_VA", "va", "flat", 3000.0, "Dicek otomatis 24 jam"),
            ("pm-bri", "BRI Virtual Account", "BRI_VA", "va", "flat", 3000.0, "Dicek otomatis 24 jam"),
            ("pm-alfa", "Alfamart", "ALFAMART", "retail", "flat", 2500.0, "Bayar di kasir Alfamart terdekat"),
            ("pm-indomaret", "Indomaret", "INDOMARET", "retail", "flat", 2500.0, "Bayar di kasir Indomaret terdekat"),
        ];

        let payment_methods = raw_pms
            .iter()
            .map(|(id, name, code, mtype, ftype, fval, info)| PaymentMethod {
                id: (*id).to_string(),
                name: (*name).to_string(),
                code: (*code).to_string(),
                method_type: (*mtype).to_string(),
                fee_type: (*ftype).to_string(),
                fee_value: *fval,
                info: (*info).to_string(),
                is_active: true,
                created_at: now,
            })
            .collect();

        let vouchers = vec![
            Voucher { id: "v-promo10".into(), code: "PROMO10".into(), voucher_type: "percent".into(), value: 10, max_usage: 100, usage_count: 0, is_active: true, created_at: now },
            Voucher { id: "v-coba5k".into(), code: "COBA5K".into(), voucher_type: "flat".into(), value: 5000, max_usage: 50, usage_count: 0, is_active: true, created_at: now },
            Voucher { id: "v-zaki2026".into(), code: "ZAKIATOPUP2026".into(), voucher_type: "percent".into(), value: 10, max_usage: 500, usage_count: 0, is_active: true, created_at: now },
        ];

        Ok(LocalData {
            users,
            games,
            products,
            payment_methods,
            vouchers,
            transactions: vec![],
            api_config: ApiConfig {
                id: 1,
                api_url: "https://api.digiflazz.com/v1".into(),
                api_key: String::new(),
                secret_key: String::new(),
                balance: 7_500_000,
                provider_name: "Digiflazz".into(),
            },
            api_logs: vec![],
            next_log_id: 1,
        })
    }

    pub fn get_user_by_username(&self, username: &str) -> Option<User> {
        let g = self.data.read().ok()?;
        g.users
            .iter()
            .find(|u| u.username.eq_ignore_ascii_case(username))
            .cloned()
    }

    pub fn list_users(&self) -> Vec<UserPublic> {
        self.data
            .read()
            .map(|g| g.users.iter().cloned().map(UserPublic::from).collect())
            .unwrap_or_default()
    }

    pub fn authenticate_user(&self, identifier: &str, password: &str) -> AppResult<User> {
        let clean = identifier.trim();
        let mut g = self.data.write().map_err(|_| AppError::Internal("Lock error".into()))?;
        let user = g
            .users
            .iter_mut()
            .find(|u| u.username.eq_ignore_ascii_case(clean) || u.gmail.eq_ignore_ascii_case(clean))
            .ok_or_else(|| AppError::Unauthorized("Username/Email atau Password salah!".into()))?;

        let (valid, upgrade) = verify_password(password, &user.password);
        if !valid {
            return Err(AppError::Unauthorized("Username/Email atau Password salah!".into()));
        }
        if upgrade {
            if let Ok(h) = hash_password(password) {
                user.password = h;
            }
        }
        let cloned = user.clone();
        drop(g);
        self.persist();
        Ok(cloned)
    }

    pub fn register_user(&self, req: &RegisterRequest) -> AppResult<User> {
        let username = req.username.trim();
        let gmail = req.gmail.trim().to_lowercase();
        let phone = req.phone.trim();
        if !is_valid_username(username) {
            return Err(AppError::BadRequest("Username hanya boleh huruf, angka, garis bawah (3-24 karakter)!".into()));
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

        let mut g = self.data.write().map_err(|_| AppError::Internal("Lock error".into()))?;
        if g.users.iter().any(|u| u.username.eq_ignore_ascii_case(username) || u.gmail.eq_ignore_ascii_case(&gmail)) {
            return Err(AppError::Conflict("Username atau Email sudah terdaftar!".into()));
        }
        let new_user = User {
            username: username.to_string(),
            gmail,
            phone: Some(phone.to_string()),
            password: hash_password(&req.password)?,
            role: "user".into(),
            points: 0,
            created_at: Utc::now(),
        };
        g.users.push(new_user.clone());
        drop(g);
        self.persist();
        Ok(new_user)
    }

    pub fn update_user_profile(&self, current: &str, req: &UpdateProfileRequest) -> AppResult<User> {
        let mut g = self.data.write().map_err(|_| AppError::Internal("Lock error".into()))?;
        let new_u = req.username.trim();
        let new_e = req.gmail.trim().to_lowercase();
        if !is_valid_username(new_u) || !is_valid_email(&new_e) {
            return Err(AppError::BadRequest("Username atau format email tidak valid!".into()));
        }
        if g.users.iter().any(|u| !u.username.eq_ignore_ascii_case(current) && (u.username.eq_ignore_ascii_case(new_u) || u.gmail.eq_ignore_ascii_case(&new_e))) {
            return Err(AppError::Conflict("Username atau Email sudah digunakan!".into()));
        }
        let user = g.users.iter_mut().find(|u| u.username.eq_ignore_ascii_case(current))
            .ok_or_else(|| AppError::NotFound("Pengguna tidak ditemukan.".into()))?;
        user.username = new_u.to_string();
        user.gmail = new_e;
        user.phone = Some(req.phone.trim().to_string());
        let cloned = user.clone();
        drop(g);
        self.persist();
        Ok(cloned)
    }

    pub fn change_user_password(&self, username: &str, req: &ChangePasswordRequest) -> AppResult<()> {
        if req.new_password.len() < 6 || req.new_password != req.confirm_password {
            return Err(AppError::BadRequest("Password baru minimal 6 karakter dan harus cocok.".into()));
        }
        let mut g = self.data.write().map_err(|_| AppError::Internal("Lock error".into()))?;
        let user = g.users.iter_mut().find(|u| u.username.eq_ignore_ascii_case(username))
            .ok_or_else(|| AppError::NotFound("Pengguna tidak ditemukan.".into()))?;
        let (ok, _) = verify_password(&req.current_password, &user.password);
        if !ok {
            return Err(AppError::Unauthorized("Password saat ini salah!".into()));
        }
        user.password = hash_password(&req.new_password)?;
        drop(g);
        self.persist();
        Ok(())
    }

    pub fn delete_user_account(&self, username: &str) -> AppResult<()> {
        let mut g = self.data.write().map_err(|_| AppError::Internal("Lock error".into()))?;
        if g.users.iter().any(|u| u.username.eq_ignore_ascii_case(username) && u.role == "admin") {
            return Err(AppError::Forbidden("Akun Administrator utama tidak dapat dihapus.".into()));
        }
        g.users.retain(|u| !u.username.eq_ignore_ascii_case(username));
        drop(g);
        self.persist();
        Ok(())
    }

    pub fn admin_set_user_points(&self, username: &str, points: i32) -> AppResult<UserPublic> {
        if points < 0 {
            return Err(AppError::BadRequest("Poin tidak boleh negatif!".into()));
        }
        let mut g = self.data.write().map_err(|_| AppError::Internal("Lock error".into()))?;
        let user = g.users.iter_mut().find(|u| u.username.eq_ignore_ascii_case(username))
            .ok_or_else(|| AppError::NotFound("Pengguna tidak ditemukan.".into()))?;
        user.points = points;
        let pub_u = UserPublic::from(user.clone());
        drop(g);
        self.persist();
        Ok(pub_u)
    }

    pub fn list_games(&self, include_inactive: bool) -> Vec<Game> {
        let g = self.data.read().unwrap();
        let mut list: Vec<Game> = g.games.iter().filter(|x| include_inactive || x.is_active).cloned().collect();
        list.sort_by(|a, b| a.name.cmp(&b.name));
        list
    }

    pub fn list_games_with_min_price(&self) -> Vec<GameWithMinPrice> {
        let g = self.data.read().unwrap();
        let mut out: Vec<GameWithMinPrice> = g.games.iter().filter(|x| x.is_active).map(|game| {
            let min_price = g.products.iter()
                .filter(|p| p.game_id == game.id && p.is_active)
                .map(|p| p.price as i64)
                .min()
                .unwrap_or(0);
            GameWithMinPrice { game: game.clone(), min_price }
        }).collect();
        out.sort_by(|a, b| a.game.name.cmp(&b.game.name));
        out
    }

    pub fn get_game_by_slug(&self, slug: &str) -> Option<Game> {
        let g = self.data.read().ok()?;
        g.games.iter().find(|x| x.slug == slug).cloned()
    }

    pub fn save_game(&self, req: &SaveGameRequest) -> AppResult<Game> {
        let mut g = self.data.write().map_err(|_| AppError::Internal("Lock error".into()))?;
        let id = req.id.as_deref().filter(|s| !s.trim().is_empty()).map(ToOwned::to_owned).unwrap_or_else(|| generate_short_id("g"));
        let game = Game {
            id: id.clone(),
            name: req.name.trim().to_string(),
            slug: req.slug.trim().to_lowercase(),
            category: req.category.trim().to_lowercase(),
            logo: req.logo.clone().unwrap_or_default(),
            banner: req.banner.trim().to_string(),
            description: req.description.trim().to_string(),
            fields: req.fields.clone(),
            is_active: req.is_active.unwrap_or(true),
            created_at: Utc::now(),
        };
        if let Some(existing) = g.games.iter_mut().find(|x| x.id == id) {
            *existing = game.clone();
        } else {
            g.games.push(game.clone());
        }
        drop(g);
        self.persist();
        Ok(game)
    }

    pub fn toggle_game_active(&self, id: &str, active: bool) -> AppResult<Game> {
        let mut g = self.data.write().map_err(|_| AppError::Internal("Lock error".into()))?;
        let game = g.games.iter_mut().find(|x| x.id == id).ok_or_else(|| AppError::NotFound("Game tidak ditemukan.".into()))?;
        game.is_active = active;
        let out = game.clone();
        drop(g);
        self.persist();
        Ok(out)
    }

    pub fn delete_game(&self, id: &str) {
        if let Ok(mut g) = self.data.write() {
            g.games.retain(|x| x.id != id);
            g.products.retain(|p| p.game_id != id);
        }
        self.persist();
    }

    pub fn list_products_by_game(&self, game_id: &str, include_inactive: bool) -> Vec<Product> {
        let g = self.data.read().unwrap();
        let mut list: Vec<Product> = g.products.iter().filter(|p| p.game_id == game_id && (include_inactive || p.is_active)).cloned().collect();
        list.sort_by_key(|p| p.price);
        list
    }

    pub fn list_all_products(&self) -> Vec<Product> {
        let g = self.data.read().unwrap();
        let mut list = g.products.clone();
        list.sort_by(|a, b| a.game_id.cmp(&b.game_id).then(a.price.cmp(&b.price)));
        list
    }

    pub fn save_product(&self, req: &SaveProductRequest) -> AppResult<Product> {
        let mut g = self.data.write().map_err(|_| AppError::Internal("Lock error".into()))?;
        let id = req.id.as_deref().filter(|s| !s.trim().is_empty()).map(ToOwned::to_owned).unwrap_or_else(|| generate_short_id("p"));
        let prod = Product {
            id: id.clone(),
            game_id: req.game_id.clone(),
            name: req.name.trim().to_string(),
            price: req.price,
            original_price: req.original_price.unwrap_or(((req.price as f64) * 1.15).round() as i32),
            is_popular: req.is_popular,
            is_active: req.is_active.unwrap_or(true),
            buyer_sku_code: req.buyer_sku_code.trim().to_string(),
            created_at: Utc::now(),
        };
        if let Some(existing) = g.products.iter_mut().find(|p| p.id == id) {
            *existing = prod.clone();
        } else {
            g.products.push(prod.clone());
        }
        drop(g);
        self.persist();
        Ok(prod)
    }

    pub fn toggle_product_active(&self, id: &str, active: bool) -> AppResult<Product> {
        let mut g = self.data.write().map_err(|_| AppError::Internal("Lock error".into()))?;
        let p = g.products.iter_mut().find(|x| x.id == id).ok_or_else(|| AppError::NotFound("Produk tidak ditemukan.".into()))?;
        p.is_active = active;
        let out = p.clone();
        drop(g);
        self.persist();
        Ok(out)
    }

    pub fn delete_product(&self, id: &str) {
        if let Ok(mut g) = self.data.write() {
            g.products.retain(|p| p.id != id);
        }
        self.persist();
    }

    pub fn list_payment_methods(&self, include_inactive: bool) -> Vec<PaymentMethod> {
        let g = self.data.read().unwrap();
        g.payment_methods.iter().filter(|pm| include_inactive || pm.is_active).cloned().collect()
    }

    pub fn save_payment_method(&self, req: &SavePaymentRequest) -> AppResult<PaymentMethod> {
        let mut g = self.data.write().map_err(|_| AppError::Internal("Lock error".into()))?;
        let id = req.id.as_deref().filter(|s| !s.trim().is_empty()).map(ToOwned::to_owned).unwrap_or_else(|| generate_short_id("pm"));
        let pm = PaymentMethod {
            id: id.clone(),
            name: req.name.trim().to_string(),
            code: req.code.trim().to_uppercase(),
            method_type: req.r#type.trim().to_string(),
            fee_type: req.fee_type.trim().to_string(),
            fee_value: req.fee_value,
            info: req.info.trim().to_string(),
            is_active: req.is_active.unwrap_or(true),
            created_at: Utc::now(),
        };
        if let Some(existing) = g.payment_methods.iter_mut().find(|x| x.id == id) {
            *existing = pm.clone();
        } else {
            g.payment_methods.push(pm.clone());
        }
        drop(g);
        self.persist();
        Ok(pm)
    }

    pub fn toggle_payment_active(&self, id: &str, active: bool) -> AppResult<PaymentMethod> {
        let mut g = self.data.write().map_err(|_| AppError::Internal("Lock error".into()))?;
        let pm = g.payment_methods.iter_mut().find(|x| x.id == id).ok_or_else(|| AppError::NotFound("Metode pembayaran tidak ditemukan.".into()))?;
        pm.is_active = active;
        let out = pm.clone();
        drop(g);
        self.persist();
        Ok(out)
    }

    pub fn list_vouchers(&self) -> Vec<Voucher> {
        self.data.read().map(|g| g.vouchers.clone()).unwrap_or_default()
    }

    pub fn check_voucher_code(&self, raw_code: &str) -> AppResult<Voucher> {
        let code = raw_code.trim().to_uppercase();
        let g = self.data.read().map_err(|_| AppError::Internal("Lock error".into()))?;
        let v = g.vouchers.iter().find(|x| x.code.eq_ignore_ascii_case(&code)).cloned()
            .ok_or_else(|| AppError::NotFound("Kode voucher tidak ditemukan!".into()))?;
        if !v.is_active {
            return Err(AppError::BadRequest("Voucher sudah tidak aktif!".into()));
        }
        if v.usage_count >= v.max_usage {
            return Err(AppError::BadRequest("Voucher sudah melebihi batas penggunaan!".into()));
        }
        Ok(v)
    }

    pub fn save_voucher(&self, req: &SaveVoucherRequest) -> AppResult<Voucher> {
        let mut g = self.data.write().map_err(|_| AppError::Internal("Lock error".into()))?;
        let id = req.id.as_deref().filter(|s| !s.trim().is_empty()).map(ToOwned::to_owned).unwrap_or_else(|| generate_short_id("v"));
        let v = Voucher {
            id: id.clone(),
            code: req.code.trim().to_uppercase(),
            voucher_type: req.r#type.trim().to_string(),
            value: req.value,
            max_usage: req.max_usage.max(1),
            usage_count: 0,
            is_active: req.is_active.unwrap_or(true),
            created_at: Utc::now(),
        };
        if let Some(existing) = g.vouchers.iter_mut().find(|x| x.id == id) {
            *existing = v.clone();
        } else {
            g.vouchers.push(v.clone());
        }
        drop(g);
        self.persist();
        Ok(v)
    }

    pub fn delete_voucher(&self, id: &str) {
        if let Ok(mut g) = self.data.write() {
            g.vouchers.retain(|v| v.id != id);
        }
        self.persist();
    }

    pub fn create_transaction(&self, req: &CreateOrderRequest, auth_user: Option<&str>) -> AppResult<TransactionDetail> {
        let whatsapp = normalize_phone(&req.whatsapp);
        if !is_valid_phone(&whatsapp) {
            return Err(AppError::BadRequest("Nomor WhatsApp tidak valid!".into()));
        }
        let mut g = self.data.write().map_err(|_| AppError::Internal("Lock error".into()))?;
        let game = g.games.iter().find(|x| x.id == req.game_id && x.is_active).cloned()
            .ok_or_else(|| AppError::NotFound("Game tidak tersedia.".into()))?;
        if game.category == "pulsa" {
            if let Some(phone_val) = req.account_data.get("phone").and_then(Value::as_str) {
                if !validate_pulsa_prefix(&game.slug, phone_val) {
                    return Err(AppError::BadRequest(format!("Nomor HP tidak sesuai dengan prefix {}!", game.name)));
                }
            }
        }
        let product = g.products.iter().find(|p| p.id == req.product_id && p.game_id == game.id && p.is_active).cloned()
            .ok_or_else(|| AppError::NotFound("Produk tidak tersedia.".into()))?;
        let pm = g.payment_methods.iter().find(|m| m.id == req.payment_method_id && m.is_active).cloned()
            .ok_or_else(|| AppError::NotFound("Metode pembayaran tidak tersedia.".into()))?;

        let base_price = product.price as i64;
        let admin_fee = pm.calculate_fee(base_price);
        let subtotal = base_price + admin_fee;

        let mut discount: i64 = 0;
        let mut v_code: Option<String> = None;
        if let Some(code) = req.voucher_code.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            let v = g.vouchers.iter_mut().find(|x| x.code.eq_ignore_ascii_case(code))
                .ok_or_else(|| AppError::BadRequest("Kode voucher tidak ditemukan!".into()))?;
            if !v.is_active || v.usage_count >= v.max_usage {
                return Err(AppError::BadRequest("Voucher tidak aktif atau kuota habis!".into()));
            }
            discount = if v.voucher_type == "percent" {
                ((subtotal as f64) * (v.value as f64 / 100.0)).round() as i64
            } else {
                (v.value as i64).min(subtotal)
            };
            v.usage_count += 1;
            v_code = Some(v.code.clone());
        }

        let mut points_used: i64 = 0;
        let mut points_earned: i64 = 0;
        if let Some(uname) = auth_user {
            if let Some(u) = g.users.iter_mut().find(|u| u.username.eq_ignore_ascii_case(uname)) {
                let after_voucher = (subtotal - discount).max(0);
                if req.use_points && u.points > 0 {
                    points_used = (u.points as i64).min(after_voucher);
                    u.points -= points_used as i32;
                }
                points_earned = ((base_price as f64) * 0.01).round() as i64;
            }
        }

        let total_amount = (subtotal - discount - points_used).max(0);
        let now = Utc::now();
        let invoice_id = generate_invoice_id();
        let tx = TransactionDetail {
            id: generate_short_id("tx"),
            invoice_id: invoice_id.clone(),
            username: auth_user.map(ToOwned::to_owned),
            whatsapp,
            account_data: req.account_data.clone(),
            product_id: product.id.clone(),
            product_name: product.name.clone(),
            game_id: game.id.clone(),
            game_name: game.name.clone(),
            game_category: game.category.clone(),
            base_price: base_price as i32,
            admin_fee: admin_fee as i32,
            discount_amount: discount as i32,
            total_amount: total_amount as i32,
            points_earned: points_earned as i32,
            points_used: points_used as i32,
            payment_method_id: Some(pm.id.clone()),
            payment_method_name: pm.name.clone(),
            payment_method_code: pm.code.clone(),
            payment_method_type: pm.method_type.clone(),
            voucher_code: v_code,
            status: "PENDING".into(),
            status_history: vec![StatusHistoryEntry {
                status: "PENDING".into(),
                date: now.to_rfc3339(),
                note: "Pesanan dibuat. Menunggu pembayaran.".into(),
            }],
            purchase_note: String::new(),
            created_at: now,
            expires_at: now + Duration::hours(24),
        };
        g.api_config.balance = (g.api_config.balance - base_price).max(0);
        let log_id = g.next_log_id;
        g.next_log_id += 1;
        g.api_logs.insert(0, ApiLog {
            id: log_id,
            timestamp: now,
            action: "DIGIFLAZZ_TRX_POST".into(),
            request: json!({"ref_id": invoice_id, "buyer_sku_code": product.buyer_sku_code}).to_string(),
            response: json!({"status": "PROSES", "price": base_price}).to_string(),
        });
        g.transactions.insert(0, tx.clone());
        drop(g);
        self.persist();
        Ok(tx)
    }

    pub fn get_transaction_by_invoice(&self, id_or_inv: &str) -> Option<TransactionDetail> {
        let g = self.data.read().ok()?;
        g.transactions.iter().find(|t| t.invoice_id == id_or_inv || t.id == id_or_inv).cloned()
    }

    pub fn list_transactions(&self) -> Vec<TransactionDetail> {
        self.data.read().map(|g| g.transactions.clone()).unwrap_or_default()
    }

    pub fn list_user_transactions(&self, username: &str) -> Vec<TransactionDetail> {
        let g = self.data.read().unwrap();
        g.transactions.iter().filter(|t| t.username.as_deref().map(|u| u.eq_ignore_ascii_case(username)).unwrap_or(false)).cloned().collect()
    }

    pub fn search_transactions(&self, query: &str) -> Vec<TransactionDetail> {
        let clean = query.trim();
        if clean.len() < 10 {
            return vec![];
        }
        let g = self.data.read().unwrap();
        let upper = clean.to_uppercase();
        if upper.starts_with("INV-") {
            if upper.len() < 12 {
                return vec![];
            }
            return g
                .transactions
                .iter()
                .filter(|t| t.invoice_id.eq_ignore_ascii_case(&upper))
                .cloned()
                .collect();
        }
        let norm = normalize_phone(clean);
        if norm.len() < 10 || !norm.chars().all(|c| c.is_ascii_digit()) {
            return vec![];
        }
        g.transactions
            .iter()
            .filter(|t| t.whatsapp == norm)
            .cloned()
            .collect()
    }

    pub fn update_transaction_status(&self, id_or_inv: &str, new_status: &str, note: Option<&str>) -> AppResult<TransactionDetail> {
        let status = new_status.trim().to_uppercase();
        if !matches!(status.as_str(), "PENDING" | "SUCCESS" | "FAILED") {
            return Err(AppError::BadRequest("Status tidak valid.".into()));
        }
        let mut g = self.data.write().map_err(|_| AppError::Internal("Lock error".into()))?;
        let idx = g.transactions.iter().position(|t| t.invoice_id == id_or_inv || t.id == id_or_inv)
            .ok_or_else(|| AppError::NotFound("Transaksi tidak ditemukan.".into()))?;
        let old = g.transactions[idx].status.clone();
        let uname = g.transactions[idx].username.clone();
        let pts_earned = g.transactions[idx].points_earned;
        let pts_used = g.transactions[idx].points_used;
        let base_price = g.transactions[idx].base_price as i64;
        let vcode = g.transactions[idx].voucher_code.clone();

        g.transactions[idx].status = status.clone();
        g.transactions[idx].status_history.push(StatusHistoryEntry {
            status: status.clone(),
            date: Utc::now().to_rfc3339(),
            note: note.unwrap_or("Status diperbarui.").to_string(),
        });

        if old == "PENDING" && status == "SUCCESS" {
            if let Some(u_name) = uname {
                if let Some(u) = g.users.iter_mut().find(|u| u.username.eq_ignore_ascii_case(&u_name)) {
                    u.points += pts_earned;
                }
            }
        } else if old == "PENDING" && status == "FAILED" {
            if let Some(u_name) = uname {
                if let Some(u) = g.users.iter_mut().find(|u| u.username.eq_ignore_ascii_case(&u_name)) {
                    u.points += pts_used;
                }
            }
            g.api_config.balance += base_price;
            if let Some(vc) = vcode {
                if let Some(v) = g.vouchers.iter_mut().find(|v| v.code.eq_ignore_ascii_case(&vc)) {
                    v.usage_count = (v.usage_count - 1).max(0);
                }
            }
        }
        let out = g.transactions[idx].clone();
        drop(g);
        self.persist();
        Ok(out)
    }

    pub fn update_transaction_note(&self, id_or_inv: &str, note: &str) -> AppResult<TransactionDetail> {
        let mut g = self.data.write().map_err(|_| AppError::Internal("Lock error".into()))?;
        let tx = g.transactions.iter_mut().find(|t| t.invoice_id == id_or_inv || t.id == id_or_inv)
            .ok_or_else(|| AppError::NotFound("Transaksi tidak ditemukan.".into()))?;
        tx.purchase_note = note.trim().to_string();
        let out = tx.clone();
        drop(g);
        self.persist();
        Ok(out)
    }

    pub fn get_dashboard_stats(&self) -> DashboardStats {
        let g = self.data.read().unwrap();
        let success_count = g.transactions.iter().filter(|t| t.status == "SUCCESS").count() as i64;
        let pending_count = g.transactions.iter().filter(|t| t.status == "PENDING").count() as i64;
        let total_revenue = g.transactions.iter().filter(|t| t.status == "SUCCESS").map(|t| t.total_amount as i64).sum();
        let games_count = g.games.iter().filter(|x| x.is_active).count() as i64;
        DashboardStats {
            total_revenue,
            success_count,
            pending_count,
            total_count: g.transactions.len() as i64,
            games_count,
        }
    }

    pub fn get_api_config(&self) -> ApiConfig {
        self.data.read().unwrap().api_config.clone()
    }

    pub fn save_api_config(&self, req: &SaveApiConfigRequest) -> ApiConfig {
        let mut g = self.data.write().unwrap();
        g.api_config.api_url = req.api_url.trim().to_string();
        if !req.api_key.trim().is_empty() {
            g.api_config.api_key = req.api_key.trim().to_string();
        }
        if !req.secret_key.trim().is_empty() {
            g.api_config.secret_key = req.secret_key.trim().to_string();
        }
        g.api_config.balance = req.balance.max(0);
        g.api_config.provider_name = req.provider_name.trim().to_string();
        let out = g.api_config.clone();
        drop(g);
        self.persist();
        out
    }

    pub fn list_api_logs(&self) -> Vec<ApiLog> {
        self.data.read().unwrap().api_logs.clone()
    }

    pub fn clear_api_logs(&self) {
        if let Ok(mut g) = self.data.write() {
            g.api_logs.clear();
        }
        self.persist();
    }

    pub fn sync_third_party_products(&self) -> usize {
        let mut g = self.data.write().unwrap();
        let mut added = 0;
        let items: &[(&str, &str, i32, bool, &str)] = &[
            ("mobile-legends", "86 Diamonds (API)", 19500, false, "api_ml86"),
            ("mobile-legends", "172 Diamonds (API)", 38000, true, "api_ml172"),
            ("free-fire", "140 Diamonds (API)", 18200, false, "api_ff140"),
            ("pubg-mobile", "325 UC (API)", 65000, true, "api_pubg325"),
        ];
        for (slug, name, price, pop, sku) in items {
            if let Some(gid) = g.games.iter().find(|x| x.slug == *slug).map(|x| x.id.clone()) {
                if !g.products.iter().any(|p| p.game_id == gid && p.name == *name) {
                    g.products.push(Product {
                        id: generate_short_id("p-api"),
                        game_id: gid,
                        name: (*name).to_string(),
                        price: *price,
                        original_price: ((*price as f64) * 1.15).round() as i32,
                        is_popular: *pop,
                        is_active: true,
                        buyer_sku_code: (*sku).to_string(),
                        created_at: Utc::now(),
                    });
                    added += 1;
                }
            }
        }
        drop(g);
        self.persist();
        added
    }
}
