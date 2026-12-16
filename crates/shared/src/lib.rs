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
pub struct ApiError {
    pub error: String,
}
