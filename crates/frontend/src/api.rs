use gloo_net::http::Request;
use saifu_shared::{
    ApiError, AssetHolding, AssetRate, AuthRequest, AuthSession, DepositRequest, DepositResponse,
    InstallCatalog, InstallPlatform, RegisterRequest, SwapRequest, SwapResponse, TransferRequest,
    WalletActivity, WalletBucket, WalletOverview, WithdrawRequest, WithdrawResponse,
};
use serde::de::DeserializeOwned;
use serde::Serialize;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

async fn get_json<T: DeserializeOwned>(url: &str) -> Result<T, String> {
    let resp = Request::get(url)
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    if !resp.ok() {
        return Err(format!("HTTP {}", resp.status()));
    }
    resp.json::<T>()
        .await
        .map_err(|e| format!("Decode error: {e}"))
}

async fn post_json<B: Serialize, T: DeserializeOwned>(url: &str, body: &B) -> Result<T, String> {
    let resp = Request::post(url)
        .json(body)
        .map_err(|e| format!("Serialize error: {e}"))?
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    if !resp.ok() {
        if let Ok(err) = resp.json::<ApiError>().await {
            return Err(err.error);
        }
        return Err(format!("Request failed (HTTP {})", resp.status()));
    }
    resp.json::<T>()
        .await
        .map_err(|e| format!("Decode error: {e}"))
}

fn is_static_fallback(err: &str) -> bool {
    err.starts_with("Network error")
        || err.starts_with("Request failed (HTTP 404")
        || err.starts_with("Request failed (HTTP 405")
}

pub async fn fetch_install_catalog() -> Result<InstallCatalog, String> {
    if let Ok(catalog) = get_json::<InstallCatalog>("/api/install/releases").await {
        return Ok(catalog);
    }
    Ok(default_install_catalog())
}

pub async fn login_user(req: &AuthRequest) -> Result<AuthSession, String> {
    match post_json::<AuthRequest, AuthSession>("/api/auth/login", req).await {
        Ok(session) => Ok(session),
        Err(err) if is_static_fallback(&err) => {
            let ident = req.identifier.trim().to_lowercase();
            if ident.is_empty() || req.password.len() < 8 {
                return Err("Enter your email/phone and password (min 8 chars).".to_string());
            }
            Ok(AuthSession {
                account_id: "SF-2048".to_string(),
                display_name: ident.split('@').next().unwrap_or("Saifu User").to_string(),
                identifier: ident,
                auth_method: "Password".to_string(),
                passkey_enabled: true,
            })
        }
        Err(err) => Err(err),
    }
}

pub async fn register_user(req: &RegisterRequest) -> Result<AuthSession, String> {
    match post_json::<RegisterRequest, AuthSession>("/api/auth/register", req).await {
        Ok(session) => Ok(session),
        Err(err) if is_static_fallback(&err) => {
            if req.full_name.trim().len() < 2 {
                return Err("Enter your full name.".to_string());
            }
            if req.password.len() < 8 {
                return Err("Password must be at least 8 characters.".to_string());
            }
            Ok(AuthSession {
                account_id: "SF-1002".to_string(),
                display_name: req.full_name.trim().to_string(),
                identifier: req.identifier.trim().to_lowercase(),
                auth_method: "Password + Vault Key".to_string(),
                passkey_enabled: true,
            })
        }
        Err(err) => Err(err),
    }
}

pub async fn passkey_sign_in() -> Result<AuthSession, String> {
    let resp = Request::post("/api/auth/passkey").send().await;
    if let Ok(r) = resp {
        if r.ok() {
            if let Ok(session) = r.json::<AuthSession>().await {
                return Ok(session);
            }
        }
    }
    Ok(AuthSession {
        account_id: "SF-1001".to_string(),
        display_name: "Saifu Passkey Member".to_string(),
        identifier: "passkey@saifu.app".to_string(),
        auth_method: "Device Passkey / Biometrics".to_string(),
        passkey_enabled: true,
    })
}

pub async fn fetch_wallet_overview() -> WalletOverview {
    if let Ok(ov) = get_json::<WalletOverview>("/api/wallet/overview").await {
        return ov;
    }
    default_wallet_overview()
}

