use saifu_shared::{InstallCatalog, InstallPlatform};

#[derive(Clone, Default)]
pub struct AppState;

impl AppState {
    pub fn new() -> Self {
        Self
    }

    pub fn get_install_catalog(&self) -> InstallCatalog {
        InstallCatalog {
            platforms: vec![
                InstallPlatform {
                    id: "ios".to_string(),
                    name: "iOS".to_string(),
                    store_name: "App Store".to_string(),
                    download_url: "https://saifu.app/download/ios".to_string(),
                    badge_path: "/assets/badge-appstore.png".to_string(),
                    summary: "Built for iPhone and iPad with Face ID passkey approval and Secure Enclave protection.".to_string(),
                    requirements: "iOS 16.0 or later".to_string(),
                },
                InstallPlatform {
                    id: "android".to_string(),
                    name: "Android".to_string(),
                    store_name: "Google Play".to_string(),
                    download_url: "https://saifu.app/download/android".to_string(),
                    badge_path: "/assets/badge-googleplay.png".to_string(),
                    summary: "Built for Android with biometric StrongBox custody, NFC card support, and instant transfers.".to_string(),
                    requirements: "Android 10 or later".to_string(),
                },
            ],
        }
    }
}
