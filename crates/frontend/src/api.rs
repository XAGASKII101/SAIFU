use gloo_net::http::Request;
use saifu_shared::{InstallCatalog, InstallPlatform};

pub async fn fetch_install_catalog() -> Result<InstallCatalog, String> {
    if let Ok(resp) = Request::get("/api/install/releases").send().await {
        if resp.ok() {
            if let Ok(catalog) = resp.json::<InstallCatalog>().await {
                return Ok(catalog);
            }
        }
    }
    Ok(default_install_catalog())
}

pub fn default_install_catalog() -> InstallCatalog {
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
