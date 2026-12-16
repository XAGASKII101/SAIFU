# SAIFU — Custodial Crypto Wallet Landing Page (Pure Rust)

SAIFU is a full-stack Rust web application built with **Leptos (WASM)** on the frontend and **Axum** on the backend, featuring a responsive light-mode landing page for **iOS** and **Android** with real scannable QR codes.

## Structure

- `crates/shared` (`saifu-shared`): Shared `serde` models for the mobile install catalog.
- `crates/backend` (`saifu-backend`): Axum server serving `/api/health`, `/api/install/releases`, `/api/install/platform/:platform`, static assets, and the compiled `dist/` WASM bundle.
- `crates/frontend` (`saifu-frontend`): Pure Rust WebAssembly app built with Leptos (`csr`), Trunk, and `qrcode`.
- `vercel.json`: Static Vercel deployment config serving the prebuilt `dist/` WASM bundle directly.

## Local Development

1. Build the Rust WASM frontend into `dist/`:
   ```bash
   cd crates/frontend
   trunk build --release
   ```
2. Run the Axum backend:
   ```bash
   cargo run -p saifu-backend
   ```
3. Open `http://127.0.0.1:8080`.
