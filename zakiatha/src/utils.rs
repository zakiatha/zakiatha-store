use chrono::{DateTime, FixedOffset, Utc};
use rand::Rng;

/// Format integer Rupiah value as Indonesian currency string (e.g., "Rp 20.000").
pub fn format_rupiah(amount: i64) -> String {
    let negative = amount < 0;
    let digits = amount.unsigned_abs().to_string();
    let mut result = String::with_capacity(digits.len() + digits.len() / 3 + 4);
    for (idx, ch) in digits.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            result.push('.');
        }
        result.push(ch);
    }
    let formatted: String = result.chars().rev().collect();
    if negative {
        format!("-Rp {}", formatted)
    } else {
        format!("Rp {}", formatted)
    }
}

/// Format integer with Indonesian thousands separator (e.g., "25.000").
pub fn format_number(val: i64) -> String {
    let negative = val < 0;
    let digits = val.unsigned_abs().to_string();
    let mut result = String::with_capacity(digits.len() + digits.len() / 3);
    for (idx, ch) in digits.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            result.push('.');
        }
        result.push(ch);
    }
    let formatted: String = result.chars().rev().collect();
    if negative {
        format!("-{}", formatted)
    } else {
        formatted
    }
}

/// Format UTC timestamp in WIB (UTC+7) Indonesian readable format.
pub fn format_wib(dt: DateTime<Utc>) -> String {
    let wib = FixedOffset::east_opt(7 * 3600).unwrap();
    let local = dt.with_timezone(&wib);
    local.format("%d %b %Y, %H:%M WIB").to_string()
}

/// Normalize Indonesian mobile phone number to local `08...` format.
pub fn normalize_phone(raw: &str) -> String {
    let clean: String = raw
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '+')
        .collect();
    if let Some(rest) = clean.strip_prefix("+62") {
        format!("0{}", rest)
    } else if let Some(rest) = clean.strip_prefix("62") {
        format!("0{}", rest)
    } else {
        clean
    }
}

/// Validate Indonesian cellular prefix for Pulsa providers.
pub fn validate_pulsa_prefix(slug: &str, raw_phone: &str) -> bool {
    let phone = normalize_phone(raw_phone);
    if phone.len() < 9 || phone.len() > 15 {
        return false;
    }
    let prefixes: &[&str] = match slug {
        "xl" => &["0817", "0818", "0819", "0859", "0877", "0878"],
        "axis" => &["0831", "0832", "0833", "0838"],
        "byu" => &["0851"],
        "telkomsel" => &[
            "0811", "0812", "0813", "0821", "0822", "0823", "0852", "0853", "0851",
        ],
        "smartfren" => &[
            "0881", "0882", "0883", "0884", "0885", "0886", "0887", "0888", "0889",
        ],
        "indosat" => &["0815", "0816", "0855", "0856", "0857", "0858"],
        _ => return true,
    };
    prefixes.iter().any(|p| phone.starts_with(p))
}

/// Generate a non-enumerable random invoice ID (`INV-YYYYMMDD-XXXXXXXX`).
pub fn generate_invoice_id() -> String {
    const CHARSET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rng = rand::thread_rng();
    let token: String = (0..8)
        .map(|_| {
            let idx = rng.gen_range(0..CHARSET.len());
            CHARSET[idx] as char
        })
        .collect();
    let date = Utc::now().format("%Y%m%d");
    format!("INV-{}-{}", date, token)
}

/// Generate a random prefixed ID (e.g., `tx-a9f3k1b2`, `g-...`, `p-...`).
pub fn generate_short_id(prefix: &str) -> String {
    const CHARSET: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng = rand::thread_rng();
    let token: String = (0..9)
        .map(|_| {
            let idx = rng.gen_range(0..CHARSET.len());
            CHARSET[idx] as char
        })
        .collect();
    format!("{}-{}", prefix, token)
}

/// Generate deterministic payment VA number based on payment code & WhatsApp number.
pub fn compute_va_number(payment_code: &str, whatsapp: &str) -> String {
    let prefix = match payment_code {
        "BCA_VA" => "88068",
        "MANDIRI_VA" => "89022",
        "BNI_VA" => "88081",
        "BRI_VA" => "88102",
        "BSI_VA" => "88451",
        "CIMB_VA" => "88022",
        _ => "88102",
    };
    let clean = normalize_phone(whatsapp);
    let suffix = if clean.len() > 2 {
        &clean[2..]
    } else {
        "81234567890"
    };
    format!("{}{}", prefix, suffix)
}

/// Generate deterministic retail payment code from invoice ID.
pub fn compute_retail_code(invoice_id: &str) -> String {
    let mut acc: u64 = 100_000_000;
    for b in invoice_id.bytes() {
        acc = acc.wrapping_mul(31).wrapping_add(b as u64);
    }
    let digits = 100_000_000 + (acc % 899_999_999);
    format!("ZK-{}", digits)
}

