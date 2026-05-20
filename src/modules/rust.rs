use super::builder::build_segment;
use crate::{
    config::Config,
    utils::file::{check_for_extension, get_full_path},
};
use std::process::Command;

pub async fn precheck(_config: &Config) -> bool {
    let dir = std::env::current_dir().unwrap();
    check_for_extension(dir.to_str().unwrap(), "rs")
}

pub async fn run(config: &Config) -> String {
    if !precheck(config).await {
        return build_segment("rust", config, "")
    }
    let cmd = get_full_path("rustc");
    let output = Command::new("bash")
        .arg("-c")
        .arg(format!("{} --version", cmd))
        .output()
        .expect("Failed to execute command");
    let data = String::from_utf8_lossy(&output.stdout).trim().to_string();
    // regex the version out of it
    let output = regex::Regex::new(r"rustc ([0-9]+\.[0-9]+\.[0-9]+)")
        .unwrap()
        .captures(&data)
        .map(|c| c.get(1).unwrap().as_str())
        .unwrap_or("unknown")
        .to_string();

    build_segment("rust", config, &output)
}
