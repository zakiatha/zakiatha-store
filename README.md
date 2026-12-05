# ZakiTopup Store — Dokumentasi Proyek Web Top-Up Berbasis Rust

> **Repositori dokumentasi pribadi** pembangunan dan migrasi platform toko top-up game, pulsa, voucher digital, dan e-wallet (**ZakiTopup**) dari SPA Vanilla HTML/JavaScript menuju arsitektur **Full-Stack Rust** (`Axum 0.8` + `Askama SSR` + `SQLx PostgreSQL`).

---

## Cara Clone & Install ke Device Anda

Siapkan terlebih dahulu **Git** dan **Rust Toolchain** ([rustup.rs](https://rustup.rs/)), lalu jalankan langkah berikut di terminal perangkat Anda:

### 1. Clone Repositori

```bash
git clone https://github.com/zakiatha/zakiatha-store.git
cd zakiatha-store/zakiatha
```

### 2. Buat File Konfigurasi `.env`

Salin template environment yang sudah disediakan (isi dengan database & kunci acak milik Anda sendiri):

```bash
# Linux / macOS
cp .env.example .env

# Windows PowerShell
Copy-Item .env.example .env
```

Buka file `.env` dan sesuaikan minimal `DATABASE_URL` (URI PostgreSQL/Supabase Anda) serta `JWT_SECRET` (string acak minimal 32 karakter).

### 3. Jalankan Aplikasi di Lokal

```bash
# Linux / macOS / Windows (MSVC toolchain)
cargo run
```

Khusus **Windows (GNU toolchain)** jika terjadi konflik linker 32-bit, jalankan lewat skrip bantu:

```powershell
.\run.ps1
```

### 4. Buka di Browser

Setelah kompilasi selesai, buka:
- **Storefront**: `http://localhost:3000`
- **Health Check**: `http://localhost:3000/api/health`
- **Dashboard Admin**: `http://localhost:3000/admin`

> **Panduan Konfigurasi Detail** (koneksi database, peta file krusial untuk domain/branding Anda, deploy Docker/VPS, dan checklist keamanan): baca [`zakiatha/README.md`](zakiatha/README.md) dan [`zakiatha/.env.example`](zakiatha/.env.example).

---

## Mengapa Proyek Ini Dibuat?

Proyek ini dibangun sebagai **dokumentasi teknis pribadi sekaligus laboratorium rekayasa backend & keamanan web menggunakan Rust**.

Pada versi awal, website ini berjalan sebagai aplikasi *Single Page Application* (SPA) statis berbasis HTML/CSS/JavaScript dengan akses database langsung dari sisi klien. Pendekatan tersebut cepat untuk prototipe, namun memiliki keterbatasan mendasar untuk aplikasi transaksi: logika harga rentan dimanipulasi di browser, kredensial koneksi mudah terbaca di *DevTools*, dan sesi admin berbasis `localStorage` tidak aman.

Melalui penulisan ulang total ke **Rust**, proyek ini mendokumentasikan bagaimana sebuah web e-commerce top-up dapat dibangun secara utuh dari satu binary server yang:
1. **Aman secara arsitektur** (*Backend-for-Frontend*), di mana seluruh autentikasi, perhitungan harga, kuota voucher, dan mutasi poin diputuskan sepenuhnya di server.
2. **Cepat dan hemat memori** tanpa *garbage collector*, dengan *compile-time type safety* mulai dari query hingga template HTML.
3. **Siap dijadikan referensi jangka panjang** tentang penerapan OWASP hardening (Argon2id, HttpOnly JWT + revokasi sesi, proteksi CSRF/SSRF/rate-limit, dan transaksi atomik PostgreSQL) pada ekosistem Rust web.

---

## Kelebihan Website Top-Up Versi Rust Saat Ini

| Aspek | Keunggulan Implementasi Saat Ini |
| --- | --- |
| **Keamanan Backend-for-Frontend (BFF)** | Nol kredensial database di sisi browser. Password di-hash dengan **Argon2id**, sesi disimpan di cookie **HttpOnly HS256 JWT** (TTL 24 jam) dengan verifikasi header `alg`, revokasi instan saat logout/ganti password, dan pengecekan role admin langsung ke database. |
| **Integritas Transaksi Otoritatif** | Harga item, biaya admin kanal pembayaran, diskon voucher, potongan poin, dan cashback 1% dihitung 100% di server dalam transaksi atomik PostgreSQL (`BEGIN ... COMMIT` + `FOR UPDATE`), menutup celah manipulasi harga atau *race condition* kuota voucher. |
| **Proteksi Serangan Web Modern** | Dilengkapi middleware security headers (`CSP`, `HSTS`, `X-Frame-Options: DENY`, `nosniff`), validasi CSRF (`Sec-Fetch-Site` + `Origin`), rate limiter berbasis `ConnectInfo<SocketAddr>`, lockout brute-force per-IP & per-akun, masking PII pada pencarian pesanan, serta validasi URL anti-SSRF. |
| **Performa & Render SSR Cepat** | Template **Askama** dikompilasi langsung menjadi kode mesin Rust dengan *auto-escaping* HTML (mencegah XSS) dan ukuran aset JS klien yang sangat ringan (`static/js/app.js`). |
| **Database Auto-Migration + Fallback Lokal** | Terhubung ke PostgreSQL (Supabase/Neon/Postgres mandiri) melalui **SQLx** yang kompatibel dengan PgBouncer (`statement_cache_capacity(0)`), otomatis membuat 8 tabel & seed katalog, serta memiliki fallback JSON lokal otomatis saat database offline untuk kemudahan pengembangan. |
| **Portabilitas Produksi** | Dilengkapi multi-stage `Dockerfile` non-root yang menghasilkan image runtime kecil dan siap dijalankan di Railway, Render, Fly.io, atau VPS + Cloudflare Tunnel. |

---

## Kekurangan & Keterbatasan Saat Ini

Sebagai dokumentasi jujur atas kondisi proyek saat ini, berikut keterbatasan yang masih perlu dikembangkan sebelum dipakai untuk transaksi komersial skala penuh:

| Keterbatasan | Penjelasan | Rencana Pengembangan |
| --- | --- | --- |
| **Payment Gateway & Provider Reseller Masih Simulasi** | Kanal pembayaran (QRIS/VA/Retail) dan integrasi API reseller pihak ketiga baru berupa struktur payload, log, dan simulator admin (yang dikunci mati secara default lewat `ENABLE_PAYMENT_SIMULATOR=false`). | Integrasi API live payment gateway (Midtrans / Xendit / Tripay) + endpoint webhook terverifikasi tanda tangan kriptografis (`HMAC-SHA256`) dan panggilan HTTP nyata ke API provider top-up. |
| **Tidak Cocok untuk Static Hosting (Vercel)** | Karena berjalan sebagai server HTTP Rust persisten (`TcpListener`), proyek ini tidak lagi bisa dideploy sebagai situs statis di Vercel seperti versi JS lama. | Deploy menggunakan `Dockerfile` ke Railway, Render, Fly.io, atau VPS Linux + Nginx / Cloudflare Tunnel. |
| **Rate Limiter & Revokasi Token Masih In-Memory** | `SecurityGuard` menggunakan `DashMap` di memori lokal proses server — sangat cepat untuk single-instance, tetapi status blokir/revokasi akan reset saat server restart dan tidak dibagikan antar-node jika dijalankan multi-replica. | Migrasi state rate limiter & token blacklist ke **Redis** jika aplikasi di-scale horizontal. |
| **Belum Ada Notifikasi Otomatis (WA / Email)** | Pembeli menerima halaman invoice dan tombol bagikan WhatsApp manual, namun server belum mengirim pesan otomatis via WhatsApp Gateway atau SMTP saat status berubah. | Tambahkan worker asinkron untuk notifikasi WhatsApp API / email transaksi. |
| **Waktu Kompilasi Awal Rust Lebih Lama** | Build pertama (`cargo build`) membutuhkan waktu kompilasi crate lebih lama dibanding proyek JS/HTML statis, dan di Windows GNU memerlukan linker 64-bit (`run.ps1` sudah disediakan sebagai solusi). | Gunakan cache build Docker/CI (`cargo-chef` atau GitHub Actions cache) untuk mempercepat pipeline rilis. |

---

## Struktur Repositori

```text
zakiatha-store/
├── README.md                  # Halaman utama, quick install, & catatan arsitektur proyek
└── zakiatha/                  # Kode sumber lengkap aplikasi Full-Stack Rust
    ├── Cargo.toml             # Manifest & dependensi Rust
    ├── Dockerfile             # Multi-stage Docker build untuk produksi
    ├── .env.example           # Template konfigurasi environment (tanpa secret asli)
    ├── README.md              # Panduan instalasi lengkap, peta file krusial, API, & deploy
    ├── run.ps1                # Skrip bantu menjalankan server di Windows
    ├── supabase.schema.sql    # Referensi DDL PostgreSQL / Supabase
    ├── src/                   # Server Axum, security middleware, SQLx repo, & routes
    ├── templates/             # 10 template SSR Askama (HTML auto-escaped)
    └── static/                # Stylesheet, aset gambar layanan, & interaksi UI ringan
```

---

## Lisensi

Dirilis di bawah lisensi **ISC** — bebas dipelajari, dimodifikasi, dan dijadikan referensi pembelajaran pengembangan web dengan Rust.