/// Generate deterministic voucher serial number for completed voucher transactions.
pub fn compute_voucher_sn(game_id: &str, invoice_id: &str) -> String {
    let prefix = game_id
        .strip_prefix("g-")
        .unwrap_or(game_id)
        .to_uppercase();
    let mut h1: u64 = 10_000;
    let mut h2: u64 = 100_000;
    for (i, b) in invoice_id.bytes().enumerate() {
        if i % 2 == 0 {
            h1 = h1.wrapping_mul(37).wrapping_add(b as u64);
        } else {
            h2 = h2.wrapping_mul(41).wrapping_add(b as u64);
        }
    }
    format!(
        "{}-{}-{}",
        prefix,
        10_000 + (h1 % 89_999),
        100_000 + (h2 % 899_999)
    )
}

/// Validate username format: 3-24 alphanumeric or underscore characters.
pub fn is_valid_username(username: &str) -> bool {
    let len = username.len();
    (3..=24).contains(&len)
        && username
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Validate email format without external regex dependency.
pub fn is_valid_email(email: &str) -> bool {
    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 {
        return false;
    }
    let (local, domain) = (parts[0], parts[1]);
    !local.is_empty()
        && !domain.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !email.chars().any(char::is_whitespace)
}

/// Validate phone format: 9-16 digits/plus characters.
pub fn is_valid_phone(phone: &str) -> bool {
    let len = phone.len();
    (9..=16).contains(&len) && phone.chars().all(|c| c.is_ascii_digit() || c == '+')
}

/// Game help instructions shown on the detail page sidebar & guide modal.
pub fn game_instructions(slug: &str) -> &'static str {
    match slug {
        "mobile-legends" => "Untuk mengetahui User ID Anda, klik menu profil di pojok kiri atas pada menu utama game. User ID terlihat di bawah Nickname Anda. Masukkan User ID dan Zone ID Anda (contoh: 12345678 dan 1234).",
        "free-fire" => "Untuk menemukan Player ID Anda, ketuk profil di pojok kiri atas pada menu utama game. Player ID terletak di bawah nama karakter Anda.",
        "pubg-mobile" => "Untuk menemukan Character ID PUBG Mobile Anda, buka profil di dalam game. Character ID berupa deretan angka di bagian atas profil Anda.",
        "valorant" => "Masukkan Riot ID beserta Tagline Anda. Formatnya berupa Username#Tagline (contoh: Budi#ID1).",
        "genshin-impact" => "UID dapat ditemukan di pojok kanan bawah layar game atau di menu Paimon. Pastikan memilih Server yang benar agar Genesis Crystals masuk ke akun Anda.",
        "steam-wallet" | "google-play" => "Masukkan alamat Gmail aktif dan nomor HP Anda. Kode voucher / serial number akan diterbitkan otomatis setelah pembayaran terverifikasi.",
        _ => "Masukkan detail akun atau nomor HP tujuan Anda dengan benar. Pengisian top-up diproses otomatis 24 jam berdasarkan data yang Anda masukkan.",
    }
}

/// Category display badge label.
pub fn category_label(category: &str) -> &'static str {
    match category {
        "mobile" => "Mobile",
        "pc" => "PC",
        "voucher" => "Voucher",
        "ewallet" => "E-Wallet",
        "pulsa" => "Isi Pulsa",
        _ => "Lainnya",
    }
}

/// Mask sensitive phone numbers for public/unauthenticated responses (e.g., `0812****7890`).
pub fn mask_phone(phone: &str) -> String {
    let chars: Vec<char> = phone.chars().collect();
    if chars.len() <= 6 {
        return "****".to_string();
    }
    let head: String = chars[..4].iter().collect();
    let tail: String = chars[chars.len() - 3..].iter().collect();
    format!("{}****{}", head, tail)
}

/// Mask secret API keys for display in Admin UI without revealing raw credentials.
pub fn mask_secret(secret: &str) -> String {
    let trimmed = secret.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 6 {
        return "********".to_string();
    }
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("••••••••{}", tail)
}

/// Validate safe banner/image URL: allow only relative `img/` or `/img/` paths (no traversal) or `https://`.
pub fn is_safe_asset_url(raw: &str) -> bool {
    let s = raw.trim();
    if s.is_empty() || s.contains("..") || s.chars().any(char::is_control) {
        return false;
    }
    if s.starts_with("https://") {
        return true;
    }
    s.starts_with("img/") || s.starts_with("/img/") || s.starts_with("/static/")
}

/// Validate outbound reseller API URL: must be `https://` and block localhost/private/metadata SSRF hosts.
pub fn is_safe_outbound_https_url(raw: &str) -> bool {
    let s = raw.trim();
    let Some(rest) = s.strip_prefix("https://") else {
        return false;
    };
    if rest.is_empty() || s.chars().any(char::is_control) || s.contains('@') {
        return false;
    }
    let authority = rest.split('/').next().unwrap_or("");
    let host = authority
        .split(':')
        .next()
        .unwrap_or("")
        .trim()
        .to_lowercase();

    if host.is_empty()
        || host == "localhost"
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host.starts_with("127.")
        || host.starts_with("10.")
        || host.starts_with("169.254.")
        || host.starts_with("192.168.")
        || host.starts_with("0.")
        || host == "::1"
        || host.starts_with('[')
    {
        return false;
    }
    // Block RFC1918 172.16.0.0/12
    if let Some(after_172) = host.strip_prefix("172.") {
        if let Some(second_octet) = after_172.split('.').next().and_then(|o| o.parse::<u8>().ok()) {
            if (16..=31).contains(&second_octet) {
                return false;
            }
        }
    }
    host.contains('.')
}
