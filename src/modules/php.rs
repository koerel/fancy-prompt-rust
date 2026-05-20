use super::builder::build_segment;
use crate::config::Config;
use crate::utils::file::check_for_extension;
use regex::Regex;
use std::env;
use std::process::Command;

pub async fn run(config: &Config) -> String {
    if !precheck(config).await {
        return build_segment("php", config, "")
    }
    let version = get_php_version();
    build_segment("php", config, &version)
}

pub async fn precheck(_config: &Config) -> bool {
    let cwd = env::current_dir().unwrap();
    let should_run = check_for_extension(cwd.to_str().unwrap(), "php");
    should_run
}

fn get_php_version() -> String {
    let re = Regex::new(r"PHP [0-9]*\.[0-9]*\.[0-9]*").unwrap();
    let output = Command::new("php").arg("-v").output();
    if let Ok(output) = output {
        let out = String::from_utf8_lossy(&output.stdout).to_string()
            + &String::from_utf8_lossy(&output.stderr).to_string();

        if let Some(capture) = re.find(&out) {
            let version = capture.as_str().replace("PHP ", "").trim().to_string();
            return version;
        }
    }

    String::new()
}
