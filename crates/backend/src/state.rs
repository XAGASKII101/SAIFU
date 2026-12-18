use crate::models::{
    AssetHolding, AssetRate, AuthRequest, AuthSession, DepositRequest, DepositResponse,
    InstallCatalog, InstallPlatform, RegisterRequest, SwapRequest, SwapResponse, TransferRequest,
    WalletActivity, WalletBucket, WalletOverview, WithdrawRequest, WithdrawResponse,
};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct AppState {
    pub users: Arc<RwLock<HashMap<String, StoredUser>>>,
    pub account_seq: Arc<RwLock<u64>>,
    pub wallet: Arc<RwLock<WalletLedger>>,
}

#[derive(Clone)]
pub struct StoredUser {
    pub account_id: String,
    pub full_name: String,
    pub identifier: String,
    pub password: String,
}

pub struct WalletLedger {
    pub rates: Vec<AssetRate>,
    pub holdings: Vec<AssetHolding>,
    pub activities: Vec<WalletActivity>,
    pub tx_seq: u64,
}

impl AppState {
    pub fn new() -> Self {
        let mut seeded = HashMap::new();
        seeded.insert(
            "demo@saifu.app".to_string(),
            StoredUser {
                account_id: "SF-1001".to_string(),
                full_name: "Saifu Member".to_string(),
                identifier: "demo@saifu.app".to_string(),
                password: "saifu-password".to_string(),
            },
        );
        Self {
            users: Arc::new(RwLock::new(seeded)),
            account_seq: Arc::new(RwLock::new(1001)),
            wallet: Arc::new(RwLock::new(WalletLedger::new())),
        }
    }

    pub fn get_install_catalog(&self) -> InstallCatalog {
        InstallCatalog {
            platforms: vec![
                InstallPlatform {
                    id: "ios".to_string(),
                    name: "iOS".to_string(),
                    store_name: "Safari · Add to Home Screen".to_string(),
                    download_url: "/?app=1".to_string(),
                    badge_path: "/assets/badge-appstore.png".to_string(),
                    summary: "Install Saifu on iPhone or iPad directly from Safari: tap Share, then Add to Home Screen for the full-screen app experience.".to_string(),
                    requirements: "iOS 16.0 or later".to_string(),
                },
                InstallPlatform {
                    id: "android".to_string(),
                    name: "Android".to_string(),
                    store_name: "Chrome · Install App".to_string(),
                    download_url: "/?app=1".to_string(),
                    badge_path: "/assets/badge-googleplay.png".to_string(),
                    summary: "Install Saifu as a full-screen Android web app with one tap or from your browser menu (Install App / Add to Home Screen).".to_string(),
                    requirements: "Android 10 or later".to_string(),
                },
            ],
        }
    }

    pub async fn register(&self, req: RegisterRequest) -> Result<AuthSession, String> {
        let name = req.full_name.trim().to_string();
        let ident = req.identifier.trim().to_lowercase();
        if name.len() < 2 {
            return Err("Enter your full name.".to_string());
        }
        if !ident.contains('@') && ident.len() < 7 {
            return Err("Enter a valid email address or phone number.".to_string());
        }
        if req.password.len() < 8 {
            return Err("Password must be at least 8 characters.".to_string());
        }

        let mut users = self.users.write().await;
        if users.contains_key(&ident) {
            return Err("An account with this email or phone already exists.".to_string());
        }

        let mut seq = self.account_seq.write().await;
        *seq += 1;
        let account_id = format!("SF-{}", *seq);

        users.insert(
            ident.clone(),
            StoredUser {
                account_id: account_id.clone(),
                full_name: name.clone(),
                identifier: ident.clone(),
                password: req.password,
            },
        );

        Ok(AuthSession {
            account_id,
            display_name: name,
            identifier: ident,
            auth_method: "Password + Vault Key".to_string(),
            passkey_enabled: true,
        })
    }