pub async fn wallet_deposit(
    req: &DepositRequest,
    current: &WalletOverview,
) -> Result<DepositResponse, String> {
    match post_json::<DepositRequest, DepositResponse>("/api/wallet/deposit", req).await {
        Ok(res) => Ok(res),
        Err(err) if is_static_fallback(&err) => {
            if req.amount <= 0.0 || !req.amount.is_finite() {
                return Err("Enter a deposit amount greater than zero.".to_string());
            }
            let mut next = current.clone();
            let sym = req.symbol.trim().to_uppercase();
            if let Some(h) = next
                .holdings
                .iter_mut()
                .find(|h| h.symbol == sym && h.bucket == WalletBucket::Spot)
            {
                h.balance += req.amount;
            } else {
                let name = next
                    .rates
                    .iter()
                    .find(|r| r.symbol == sym)
                    .map(|r| r.name.clone())
                    .unwrap_or_else(|| sym.clone());
                next.holdings.push(AssetHolding {
                    symbol: sym.clone(),
                    name,
                    bucket: WalletBucket::Spot,
                    balance: req.amount,
                    usd_value: 0.0,
                });
            }
            recompute_totals(&mut next);
            next.activities.insert(
                0,
                WalletActivity {
                    id: format!("DEP-{:04}", next.activities.len() + 1),
                    kind: "Deposit".to_string(),
                    summary: format!("{sym} via {}", req.network),
                    amount_display: format!("+{:.4} {sym}", req.amount),
                    status: "Credited".to_string(),
                },
            );
            Ok(DepositResponse {
                deposit_address: "0x5a1f8492e1a7c9b044d2e8b9c4d2".to_string(),
                credited_amount: req.amount,
                overview: next,
            })
        }
        Err(err) => Err(err),
    }
}

pub async fn wallet_swap(
    req: &SwapRequest,
    current: &WalletOverview,
) -> Result<SwapResponse, String> {
    match post_json::<SwapRequest, SwapResponse>("/api/wallet/swap", req).await {
        Ok(res) => Ok(res),
        Err(err) if is_static_fallback(&err) => {
            if req.amount <= 0.0 || !req.amount.is_finite() {
                return Err("Enter a swap amount greater than zero.".to_string());
            }
            if req.from_symbol == req.to_symbol {
                return Err("Choose two different assets.".to_string());
            }
            let mut next = current.clone();
            let p_from = next
                .rates
                .iter()
                .find(|r| r.symbol == req.from_symbol)
                .map(|r| r.unit_usd)
                .unwrap_or(1.0);
            let p_to = next
                .rates
                .iter()
                .find(|r| r.symbol == req.to_symbol)
                .map(|r| r.unit_usd)
                .unwrap_or(1.0);
            let idx = next
                .holdings
                .iter()
                .position(|h| h.symbol == req.from_symbol && h.bucket == WalletBucket::Spot)
                .ok_or_else(|| format!("Deposit {} to Spot before swapping.", req.from_symbol))?;
            if req.amount > next.holdings[idx].balance + 1e-9 {
                return Err(format!("Insufficient Spot {} balance.", req.from_symbol));
            }
            let received = req.amount * (p_from / p_to);
            next.holdings[idx].balance = (next.holdings[idx].balance - req.amount).max(0.0);
            if let Some(t) = next
                .holdings
                .iter_mut()
                .find(|h| h.symbol == req.to_symbol && h.bucket == WalletBucket::Spot)
            {
                t.balance += received;
            } else {
                let name = next
                    .rates
                    .iter()
                    .find(|r| r.symbol == req.to_symbol)
                    .map(|r| r.name.clone())
                    .unwrap_or_else(|| req.to_symbol.clone());
                next.holdings.push(AssetHolding {
                    symbol: req.to_symbol.clone(),
                    name,
                    bucket: WalletBucket::Spot,
                    balance: received,
                    usd_value: 0.0,
                });
            }
            recompute_totals(&mut next);
            let id = format!("SWP-{:04}", next.activities.len() + 1);
            next.activities.insert(
                0,
                WalletActivity {
                    id: id.clone(),
                    kind: "Swap".to_string(),
                    summary: format!("{} to {}", req.from_symbol, req.to_symbol),
                    amount_display: format!("+{received:.4} {}", req.to_symbol),
                    status: "Settled".to_string(),
                },
            );
            Ok(SwapResponse {
                receipt_id: id,
                received_amount: received,
                overview: next,
            })
        }
        Err(err) => Err(err),
    }
}

