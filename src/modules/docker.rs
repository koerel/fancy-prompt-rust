use std::process::Command;
use crate::config::Config;
use super::builder::build_segment;

pub async fn run(config: &Config) -> String {
    let cmd = get_path("docker");
    let output = Command::new("bash")
        .arg("-c")
        .arg(format!("{} ps -q | wc -l", cmd))
        .output()
        .expect("Failed to execute command");
    let value = String::from_utf8_lossy(&output.stdout).trim().to_string();
    build_segment("docker", config, &value)
}

fn get_path(cmd: &str) -> String {
    cmd.to_string()
}