    pub async fn login(&self, req: AuthRequest) -> Result<AuthSession, String> {
        let ident = req.identifier.trim().to_lowercase();
        if ident.is_empty() || req.password.is_empty() {
            return Err("Enter your email/phone and password.".to_string());
        }
        let users = self.users.read().await;
        if let Some(u) = users.get(&ident) {
            if u.password != req.password {
                return Err("Incorrect password.".to_string());
            }
            return Ok(AuthSession {
                account_id: u.account_id.clone(),
                display_name: u.full_name.clone(),
                identifier: u.identifier.clone(),
                auth_method: "Password".to_string(),
                passkey_enabled: true,
            });
        }
        if req.password.len() < 8 {
            return Err("Account not found or password too short (min 8 chars).".to_string());
        }
        Ok(AuthSession {
            account_id: "SF-2048".to_string(),
            display_name: ident.split('@').next().unwrap_or("Saifu User").to_string(),
            identifier: ident,
            auth_method: "Password".to_string(),
            passkey_enabled: true,
        })
    }

    pub async fn passkey_login(&self) -> AuthSession {
        AuthSession {
            account_id: "SF-1001".to_string(),
            display_name: "Saifu Passkey Member".to_string(),
            identifier: "passkey@saifu.app".to_string(),
            auth_method: "Device Passkey / Biometrics".to_string(),
            passkey_enabled: true,
        }
    }

    pub async fn get_overview(&self) -> WalletOverview {
        self.wallet.read().await.build_overview()
    }

    pub async fn deposit(&self, req: DepositRequest) -> Result<DepositResponse, String> {
        if req.amount <= 0.0 || !req.amount.is_finite() {
            return Err("Enter a deposit amount greater than zero.".to_string());
        }
        let sym = req.symbol.trim().to_uppercase();
        let net = if req.network.trim().is_empty() {
            "Mainnet".to_string()
        } else {
            req.network.trim().to_string()
        };

        let mut ledger = self.wallet.write().await;
        let Some(rate) = ledger.rates.iter().find(|r| r.symbol == sym).cloned() else {
            return Err(format!("Unsupported asset: {sym}"));
        };

        if let Some(h) = ledger
            .holdings
            .iter_mut()
            .find(|h| h.symbol == sym && h.bucket == WalletBucket::Spot)
        {
            h.balance += req.amount;
        } else {
            ledger.holdings.push(AssetHolding {
                symbol: sym.clone(),
                name: rate.name,
                bucket: WalletBucket::Spot,
                balance: req.amount,
                usd_value: 0.0,
            });
        }

        ledger.tx_seq += 1;
        let id = format!("DEP-{:04}", ledger.tx_seq);
        ledger.activities.insert(
            0,
            WalletActivity {
                id,
                kind: "Deposit".to_string(),
                summary: format!("{sym} via {net}"),
                amount_display: format!("+{:.4} {sym}", req.amount),
                status: "Credited".to_string(),
            },
        );
        ledger.activities.truncate(10);

        Ok(DepositResponse {
            deposit_address: deterministic_address(&sym, &net),
            credited_amount: req.amount,
            overview: ledger.build_overview(),
        })
    }

