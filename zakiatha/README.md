---
title: ZakiTopup — Full-Stack Rust Top-Up Store
version: 2.0.0
stack:
  - Rust (Axum 0.8 + Tokio)
  - Askama SSR
  - PostgreSQL / Supabase (SQLx)
  - Argon2id + HS256 HttpOnly JWT
tags:
  - rust
  - axum
  - askama
  - sqlx
  - postgresql
  - supabase
  - ecommerce
---

# ZakiTopup — Full-Stack Rust Web Application

Platform toko top-up game, pulsa seluler, voucher digital, dan e-wallet berbasis **Full-Stack Rust** (`Axum 0.8` + `Askama SSR` + `SQLx PostgreSQL`). Seluruh logika bisnis, kalkulasi harga, validasi voucher, mutasi poin, autentikasi, serta akses database dijalankan secara **otoritatif di server Rust** (pola *Backend-for-Frontend* tanpa mengekspos kredensial database ke browser).

> [!IMPORTANT]
> **Keamanan Kredensial**: Repositori ini **tidak** menyertakan file `.env` maupun kredensial database/API sungguhan. Seluruh contoh URL, domain, dan kunci pada panduan ini hanyalah **placeholder generik** yang wajib Anda ganti dengan milik Anda sendiri.

---

## 1. Fitur Utama

- **Etalase SSR Cepat (19+ Layanan Bawaan)**: Game Mobile (Mobile Legends, Free Fire, PUBG Mobile, Genshin Impact), Game PC (Valorant), Voucher Digital (Steam Wallet, Google Play), Pulsa Operator Indonesia (XL, Axis, By.U, Telkomsel, Smartfren, Indosat dengan validasi prefix otomatis), dan E-Wallet (DANA, GoPay, OVO, ShopeePay, GrabPay, SakuKu).
- **Wizard Pembelian 4 Langkah**: Input data akun dinamis per game, pilih nominal dengan filter kategori, pilih kanal pembayaran (QRIS, E-Wallet, Virtual Account, Gerai Retail) + kalkulasi biaya admin otomatis, kode voucher diskon, dan pemotongan saldo poin.
- **Sistem Invoice & Pelacakan Pesanan**: Generator ID invoice acak non-enumerable (`INV-YYYYMMDD-XXXXXXXX`), hitung mundur batas bayar 24 jam, cetak struk/PDF, serta pencarian exact-match dengan masking nomor HP untuk melindungi privasi pelanggan.
- **Akun Member & Poin Cashback**: Registrasi, login, manajemen profil, ganti password, riwayat pesanan berfilter tanggal/status, dan cashback poin otomatis 1% saat transaksi sukses.
- **Dashboard Admin 7 Tab**: Statistik pendapatan real-time, kelola transaksi, CRUD katalog game, CRUD produk nominal + kode SKU provider, toggle metode pembayaran, manajemen poin user, CRUD voucher diskon, serta konfigurasi & log API reseller pihak ketiga.
- **Hardening Keamanan Bawaan**: Argon2id password hashing, HS256 JWT dalam cookie `HttpOnly`/`SameSite=Lax` dengan revokasi server-side, validasi CSRF (`Sec-Fetch-Site` + `Origin`), rate limiting berbasis `ConnectInfo<SocketAddr>`, perlindungan brute-force login per-IP & per-akun, pencegahan SSRF pada URL API reseller, dan security headers lengkap (`CSP`, `HSTS`, `X-Frame-Options: DENY`, `nosniff`).

---

## 2. Arsitektur Sistem

```mermaid
flowchart LR
    Browser["Browser Pengguna<br/>(HTML SSR + static/js/app.js)"]
    Proxy["Reverse Proxy / HTTPS<br/>(Cloudflare / Nginx / Railway)"]
    Middleware["Rust Security Middleware<br/>(Rate Limit, IP Ban, CSRF, CSP/HSTS)"]
    Pages["SSR Routes (Askama)<br/>/, /game/:slug, /invoice/:id,<br/>/track, /settings, /admin"]
    API["REST API (Axum JSON)<br/>/api/catalog, /api/orders,<br/>/api/auth/*, /api/admin/*"]
    Repo["Database Layer (SQLx)<br/>Atomic Transactions (FOR UPDATE)"]
    PG[("PostgreSQL / Supabase<br/>(DATABASE_URL)")]
    Local[("Local JSON Fallback<br/>(data/zakitopup-local.json)")]

    Browser --> Proxy --> Middleware
    Middleware --> Pages
    Middleware --> API
    Pages --> Repo
    API --> Repo
    Repo -->|Utama| PG
    Repo -.->|Fallback jika DB offline| Local
```

