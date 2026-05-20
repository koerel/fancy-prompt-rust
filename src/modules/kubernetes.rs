use std::fs;
use std::path::PathBuf;
use serde::Deserialize;
use crate::config::Config;

use super::builder::build_segment;

#[derive(Debug, Deserialize)]
struct KubeConfig {
    contexts: Vec<ContextEntry>,
    #[serde(rename = "current-context")]
    current_context: String,
}

#[derive(Debug, Deserialize)]
struct ContextEntry {
    name: String,
    context: Context,
}

#[derive(Debug, Deserialize)]
struct Context {
    namespace: Option<String>,
}

pub async fn run(config: &Config) -> String {
    if !precheck(config).await {
        return build_segment("kubernetes", config, "");
    }
    let kube_config_path = PathBuf::from(config.home_dir.clone()).join(".kube/config");
    let yaml_file = fs::read_to_string(kube_config_path)
        .expect("Failed to read ~/.kube/config file");
    let kube_config: KubeConfig = serde_yaml::from_str(&yaml_file)
        .expect("Failed to parse kubeconfig YAML");
    let mut out = String::new();
    kube_config.contexts.iter().filter(|c| c.name == kube_config.current_context).for_each(|c| {
        out.push_str(&format!("{}::{}", c.name, c.context.namespace.as_deref().unwrap_or_default()));
    });
    build_segment("kubernetes", config, &out)
}

pub async fn precheck(config: &Config) -> bool {
    let kube_config_path = PathBuf::from(config.home_dir.clone()).join(".kube/config");
    kube_config_path.exists()
}