pub async fn wallet_withdraw(
    req: &WithdrawRequest,
    current: &WalletOverview,
) -> Result<WithdrawResponse, String> {
    match post_json::<WithdrawRequest, WithdrawResponse>("/api/wallet/withdraw", req).await {
        Ok(res) => Ok(res),
        Err(err) if is_static_fallback(&err) => {
            if req.amount <= 0.0 || !req.amount.is_finite() {
                return Err("Enter a withdrawal amount greater than zero.".to_string());
            }
            if req.destination.trim().len() < 8 {
                return Err("Enter a destination address (at least 8 characters).".to_string());
            }
            let mut next = current.clone();
            let idx = next
                .holdings
                .iter()
                .position(|h| h.symbol == req.symbol && h.bucket == WalletBucket::Spot)
                .ok_or_else(|| format!("No Spot balance for {}.", req.symbol))?;
            if req.amount > next.holdings[idx].balance + 1e-9 {
                return Err(format!("Insufficient Spot {} balance.", req.symbol));
            }
            next.holdings[idx].balance = (next.holdings[idx].balance - req.amount).max(0.0);
            recompute_totals(&mut next);
            let tx_id = format!("SND-{:04}", next.activities.len() + 1);
            next.activities.insert(
                0,
                WalletActivity {
                    id: tx_id.clone(),
                    kind: "Send".to_string(),
                    summary: format!("{} ({})", req.symbol, req.network),
                    amount_display: format!("-{:.4} {}", req.amount, req.symbol),
                    status: "Sent".to_string(),
                },
            );
            Ok(WithdrawResponse {
                tx_id,
                overview: next,
            })
        }
        Err(err) => Err(err),
    }
}

pub async fn wallet_transfer(
    req: &TransferRequest,
    current: &WalletOverview,
) -> Result<WalletOverview, String> {
    match post_json::<TransferRequest, WalletOverview>("/api/wallet/transfer", req).await {
        Ok(ov) => Ok(ov),
        Err(err) if is_static_fallback(&err) => {
            if req.amount <= 0.0 || !req.amount.is_finite() {
                return Err("Enter a transfer amount greater than zero.".to_string());
            }
            if req.from_bucket == req.to_bucket {
                return Err("Select two different account buckets.".to_string());
            }
            let mut next = current.clone();
            let idx = next
                .holdings
                .iter()
                .position(|h| h.symbol == req.symbol && h.bucket == req.from_bucket)
                .ok_or_else(|| format!("No {} balance in {} account.", req.symbol, req.from_bucket.label()))?;
            if req.amount > next.holdings[idx].balance + 1e-9 {
                return Err(format!("Insufficient {} in {} account.", req.symbol, req.from_bucket.label()));
            }
            next.holdings[idx].balance = (next.holdings[idx].balance - req.amount).max(0.0);
            if let Some(t) = next
                .holdings
                .iter_mut()
                .find(|h| h.symbol == req.symbol && h.bucket == req.to_bucket)
            {
                t.balance += req.amount;
            } else {
                let name = next
                    .rates
                    .iter()
                    .find(|r| r.symbol == req.symbol)
                    .map(|r| r.name.clone())
                    .unwrap_or_else(|| req.symbol.clone());
                next.holdings.push(AssetHolding {
                    symbol: req.symbol.clone(),
                    name,
                    bucket: req.to_bucket,
                    balance: req.amount,
                    usd_value: 0.0,
                });
            }
            recompute_totals(&mut next);
            next.activities.insert(
                0,
                WalletActivity {
                    id: format!("TRF-{:04}", next.activities.len() + 1),
                    kind: "Transfer".to_string(),
                    summary: format!(
                        "{}: {} to {}",
                        req.symbol,
                        req.from_bucket.label(),
                        req.to_bucket.label()
                    ),
                    amount_display: format!("{:.4} {}", req.amount, req.symbol),
                    status: "Moved".to_string(),
                },
            );
            Ok(next)
        }
        Err(err) => Err(err),
    }
}

fn recompute_totals(ov: &mut WalletOverview) {
    let mut total = 0.0;
    for h in &mut ov.holdings {
        let rate = ov
            .rates
            .iter()
            .find(|r| r.symbol == h.symbol)
            .map(|r| r.unit_usd)
            .unwrap_or(1.0);
        h.usd_value = ((h.balance * rate) * 100.0).round() / 100.0;
        total += h.usd_value;
    }
    ov.total_usd = (total * 100.0).round() / 100.0;
}

