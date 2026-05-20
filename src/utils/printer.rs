const RESET: &str = "\x1b[0m";
pub const DEFAULT_FG: &str = "39";
pub const DEFAULT_BG: &str = "49";

pub fn print(text: &str, fg: &str, bg: &str) -> String {
    let mut output = String::new();
    if fg.contains(",") {
        let fgr = fg.replace(",", ";");
        output.push_str(format!("\x1b[38;2;{}", fgr).as_str());
    } else {
        output.push_str(format!("\x1b[0;{}", fg).as_str());
    }
    if bg.contains(",") {
        let bgr = bg.replace(",", ";");
        output.push_str(format!(";48;2;{}", bgr).as_str());
    } else if bg == "null" {
        output.push_str(format!(";{}", DEFAULT_BG).as_str());
    } else {
        output.push_str(format!(";{}", bg).as_str());
    }
    output.push_str("m");
    output.push_str(text);
    output.push_str(RESET);
    output
}

pub fn print_fg_default(text: &str, _fg: &str, bg: &str) -> String {
    print(text, DEFAULT_FG, bg)
}
