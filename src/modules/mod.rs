pub mod docker;
pub mod time;
pub mod filepath;
pub mod kubernetes;
pub mod builder;
pub mod git;
pub mod php;
pub mod rust;
pub mod azure;
use crate::config::Config;

pub async fn run(command: &str, config: &Config) -> String {
    match command {
        "docker" => {
            docker::run(config).await
        }
        "time" => {
            time::run(config).await
        }
        "filepath" => {
            filepath::run(config).await
        }
        "kubernetes" => {
            kubernetes::run(config).await
        }
        "git" => {
            git::run(config).await
        }
        "php" => {
            php::run(config).await
        }
        "rust" => {
            rust::run(config).await
        }
        "azure" => {
            azure::run(config).await
        }
        _ => {
            "".to_string()
        }
    }
}
