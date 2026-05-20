use chrono::Local;
use crate::config::Config;
use super::builder::build_segment;

pub async fn run(config: &Config) -> String {
    let time = Local::now();
    let t = time.format("%H:%M:%S").to_string();
    build_segment("time", config, &t)
}