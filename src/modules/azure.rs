use crate::config::Config;
use serde::Deserialize;
use serde_json;
use std::fs;
use std::path::PathBuf;

use super::builder::build_segment;

#[derive(Debug, Deserialize)]
struct AzureConfig {
    subscriptions: Vec<Subscription>,
    #[serde(default, rename = "installationId")]
    installation_id: Option<String>, // ignore if not present
}

#[derive(Debug, Deserialize)]
struct Subscription {
    name: String,
    #[serde(rename = "isDefault")]
    is_default: bool,
}

pub async fn run(config: &Config) -> String {
    if !precheck(config).await {
        return build_segment("azure", config, "");
    }
    let azure_config_path = PathBuf::from(config.home_dir.clone()).join(".azure/azureProfile.json");
    let mut json_file = fs::read_to_string(azure_config_path)
        .expect("Failed to read ~/.azure/azureProfile.json file");
    // Remove BOM if present
    if json_file.starts_with('\u{FEFF}') {
        json_file = json_file.trim_start_matches('\u{FEFF}').to_string();
    }
    let azure_config: AzureConfig =
        serde_json::from_str(&json_file).expect("Failed to parse azureProfile JSON");
    let mut out = String::new();
    azure_config
        .subscriptions
        .iter()
        .filter(|s| s.is_default)
        .for_each(|s| {
            out.push_str(&format!("{}", s.name));
        });
    build_segment("azure", config, &out)
}

pub async fn precheck(config: &Config) -> bool {
    let azure_config_path = PathBuf::from(config.home_dir.clone()).join(".azure/azureProfile.json");
    azure_config_path.exists()
}
