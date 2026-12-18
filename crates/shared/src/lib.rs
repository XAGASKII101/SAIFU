use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InstallPlatform {
    pub id: String,
    pub name: String,
    pub store_name: String,
    pub download_url: String,
    pub badge_path: String,
    pub summary: String,
    pub requirements: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InstallCatalog {
    pub platforms: Vec<InstallPlatform>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthRequest {
    pub identifier: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub full_name: String,
    pub identifier: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AuthSession {
    pub account_id: String,
    pub display_name: String,
    pub identifier: String,
    pub auth_method: String,
    pub passkey_enabled: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum WalletBucket {
    Spot,
    Funding,
    Earn,
}

impl WalletBucket {
    pub fn label(&self) -> &'static str {
        match self {
            WalletBucket::Spot => "Spot",
            WalletBucket::Funding => "Funding",
            WalletBucket::Earn => "Earn",
        }
    }

    pub fn from_str_name(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "spot" => Some(WalletBucket::Spot),
            "funding" => Some(WalletBucket::Funding),
            "earn" => Some(WalletBucket::Earn),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AssetRate {
    pub symbol: String,
    pub name: String,
    pub unit_usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AssetHolding {
    pub symbol: String,
    pub name: String,
    pub bucket: WalletBucket,
    pub balance: f64,
    pub usd_value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WalletActivity {
    pub id: String,
    pub kind: String,
    pub summary: String,
    pub amount_display: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WalletOverview {
    pub total_usd: f64,
    pub rates: Vec<AssetRate>,
    pub holdings: Vec<AssetHolding>,
    pub activities: Vec<WalletActivity>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepositRequest {
    pub symbol: String,
    pub network: String,
    pub amount: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepositResponse {
    pub deposit_address: String,
    pub credited_amount: f64,
    pub overview: WalletOverview,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapRequest {
    pub from_symbol: String,
    pub to_symbol: String,
    pub amount: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapResponse {
    pub receipt_id: String,
    pub received_amount: f64,
    pub overview: WalletOverview,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WithdrawRequest {
    pub symbol: String,
    pub network: String,
    pub destination: String,
    pub amount: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WithdrawResponse {
    pub tx_id: String,
    pub overview: WalletOverview,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferRequest {
    pub symbol: String,
    pub from_bucket: WalletBucket,
    pub to_bucket: WalletBucket,
    pub amount: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiError {
    pub error: String,
}
