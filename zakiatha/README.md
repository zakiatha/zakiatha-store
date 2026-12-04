---
title: ZakiTopup Rust Full-Stack Architecture
tags:
  - rust
  - axum
  - askama
  - sqlx
  - postgresql
  - supabase
---

# ZakiTopup (Rust Edition)

Platform top-up game, pulsa, voucher digital, dan e-wallet berbasis **Full-Stack Rust** (`Axum 0.8` + `Askama SSR` + `SQLx PostgreSQL` + `Argon2id`).

## Arsitektur Utama

- **Web Server & Router**: `axum` + `tokio` + `tower-http` (gzip compression, 2 MB body limit, tracing, static file serving).
- **Server-Side Rendering (SSR)**: `askama` compile-time type-safe templates dengan auto-escaping XSS di `templates/`.
- **Database Layer**: `sqlx` (`postgres` + `tls-rustls`) terhubung langsung ke PostgreSQL Supabase via `DATABASE_URL` dengan `statement_cache_capacity(0)` (kompatibel PgBouncer & direct Postgres) serta schema/seed otomatis.
- **Keamanan (SecOps Hardened)**:
  - Zero client-side database credentials (pola BFF penuh).
  - Hashing password **Argon2id** (dengan auto-upgrade transparan dari akun legacy).
  - Sesi autentikasi **HS256 JWT** dalam cookie `HttpOnly`, `SameSite=Lax`.
  - Kalkulasi harga, biaya admin, diskon voucher, poin, dan mutasi status transaksi 100% otoritatif & atomik (`BEGIN ... COMMIT` + `FOR UPDATE`) di server.
  - Sliding-window IP rate limiter + auto-ban brute-force login + security headers (`CSP`, `HSTS`, `X-Frame-Options`, `nosniff`).

## Menjalankan Secara Lokal

Pastikan file `.env` berisi `DATABASE_URL` (PostgreSQL Supabase), lalu jalankan:

```bash
cargo run
```

Server aktif secara default di `http://localhost:3000`.

## Build Produksi & Docker

```bash
cargo build --release
# atau
docker build -t zakitopup-rust .
docker run -p 3000:3000 --env-file .env zakitopup-rust
```

## Akun Seed Default

- **Admin**: `admin` / `adminpassword`
- **Member**: `gamer` / `gamerpassword` (saldo awal 25.000 poin)