---

## 3. Prasyarat Instalasi

Siapkan perangkat berikut sebelum memulai:

1. **Rust Toolchain** (`rustc` & `cargo` versi 1.82 atau lebih baru) — instal dari [rustup.rs](https://rustup.rs/).
2. **Database PostgreSQL** — dapat menggunakan **Supabase** (rekomendasi), **Neon**, **Railway Postgres**, atau **PostgreSQL lokal**.
3. **Docker** *(opsional, direkomendasikan untuk deploy ke VPS/Cloud)*.
4. **Khusus Windows (GNU Toolchain)**: Pastikan linker 64-bit MinGW64 (`x86_64-w64-mingw32-gcc`) tersedia atau gunakan toolchain `x86_64-pc-windows-msvc`. Lihat bagian [Troubleshooting Windows](#10-troubleshooting-umum).

---

## 4. Panduan Konfigurasi dari Awal (Step-by-Step)

### Langkah 1 — Clone Repositori

```bash
git clone https://github.com/USERNAME_ANDA/zakiatha-store.git
cd zakiatha-store/zakiatha
```

### Langkah 2 — Buat File `.env` dari Template

Salin file contoh [.env.example](.env.example) menjadi `.env`:

```bash
# Linux / macOS
cp .env.example .env

# Windows PowerShell
Copy-Item .env.example .env
```

Buka file `.env` lalu isi seluruh variabel dengan konfigurasi Anda sendiri:

```env
APP_ENV=development
HOST=0.0.0.0
PORT=3000

# Ganti dengan URI PostgreSQL milik Anda (Supabase / Neon / Postgres lokal)
DATABASE_URL=postgresql://postgres.contohprojectref:PASSWORD_DB_ANDA@aws-0-ap-southeast-1.pooler.supabase.com:6543/postgres

# Buat kunci acak minimal 32 karakter (contoh: openssl rand -base64 48)
JWT_SECRET=ganti_dengan_kunci_acak_panjang_anda_di_sini

# Set true saat deploy di HTTPS; false hanya saat testing lokal HTTP
SECURE_COOKIES=false

# Set true HANYA jika berada di balik Reverse Proxy (Cloudflare/Nginx/Railway/Render)
TRUST_PROXY=false

# Domain produksi Anda (dipakai untuk verifikasi CSRF Origin)
ALLOWED_ORIGINS=https://tokoanda.com,https://www.tokoanda.com

# Batas request API per menit per IP
RATE_LIMIT_PER_MIN=90

# Password akun admin awal (minimal 10 karakter)
ADMIN_INITIAL_PASSWORD=PasswordAdminKuatAnda2026!

# WAJIB false di produksi (hanya true saat pengujian lokal)
ENABLE_PAYMENT_SIMULATOR=false
```

### Langkah 3 — Hubungkan ke Database (Supabase / PostgreSQL)

1. Buat proyek baru di [Supabase](https://supabase.com/) (atau penyedia PostgreSQL pilihan Anda).
2. Di dashboard Supabase, klik tombol **`Connect`** di bar atas → pilih tab **Connection String** → pilih **Transaction Pooler (`:6543`)** atau **Session Pooler (`:5432`)**.
   - Server Rust ini sudah mengatur `statement_cache_capacity(0)` di `src/db/mod.rs`, sehingga **kompatibel penuh dengan PgBouncer Transaction Pooler (`:6543`) maupun Direct/Session (`:5432`)**.
3. Ganti `[YOUR-PASSWORD]` dengan password database Anda, lalu tempel ke `DATABASE_URL` di `.env`.
4. **Auto-Migration & Auto-Seed**: Anda **tidak wajib** menjalankan SQL manual. Saat server Rust pertama kali dijalankan dan berhasil tersambung ke PostgreSQL, `src/db/mod.rs` otomatis membuat seluruh 8 tabel + index, dan `src/db/seed.rs` mengisi katalog game, produk, metode pembayaran, dan voucher secara idempoten (`ON CONFLICT DO NOTHING`).
   - Jika ingin meninjau skema mentah atau menjalankannya manual di Supabase SQL Editor, referensi tersedia di `supabase.schema.sql`.

> [!NOTE]
> **Encoding Password di `DATABASE_URL`**: Jika password database Anda mengandung karakter khusus URI seperti `@`, `#`, `?`, `%`, atau `/`, Anda wajib melakukan URL-encoding (misalnya `@` menjadi `%40`, `#` menjadi `%23`) atau gunakan password alfanumerik + garis bawah (`_`).

### Langkah 4 — Jalankan Server Secara Lokal

```bash
# Linux / macOS / Windows MSVC
cargo run
```

Khusus **Windows** jika Anda memakai toolchain `x86_64-pc-windows-gnu` dan memiliki Dev-C++ 32-bit di `PATH`, gunakan skrip bantu yang sudah disediakan:

```powershell
.\run.ps1
```

Jika koneksi PostgreSQL berhasil, terminal akan menampilkan:

```text
INFO zakitopup: Connecting to Supabase PostgreSQL...
INFO zakitopup::db: PostgreSQL connection pool initialized
INFO zakitopup::db: Database schema verified and migrated
INFO zakitopup: Database layer active backend="postgresql-supabase"
INFO zakitopup: ZakiTopup Rust Server running on http://0.0.0.0:3000
```

Buka browser dan akses:
- **Storefront**: `http://localhost:3000`
- **Health Check**: `http://localhost:3000/api/health`
- **Panel Admin**: `http://localhost:3000/admin`

> [!TIP]
> **Mode Offline / Fallback Lokal**: Apabila `DATABASE_URL` belum aktif atau proyek Supabase sedang di-pause saat pengembangan lokal, server tidak akan crash melainkan otomatis memakai penyimpanan lokal `data/zakitopup-local.json` (`backend="local-json-fallback"`). Begitu `DATABASE_URL` aktif dan server di-restart, backend langsung kembali ke `postgresql-supabase`.

---

## 5. Peta File Krusial (Yang Wajib Anda Ketahui & Sesuaikan)

Tabel berikut memetakan file-file terpenting yang perlu Anda periksa saat menghubungkan ke **database**, **domain**, **branding**, dan **payment/reseller gateway** milik Anda sendiri:

### A. Konfigurasi, Database & Seeding

| File | Fungsi Krusial | Apa yang Perlu Diperhatikan / Diubah |
| --- | --- | --- |
| `.env` *(buat dari `.env.example`)* | Sumber utama seluruh secret dan koneksi environment. | **Wajib isi** `DATABASE_URL`, `JWT_SECRET`, `ALLOWED_ORIGINS`, `ADMIN_INITIAL_PASSWORD`. Jangan pernah di-commit ke Git. |
| `src/config.rs` | Membaca & memvalidasi seluruh environment variable saat startup. | Saat `APP_ENV=production`, server **menolak boot** jika `JWT_SECRET` kosong/kurang dari 24 karakter dan otomatis mengaktifkan `SECURE_COOKIES=true`. |
| `src/db/mod.rs` | Inisialisasi `PgPool` SQLx, `statement_cache_capacity(0)`, migrasi skema otomatis (`ensure_schema`), dan fallback lokal. | Jika Anda ingin server **fail-fast** di produksi saat PostgreSQL mati (tanpa jatuh ke fallback JSON lokal), ubah perilaku error di fungsi `init_database`. |
| `src/db/seed.rs` | Data awal (user admin, 19 layanan, produk, 14 kanal pembayaran, voucher, `api_config`). | Di mode `APP_ENV=production`, akun demo lemah (`adminpassword`/`gamerpassword`) **tidak** di-seed otomatis; hanya akun admin dari `ADMIN_INITIAL_PASSWORD` yang dibuat. |
| `src/db/repo.rs` | Seluruh query PostgreSQL parameterized & transaksi atomik (`BEGIN ... COMMIT` + `FOR UPDATE`). | Tempat logika otoritatif harga, potongan voucher, cashback poin (default `1%` pada baris `points_earned`), dan pengembalian kuota/poin jika gagal. |
| `supabase.schema.sql` | Referensi DDL SQL lengkap & kebijakan RLS Supabase. | Berguna jika Anda ingin audit struktur tabel langsung di Supabase SQL Editor. |

### B. Domain, Keamanan & Proteksi Serangan

| File | Fungsi Krusial | Apa yang Perlu Diperhatikan / Diubah |
| --- | --- | --- |
| `src/security.rs` | Argon2id hashing, HS256 JWT + validasi header, revokasi sesi, `AdminUser` fresh DB check, rate limiter, auto-ban brute-force, validasi CSRF (`Origin`/`Sec-Fetch-Site`), dan security headers (`CSP`, `HSTS`). | Sesuaikan daftar `ALLOWED_ORIGINS` di `.env` dengan **domain Anda** (mis. `https://tokoanda.com`). Jika memakai domain CDN ikon/font baru, tambahkan ke header `Content-Security-Policy` di file ini. |
| `src/main.rs` | Entry point server Axum, mount `/static` & `/img`, kompresi Gzip, batas body `2 MB`, dan `ConnectInfo<SocketAddr>`. | Sudah siap langsung jalan di belakang Nginx/Cloudflare/Docker. |
| `src/utils.rs` | Formatter Rupiah, normalisasi nomor HP, validator prefix pulsa, masking PII, validator URL aman (`is_safe_asset_url` & anti-SSRF `is_safe_outbound_https_url`). | Jika ingin mengubah format kode VA bank atau kode retail merchant, sesuaikan `compute_va_number` dan `compute_retail_code` di sini. |

### C. Branding, Domain Kontak, & Tampilan (Frontend SSR)

| File | Fungsi Krusial | Apa yang Perlu Diubah untuk Toko Anda |
| --- | --- | --- |
| `templates/base.html` | Kerangka utama HTML (Navbar, Drawer Mobile, Footer, Bottom Nav, Meta SEO). | Ganti nama brand (`ZakiTopup`), deskripsi SEO, nomor **WhatsApp CS** (`https://wa.me/62812...`), dan **Email CS** (`support@tokoanda.com`) menjadi milik toko Anda. |
| `templates/home.html` | Live feed transaksi, Hero Carousel (3 slide utama), pencarian, dan katalog game. | Ganti teks promosi banner, gambar hero, dan data feed transaksi contoh. |
| `templates/detail.html` | Halaman top-up 4 langkah, modal konfirmasi checkout, dan petunjuk User ID. | Teks jaminan dan label langkah checkout. |
| `templates/invoice.html` | Halaman nota, timer 24 jam, QRIS SVG, instruksi VA/Retail, dan tombol bagikan ke WA. | Ganti gambar/SVG QRIS contoh dengan QRIS merchant asli Anda atau integrasi payment gateway (Midtrans/Xendit/Tripay). |
| `templates/track.html` | Halaman lacak transaksi berdasarkan Invoice ID / No. WhatsApp. | Ganti nomor WhatsApp pada tombol **Bantuan CS** ke nomor admin toko Anda. |
| `templates/admin.html` | Control Panel Administrator 7 tab (Transaksi, Game, Produk, Pembayaran, User, Voucher, API Reseller). | Field `API Key` dan `Secret Key` bersifat *write-only* (hanya menampilkan masking `••••••••XXXX`). |
| `static/css/styles.css` | Seluruh tema visual Dark/Light mode, glassmorphism, dan tata letak responsif. | Ubah CSS variables (`--primary`, `--secondary`, dll.) di bagian `:root` untuk warna brand Anda. |
| `static/js/app.js` | Interaksi ringan browser & bridge `fetch('/api/...')` tanpa logika/kredensial sensitif. | Tidak perlu diubah kecuali menambah interaksi UI baru. |
| `static/img/` | Seluruh logo dan banner layanan (di-serve pada `/img/...`). | Tambahkan gambar banner/logo baru di folder ini lalu daftarkan lewat Panel Admin → Kelola Game. |

### D. Routing & Endpoint API

| File | Cakupan Route |
| --- | --- |
| `src/routes/pages.rs` | SSR HTML: `/`, `/game/{slug}`, `/invoice/{invoice_id}`, `/track`, `/login`, `/register`, `/settings`, `/admin` |
| `src/routes/api_public.rs` | API Publik: `GET /api/health`, `GET /api/catalog`, `GET /api/games/{slug}`, `POST /api/vouchers/check`, `POST /api/orders`, `GET /api/orders/search`, `GET /api/orders/{invoice_id}`, `POST /api/orders/{invoice_id}/simulate` *(khusus Admin + flag aktif)* |
| `src/routes/api_auth.rs` | API Akun: `POST /api/auth/login`, `POST /api/auth/register`, `POST /api/auth/logout`, `GET /api/auth/me`, `PUT /api/account/profile`, `PUT /api/account/password`, `DELETE /api/account` |
| `src/routes/api_admin.rs` | API Admin *(wajib role `admin` terverifikasi di DB)*: `/api/admin/overview`, `/api/admin/transactions/*`, `/api/admin/games/*`, `/api/admin/products/*`, `/api/admin/payments/*`, `/api/admin/users/{username}/points`, `/api/admin/vouchers/*`, `/api/admin/api-config`, `/api/admin/api-logs/clear`, `/api/admin/sync-products` |

---

## 6. Struktur Database PostgreSQL

Seluruh tabel berikut dibuat otomatis oleh `src/db/mod.rs`:

- `users`: `username (PK)`, `gmail (UNIQUE)`, `phone`, `password (Argon2id)`, `role ('user' | 'admin')`, `points`, `created_at`
- `games`: `id (PK)`, `name`, `slug (UNIQUE)`, `category`, `logo`, `banner`, `description`, `fields (JSONB)`, `is_active`, `created_at`
- `products`: `id (PK)`, `game_id (FK -> games)`, `name`, `price`, `original_price`, `is_popular`, `is_active`, `buyer_sku_code`, `created_at`
- `payment_methods`: `id (PK)`, `name`, `code (UNIQUE)`, `type ('qris' | 'ewallet' | 'va' | 'retail')`, `fee_type ('flat' | 'percent')`, `fee_value (DOUBLE PRECISION)`, `info`, `is_active`, `created_at`
- `vouchers`: `id (PK)`, `code (UNIQUE)`, `type ('percent' | 'flat')`, `value`, `max_usage`, `usage_count`, `is_active`, `created_at`
- `transactions`: `id (PK)`, `invoice_id (UNIQUE)`, `username (FK -> users)`, `whatsapp`, `account_data (JSONB)`, `product_id (FK -> products)`, `base_price`, `admin_fee`, `discount_amount`, `total_amount`, `points_earned`, `points_used`, `payment_method_id (FK -> payment_methods)`, `voucher_code`, `status ('PENDING' | 'SUCCESS' | 'FAILED')`, `status_history (JSONB)`, `purchase_note`, `created_at`
- `api_config`: `id (PK = 1)`, `api_url`, `api_key`, `secret_key`, `balance (BIGINT)`, `provider_name`
- `api_logs`: `id (SERIAL PK)`, `timestamp`, `action`, `request`, `response`

---

## 7. Panduan Deploy Produksi & Menghubungkan Domain Anda

> [!WARNING]
> **Penting tentang Hosting**: Aplikasi ini adalah **server binary Rust persisten (`Axum` + `Tokio`)**, bukan situs HTML statis. Platform static-hosting seperti **Vercel** atau **GitHub Pages** **tidak menjalankan server Docker/Rust persisten**. Gunakan platform container/VPS di bawah ini.

### Opsi 1 — Deploy Cepat via Docker (Railway / Render / Fly.io)

Repositori sudah menyertakan [Dockerfile](Dockerfile) multi-stage (image runtime ringan, non-root `appuser`, release build dengan LTO):

1. Hubungkan repositori GitHub Anda ke **Railway**, **Render**, atau **Fly.io**.
2. Atur **Root Directory** ke `zakiatha` dan pilih metode build **Dockerfile**.
3. Masukkan seluruh environment variable produksi di menu **Variables / Secrets** dashboard hosting:
   - `APP_ENV=production`
   - `HOST=0.0.0.0`
   - `PORT=3000` *(atau ikuti variabel `PORT` bawaan platform)*
   - `DATABASE_URL=postgresql://...` *(milik proyek database Anda)*
   - `JWT_SECRET=<string acak 64 karakter>`
   - `SECURE_COOKIES=true`
   - `TRUST_PROXY=true`
   - `ALLOWED_ORIGINS=https://tokoanda.com,https://www.tokoanda.com`
   - `ADMIN_INITIAL_PASSWORD=<password kuat Anda>`
   - `ENABLE_PAYMENT_SIMULATOR=false`
4. Tambahkan **Custom Domain** (`tokoanda.com`) di dashboard hosting, lalu arahkan DNS `CNAME` / `A` dari registrar/Cloudflare Anda ke target hosting tersebut (HTTPS/TLS aktif otomatis).

### Opsi 2 — Build & Jalankan di VPS Sendiri (Linux + Nginx / Cloudflare Tunnel)

```bash
# Build image Docker produksi
docker build -t zakitopup-rust .

# Jalankan container dengan file .env produksi Anda
docker run -d \
  --name zakitopup \
  --restart unless-stopped \
  -p 127.0.0.1:3000:3000 \
  --env-file .env \
  zakitopup-rust
```

Lalu pasang **Cloudflare Tunnel** (`cloudflared`) atau **Nginx Reverse Proxy** + SSL Certbot yang meneruskan `https://tokoanda.com` ke `http://127.0.0.1:3000`:

```nginx
server {
    listen 443 ssl http2;
    server_name tokoanda.com www.tokoanda.com;

    location / {
        proxy_pass http://127.0.0.1:3000;
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

---

## 8. Checklist Keamanan Sebelum Go-Live

Sebelum membuka toko untuk pelanggan publik, pastikan seluruh poin ini terpenuhi:

- [ ] `APP_ENV=production` aktif di server.
- [ ] `JWT_SECRET` menggunakan string acak kriptografis minimal 32 karakter (bukan teks mudah ditebak).
- [ ] `SECURE_COOKIES=true` aktif dan situs hanya diakses melalui **HTTPS**.
- [ ] `ALLOWED_ORIGINS` diisi tepat dengan domain produksi Anda (`https://tokoanda.com`).
- [ ] `TRUST_PROXY=true` hanya diaktifkan jika server berada di balik reverse proxy (Cloudflare/Nginx/Railway/Render), dan port `3000` tidak diekspos langsung ke internet publik (bind ke `127.0.0.1` saat memakai Nginx lokal).
- [ ] `ENABLE_PAYMENT_SIMULATOR=false` (atau tidak diset) agar tidak ada simulasi status bayar di produksi.
- [ ] Password akun `admin` sudah kuat (minimal 12+ karakter unik) dan akun demo `gamer` tidak dipakai di produksi.
- [ ] Koneksi Payment Gateway nyata (Midtrans / Xendit / Tripay) & Reseller API pihak ketiga memakai endpoint webhook dengan verifikasi signature kriptografis (`HMAC-SHA256` / signature resmi provider).
- [ ] File `.env`, `data/`, dan `target/` tetap berada di `.gitignore`.

---

## 9. Akun Default (Khusus Mode `APP_ENV=development`)

Saat berjalan pertama kali di lingkungan lokal (`APP_ENV=development` tanpa `ADMIN_INITIAL_PASSWORD`), seed lokal menyediakan dua akun uji coba:

| Role | Username | Email | Password Uji Coba | Saldo Poin |
| --- | --- | --- | --- | --- |
| **Admin** | `admin` | `admin@gmail.com` | `adminpassword` | 0 Pts |
| **Member** | `gamer` | `gamer@gmail.com` | `gamerpassword` | 25.000 Pts |

> [!CAUTION]
> Akun uji coba di atas **hanya untuk pengembangan lokal**. Saat `APP_ENV=production`, akun demo ini tidak akan dibuat secara otomatis — gunakan `ADMIN_INITIAL_PASSWORD` yang kuat.

---

## 10. Troubleshooting Umum

| Gejala / Pesan Error | Penyebab | Solusi |
| --- | --- | --- |
| `ld: unrecognised emulation mode: i386pep` (Windows) | Linker 32-bit lama (misal dari `Dev-C++`) berada lebih depan di `PATH` daripada MinGW64 64-bit. | Jalankan lewat `.\run.ps1` (otomatis memprioritaskan MinGW64 64-bit) atau pindah ke toolchain `stable-x86_64-pc-windows-msvc`. |
| `ENOTFOUND tenant/user postgres.xxx not found` | Proyek Supabase Free Tier sedang **paused** karena tidak aktif, atau project ref di `DATABASE_URL` salah. | Buka dashboard Supabase → klik **Restore / Unpause** proyek → salin ulang URI dari tombol **Connect**. |
| `password authentication failed for user "postgres"` | Password di `DATABASE_URL` tidak cocok dengan password database Supabase saat ini, atau karakter spesial (`@`, `#`) belum di-encode. | Reset password di **Database → Settings → Reset database password**, perbarui `DATABASE_URL` di `.env`, lalu restart server. |
| `403 Permintaan lintas-origin (CSRF) ditolak` | Request mutasi (`POST`/`PUT`/`DELETE`) berasal dari domain yang tidak terdaftar di `ALLOWED_ORIGINS` atau `Host` proxy tidak diteruskan. | Pastikan domain Anda tercantum di `ALLOWED_ORIGINS` pada `.env` dan reverse proxy meneruskan header `Host`. |
| `JWT_SECRET wajib diatur saat APP_ENV=production` | Menjalankan mode produksi tanpa mengisi variabel `JWT_SECRET` minimal 24 karakter. | Generate secret acak (`openssl rand -base64 48`) lalu simpan di `JWT_SECRET`. |

---

## Lisensi

Proyek ini dirilis di bawah lisensi **ISC**. Anda bebas memodifikasi dan menyesuaikannya untuk kebutuhan toko top-up Anda sendiri.
