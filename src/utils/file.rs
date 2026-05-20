use ignore::WalkBuilder;

pub fn check_for_extension(dir: &str, extension: &str) -> bool {
    for result in WalkBuilder::new(dir).max_depth(Some(2)).build() {
        if let Ok(entry) = result {
            if entry.path().is_file() {
                if let Some(ext) = entry.path().extension() {
                    if ext == extension {
                        return true;
                    }
                }
            }
        }
    }
    false
}

pub fn get_full_path(cmd: &str) -> String {
    // run `which` command to get the full path of the command
    let output = std::process::Command::new("which")
        .arg(cmd)
        .output()
        .expect("Failed to execute command");
    let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
    path
}