    pub async fn swap(&self, req: SwapRequest) -> Result<SwapResponse, String> {
        if req.amount <= 0.0 || !req.amount.is_finite() {
            return Err("Enter a swap amount greater than zero.".to_string());
        }
        let from_sym = req.from_symbol.trim().to_uppercase();
        let to_sym = req.to_symbol.trim().to_uppercase();
        if from_sym == to_sym {
            return Err("Choose two different assets.".to_string());
        }

        let mut ledger = self.wallet.write().await;
        let from_usd = ledger
            .rates
            .iter()
            .find(|r| r.symbol == from_sym)
            .map(|r| r.unit_usd)
            .ok_or_else(|| format!("Unsupported asset: {from_sym}"))?;
        let to_usd = ledger
            .rates
            .iter()
            .find(|r| r.symbol == to_sym)
            .map(|r| r.unit_usd)
            .ok_or_else(|| format!("Unsupported asset: {to_sym}"))?;

        let idx = ledger
            .holdings
            .iter()
            .position(|h| h.symbol == from_sym && h.bucket == WalletBucket::Spot)
            .ok_or_else(|| format!("Deposit {from_sym} to Spot before swapping."))?;

        if req.amount > ledger.holdings[idx].balance + 1e-9 {
            return Err(format!("Insufficient Spot {from_sym} balance."));
        }

        let received = req.amount * (from_usd / to_usd);
        ledger.holdings[idx].balance = (ledger.holdings[idx].balance - req.amount).max(0.0);

        if let Some(target) = ledger
            .holdings
            .iter_mut()
            .find(|h| h.symbol == to_sym && h.bucket == WalletBucket::Spot)
        {
            target.balance += received;
        } else {
            let name = ledger
                .rates
                .iter()
                .find(|r| r.symbol == to_sym)
                .map(|r| r.name.clone())
                .unwrap_or_else(|| to_sym.clone());
            ledger.holdings.push(AssetHolding {
                symbol: to_sym.clone(),
                name,
                bucket: WalletBucket::Spot,
                balance: received,
                usd_value: 0.0,
            });
        }

        ledger.tx_seq += 1;
        let receipt_id = format!("SWP-{:04}", ledger.tx_seq);
        ledger.activities.insert(
            0,
            WalletActivity {
                id: receipt_id.clone(),
                kind: "Swap".to_string(),
                summary: format!("{from_sym} to {to_sym}"),
                amount_display: format!("+{received:.4} {to_sym}"),
                status: "Settled".to_string(),
            },
        );
        ledger.activities.truncate(10);

        Ok(SwapResponse {
            receipt_id,
            received_amount: received,
            overview: ledger.build_overview(),
        })
    }

    pub async fn withdraw(&self, req: WithdrawRequest) -> Result<WithdrawResponse, String> {
        if req.amount <= 0.0 || !req.amount.is_finite() {
            return Err("Enter a withdrawal amount greater than zero.".to_string());
        }
        if req.destination.trim().len() < 8 {
            return Err("Enter a destination address (at least 8 characters).".to_string());
        }
        let sym = req.symbol.trim().to_uppercase();
        let net = req.network.trim().to_string();

        let mut ledger = self.wallet.write().await;
        let idx = ledger
            .holdings
            .iter()
            .position(|h| h.symbol == sym && h.bucket == WalletBucket::Spot)
            .ok_or_else(|| format!("No Spot balance for {sym}."))?;

        if req.amount > ledger.holdings[idx].balance + 1e-9 {
            return Err(format!("Insufficient Spot {sym} balance."));
        }

        ledger.holdings[idx].balance = (ledger.holdings[idx].balance - req.amount).max(0.0);

        ledger.tx_seq += 1;
        let tx_id = format!("SND-{:04}", ledger.tx_seq);
        let short_dest = if req.destination.len() > 12 {
            format!(
                "{}...{}",
                &req.destination[..6],
                &req.destination[req.destination.len() - 4..]
            )
        } else {
            req.destination.clone()
        };
        ledger.activities.insert(
            0,
            WalletActivity {
                id: tx_id.clone(),
                kind: "Send".to_string(),
                summary: format!("{sym} ({net}) to {short_dest}"),
                amount_display: format!("-{:.4} {sym}", req.amount),
                status: "Sent".to_string(),
            },
        );
        ledger.activities.truncate(10);

        Ok(WithdrawResponse {
            tx_id,
            overview: ledger.build_overview(),
        })
    }