pub fn default_wallet_overview() -> WalletOverview {
    WalletOverview {
        total_usd: 0.0,
        rates: vec![
            AssetRate { symbol: "USDC".into(), name: "USD Coin".into(), unit_usd: 1.0 },
            AssetRate { symbol: "BTC".into(), name: "Bitcoin".into(), unit_usd: 90_000.0 },
            AssetRate { symbol: "ETH".into(), name: "Ethereum".into(), unit_usd: 3_200.0 },
            AssetRate { symbol: "SOL".into(), name: "Solana".into(), unit_usd: 200.0 },
            AssetRate { symbol: "BNB".into(), name: "BNB".into(), unit_usd: 650.0 },
        ],
        holdings: vec![
            AssetHolding { symbol: "USDC".into(), name: "USD Coin".into(), bucket: WalletBucket::Spot, balance: 0.0, usd_value: 0.0 },
            AssetHolding { symbol: "BTC".into(), name: "Bitcoin".into(), bucket: WalletBucket::Spot, balance: 0.0, usd_value: 0.0 },
            AssetHolding { symbol: "ETH".into(), name: "Ethereum".into(), bucket: WalletBucket::Earn, balance: 0.0, usd_value: 0.0 },
            AssetHolding { symbol: "SOL".into(), name: "Solana".into(), bucket: WalletBucket::Funding, balance: 0.0, usd_value: 0.0 },
        ],
        activities: Vec::new(),
    }
}

pub fn default_install_catalog() -> InstallCatalog {
    InstallCatalog {
        platforms: vec![
            InstallPlatform {
                id: "ios".to_string(),
                name: "iOS".to_string(),
                store_name: "Safari · Add to Home Screen".to_string(),
                download_url: current_pwa_url(),
                badge_path: "/assets/badge-appstore.png".to_string(),
                summary: "Install Saifu on iPhone or iPad directly from Safari: tap Share, then Add to Home Screen for the full-screen app experience.".to_string(),
                requirements: "iOS 16.0 or later".to_string(),
            },
            InstallPlatform {
                id: "android".to_string(),
                name: "Android".to_string(),
                store_name: "Chrome · Install App".to_string(),
                download_url: current_pwa_url(),
                badge_path: "/assets/badge-googleplay.png".to_string(),
                summary: "Install Saifu as a full-screen Android web app with one tap or from your browser menu (Install App / Add to Home Screen).".to_string(),
                requirements: "Android 10 or later".to_string(),
            },
        ],
    }
}

pub fn fmt_usd(val: f64) -> String {
    let abs = val.abs();
    let sign = if val < 0.0 { "-" } else { "" };
    let rounded = format!("{abs:.2}");
    let parts: Vec<&str> = rounded.split('.').collect();
    let int_part = parts[0];
    let frac = parts.get(1).copied().unwrap_or("00");
    let bytes = int_part.as_bytes();
    let mut with_commas = String::with_capacity(bytes.len() + 4);
    for (idx, b) in bytes.iter().enumerate() {
        if idx > 0 && (bytes.len() - idx) % 3 == 0 {
            with_commas.push(',');
        }
        with_commas.push(*b as char);
    }
    format!("{sign}${with_commas}.{frac}")
}

pub fn fmt_qty(val: f64) -> String {
    if val == 0.0 {
        "0.00".to_string()
    } else if val >= 100.0 {
        format!("{val:.2}")
    } else if val >= 1.0 {
        format!("{val:.4}")
    } else {
        format!("{val:.5}")
    }
}

pub fn current_pwa_url() -> String {
    if let Some(window) = web_sys::window() {
        if let Ok(origin) = window.location().origin() {
            if !origin.is_empty() && origin != "null" {
                return format!("{origin}/?app=1");
            }
        }
    }
    "https://saifu.app/?app=1".to_string()
}

pub fn is_launched_as_pwa() -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    if let Ok(search) = window.location().search() {
        if search.contains("app=1") {
            return true;
        }
    }
    if let Ok(Some(mql)) = window.match_media("(display-mode: standalone)") {
        if mql.matches() {
            return true;
        }
    }
    false
}

pub async fn trigger_native_pwa_install() -> String {
    let Some(window) = web_sys::window() else {
        return "unavailable".to_string();
    };
    let func_val = js_sys::Reflect::get(&window, &JsValue::from_str("__saifuTriggerInstall"))
        .unwrap_or(JsValue::UNDEFINED);
    if let Some(func) = func_val.dyn_ref::<js_sys::Function>() {
        if let Ok(promise_val) = func.call0(&window) {
            let promise = js_sys::Promise::from(promise_val);
            if let Ok(res) = JsFuture::from(promise).await {
                if let Some(s) = res.as_string() {
                    return s;
                }
            }
        }
    }
    "unavailable".to_string()
}

pub fn copy_to_clipboard(text: &str) {
    if let Some(window) = web_sys::window() {
        let clipboard = window.navigator().clipboard();
        let _ = clipboard.write_text(text);
    }
}

pub fn detect_mobile_platform() -> &'static str {
    let Some(window) = web_sys::window() else {
        return "ios";
    };
    let ua = window
        .navigator()
        .user_agent()
        .unwrap_or_default()
        .to_lowercase();
    if ua.contains("android") {
        "android"
    } else {
        "ios"
    }
}
