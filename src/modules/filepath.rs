use crate::config::Config;
use super::builder::build_segment;

pub async fn run(config: &Config) -> String {
    let cwd = std::env::current_dir().unwrap();
    let home_dir = std::env::var("HOME").unwrap();
    let cwd = cwd.display().to_string().replace(&home_dir, "~");
    build_segment("filepath", config, &cwd)
}
