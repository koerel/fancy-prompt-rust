use super::builder::build_segment;
use crate::config::Config;
use std::collections::HashSet;
use std::env;
use std::process::Command;

pub async fn precheck(_config: &Config) -> bool {
    let mut cwd = env::current_dir().unwrap();
    for _ in 0..4 {
        if cwd.join(".git").exists() {
            return true;
        }
        if !cwd.pop() {
            break;
        }
    }
    false
}

pub async fn run(config: &Config) -> String {
    if !precheck(config).await {
        return build_segment("git", config, "");
    }
    let mut output = String::new();
    let cmd = "git";
    let git_status = Command::new(&cmd)
        .args(&["status", "--porcelain", "-b"])
        .output()
        .expect("Failed to execute git status");

    let stdout = String::from_utf8_lossy(&git_status.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    let mut changes = String::new();
    if let Some(first_line) = lines.get(0) {
        if first_line.contains("## No commits yet on") {
            output.push_str(&first_line.replace("## No commits yet on ", ""));
        } else {
            let mut branch = first_line
                .split("...")
                .next()
                .unwrap_or("")
                .replace("## ", "");
            branch.truncate(30);
            output.push_str(&branch);
        }

        if first_line.contains("ahead") {
            changes.push_str("⇡");
        }
        if first_line.contains("behind") {
            changes.push_str("⇣");
        }
    }

    changes.push_str(&get_modified(&lines));

    if !changes.is_empty() {
        output.push_str("<");
        output.push_str(&changes);
        output.push_str(">");
    }

    build_segment("git", config, &output)
}

fn get_modified(lines: &[&str]) -> String {
    let mut changes = String::new();
    let mut seen_icons = HashSet::new();

    for line in lines {
        if line.len() > 2 {
            let flags = &line[0..2];
            match flags {
                "??" => {
                    if seen_icons.insert("untracked") {
                        changes.push_str("?");
                    }
                }
                " M" => {
                    if seen_icons.insert("modified") {
                        changes.push_str("!");
                    }
                }
                " D" => {
                    if seen_icons.insert("deleted") {
                        changes.push_str("✘");
                    }
                }
                "D " | "M " | "A " | "R " | "C " => {
                    if seen_icons.insert("staged") {
                        changes.push_str("+");
                    }
                }
                _ => {}
            }
        }
    }

    changes
}
