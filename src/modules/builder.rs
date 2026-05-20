use crate::{
    config::Config,
    utils::printer::{print, print_fg_default, DEFAULT_BG},
};

pub fn build_segment(name: &str, config: &Config, data: &str) -> String {
    if config.mode == "powerline" {
        return build_powerline_segment(name, config, data);
    } else {
        return build_normal_segment(name, config, data);
    }
}

pub fn build_normal_segment(name: &str, config: &Config, data: &str) -> String {
    let current_module = config.get_module(name);
    let icon = current_module.icon();
    let fg = current_module.foreground(config);
    let bg = current_module.background();
    // let sep = config.sep();

    let icon = if data.len() > 0 { print(icon.as_str(), &fg, bg) } else { "".to_string() };
    if config.theme == "icons" {
        let data = print_fg_default(data, &fg, bg);
        return format!("{}{}", icon, data);
    }
    let data = print(data, &fg, bg);
    format!("{}{}", icon, data)
}

fn build_powerline_segment(name: &str, config: &Config, data: &str) -> String {
    let current_module = config.get_module(name);
    if current_module.is_first {
        return build_first_powerline_segment(name, config, data);
    } else if current_module.is_last {
        return build_last_powerline_segment(name, config, data);
    } else {
        return build_middle_powerline_segment(name, config, data);
    }
}

fn build_first_powerline_segment(name: &str, config: &Config, data: &str) -> String {
    let current_module = config.get_module(name);
    let fg = current_module.foreground(config);
    let bg = current_module.background();
    let icon = if data.len() > 0 { print(current_module.icon().as_str(), &fg, bg) } else { "".to_string() };
    let value = print(data, &fg, bg);
    format!("{}{}", icon, value)
}

fn build_last_powerline_segment(name: &str, config: &Config, data: &str) -> String {
    let current_module = config.get_module(name);
    let previous_segment = config.get_previous_segment(name);
    let previous_module = config.get_module(previous_segment);
    let fg = current_module.foreground(config);
    let bg = current_module.background();
    let sep = print(
        config.sep(),
        &bg_to_fg(previous_module.background().to_string()),
        bg,
    );
    let icon = if data.len() > 0 { print(current_module.icon().as_str(), &fg, bg) } else { "".to_string() };
    let value = print(data, &fg, bg);
    let closing_sep = print(config.sep(), &bg_to_fg(bg.to_string()), DEFAULT_BG);
    format!("{}{}{}{}", sep, icon, value, closing_sep)
}

fn build_middle_powerline_segment(name: &str, config: &Config, data: &str) -> String {
    let current_module = config.get_module(name);
    let previous_segment = config.get_previous_segment(name);
    let previous_module = config.get_module(previous_segment);
    let fg = current_module.foreground(config);
    let bg = current_module.background();
    let sep = print(
        config.sep(),
        &bg_to_fg(previous_module.background().to_string()),
        bg,
    );
    let icon = if data.len() > 0 { print(current_module.icon().as_str(), &fg, bg) } else { "".to_string() };
    let value = print(&data, &fg, bg);
    format!("{}{}{}", sep, icon, value)
}

fn bg_to_fg(input: String) -> String {
    if input.contains(",") {
        return input;
    }
    let bg: u32 = input.parse().expect("Failed to parse ASCII color");
    let fg = bg - 10;
    fg.to_string()
}
