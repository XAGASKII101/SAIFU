use crate::models::{AuthRequest, AuthSession, InstallCatalog, InstallPlatform, RegisterRequest};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct AppState {
    pub users: Arc<RwLock<HashMap<String, StoredUser>>>,
    pub account_seq: Arc<RwLock<u64>>,
}

#[derive(Clone)]
pub struct StoredUser {
    pub account_id: String,
    pub full_name: String,
    pub identifier: String,
    pub password: String,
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
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