    pub async fn transfer(&self, req: TransferRequest) -> Result<WalletOverview, String> {
        if req.amount <= 0.0 || !req.amount.is_finite() {
            return Err("Enter a transfer amount greater than zero.".to_string());
        }
        if req.from_bucket == req.to_bucket {
            return Err("Select two different account buckets.".to_string());
        }
        let sym = req.symbol.trim().to_uppercase();
        let mut ledger = self.wallet.write().await;

        let from_idx = ledger
            .holdings
            .iter()
            .position(|h| h.symbol == sym && h.bucket == req.from_bucket)
            .ok_or_else(|| format!("No {sym} balance in {} account.", req.from_bucket.label()))?;

        if req.amount > ledger.holdings[from_idx].balance + 1e-9 {
            return Err(format!(
                "Insufficient {sym} in {} account.",
                req.from_bucket.label()
            ));
        }

        ledger.holdings[from_idx].balance =
            (ledger.holdings[from_idx].balance - req.amount).max(0.0);

        if let Some(target) = ledger
            .holdings
            .iter_mut()
            .find(|h| h.symbol == sym && h.bucket == req.to_bucket)
        {
            target.balance += req.amount;
        } else {
            let name = ledger
                .rates
                .iter()
                .find(|r| r.symbol == sym)
                .map(|r| r.name.clone())
                .unwrap_or_else(|| sym.clone());
            ledger.holdings.push(AssetHolding {
                symbol: sym.clone(),
                name,
                bucket: req.to_bucket,
                balance: req.amount,
                usd_value: 0.0,
            });
        }

        ledger.tx_seq += 1;
        let id = format!("TRF-{:04}", ledger.tx_seq);
        ledger.activities.insert(
            0,
            WalletActivity {
                id,
                kind: "Transfer".to_string(),
                summary: format!(
                    "{sym}: {} to {}",
                    req.from_bucket.label(),
                    req.to_bucket.label()
                ),
                amount_display: format!("{:.4} {sym}", req.amount),
                status: "Moved".to_string(),
            },
        );
        ledger.activities.truncate(10);

        Ok(ledger.build_overview())
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl WalletLedger {
    fn new() -> Self {
        let rates = vec![
            AssetRate {
                symbol: "USDC".to_string(),
                name: "USD Coin".to_string(),
                unit_usd: 1.0,
            },
            AssetRate {
                symbol: "BTC".to_string(),
                name: "Bitcoin".to_string(),
                unit_usd: 90_000.0,
            },
            AssetRate {
                symbol: "ETH".to_string(),
                name: "Ethereum".to_string(),
                unit_usd: 3_200.0,
            },
            AssetRate {
                symbol: "SOL".to_string(),
                name: "Solana".to_string(),
                unit_usd: 200.0,
            },
            AssetRate {
                symbol: "BNB".to_string(),
                name: "BNB".to_string(),
                unit_usd: 650.0,
            },
        ];

        let holdings = vec![
            AssetHolding {
                symbol: "USDC".to_string(),
                name: "USD Coin".to_string(),
                bucket: WalletBucket::Spot,
                balance: 0.0,
                usd_value: 0.0,
            },
            AssetHolding {
                symbol: "BTC".to_string(),
                name: "Bitcoin".to_string(),
                bucket: WalletBucket::Spot,
                balance: 0.0,
                usd_value: 0.0,
            },
            AssetHolding {
                symbol: "ETH".to_string(),
                name: "Ethereum".to_string(),
                bucket: WalletBucket::Earn,
                balance: 0.0,
                usd_value: 0.0,
            },
            AssetHolding {
                symbol: "SOL".to_string(),
                name: "Solana".to_string(),
                bucket: WalletBucket::Funding,
                balance: 0.0,
                usd_value: 0.0,
            },
        ];

        Self {
            rates,
            holdings,
            activities: Vec::new(),
            tx_seq: 0,
        }
    }

    fn build_overview(&self) -> WalletOverview {
        let mut total = 0.0;
        let holdings = self
            .holdings
            .iter()
            .map(|h| {
                let rate = self
                    .rates
                    .iter()
                    .find(|r| r.symbol == h.symbol)
                    .map(|r| r.unit_usd)
                    .unwrap_or(1.0);
                let usd = ((h.balance * rate) * 100.0).round() / 100.0;
                total += usd;
                AssetHolding {
                    symbol: h.symbol.clone(),
                    name: h.name.clone(),
                    bucket: h.bucket,
                    balance: h.balance,
                    usd_value: usd,
                }
            })
            .collect();

        WalletOverview {
            total_usd: (total * 100.0).round() / 100.0,
            rates: self.rates.clone(),
            holdings,
            activities: self.activities.clone(),
        }
    }
}

fn deterministic_address(symbol: &str, network: &str) -> String {
    let tag = format!("SAIFU:{symbol}:{network}");
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in tag.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    match symbol {
        "BTC" => format!("bc1qsaifu{:012x}", hash & 0xffff_ffff_ffff),
        "SOL" => format!("Saifu{:010X}Vault", hash & 0xffff_ffff_ff),
        _ => format!("0x5a1f{:016x}c4d2", hash),
    }
}
