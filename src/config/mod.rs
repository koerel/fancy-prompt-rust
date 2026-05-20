use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ConfigFile {
    pub separator: String,
    pub modules: Vec<ModuleFile>,
    pub mode: String,
    pub theme: String,
    pub themes: Vec<ThemeFile>,
}

#[derive(Debug, Deserialize)]
pub struct ModuleFile {
    pub name: String,
    pub icon: String,
    pub foreground: String,
    pub background: String,
}


#[derive(Debug, Deserialize)]
pub struct ThemeFile {
    pub name: String,
    pub primary: String,
    pub secondary: String,
}

#[derive(Debug)]
pub struct Theme {
    pub name: String,
    pub primary: String,
    pub secondary: String,
}

#[derive(Debug)]
pub struct Config {
    separator: String,
    pub modules: Vec<Module>,
    pub segments: Vec<String>,
    pub home_dir: String,
    pub mode: String,
    pub theme: String,
    pub themes: Vec<Theme>,
}

#[derive(Debug)]
pub struct Module {
    pub name: String,
    pub icon: String,
    pub foreground: String,
    pub background: String,
    pub is_first: bool,
    pub is_last: bool,
    pub index: usize,
}

impl Module {
    pub fn is_even(&self) -> bool {
        self.index % 2 == 0
    }
    pub fn is_odd(&self) -> bool {
        self.index % 2 != 0
    }
}

impl Config {
    pub fn sep(&self) -> &str {
        &self.separator
    }

    pub fn get_module(&self, name: &str) -> &Module {
        self.modules
            .iter()
            .find(|m| m.name == name)
            .expect("Module not found")
    }

    pub fn get_previous_segment(&self, name: &str) -> &str {
        let index = self.segments.iter().position(|s| s == name).unwrap();
        if index == 0 {
            return "";
        }
        &self.segments[index - 1]
    }
}

impl Module {
    pub fn icon(&self) -> String {
        format!(" {} ", self.icon)
    }
    pub fn foreground(&self, config: &Config) -> String {
        let color = match config.theme.as_str() {
            "custom" => &self.foreground.clone(),
            "secondary" => &config.themes.iter().find(|t| t.name == "secondary").unwrap().secondary.clone(),
            _ => &self.foreground.clone(),
            
        };
        color.to_string()
    }
    pub fn background(&self) -> &str {
        &self.background
    }
}

pub fn load() -> Config {
    let home_dir = std::env::var("HOME").expect("Failed to get home directory");
    let config_string = std::fs::read_to_string(format!("{}/.config/fancy-prompt/config.yaml", home_dir))
        .expect("Failed to read config file");
    let config_file: ConfigFile = serde_yaml::from_str(&config_string).expect("Failed to parse config file");
    let segments = config_file.modules.iter().map(|m| m.name.clone()).collect();
    let mut index = 0;
    let length = config_file.modules.len();
    let modules = config_file.modules.iter().map(|m| {
        let mut m = Module {
            name: m.name.clone(),
            icon: m.icon.clone(),
            foreground: m.foreground.clone(),
            background: m.background.clone(),
            is_first: false,
            is_last: false,
            index: 0,
        };
        m.index = index;
        m.is_first = index == 0;
        m.is_last = index == length - 1;
        index += 1;
        return m;
    }).collect();
    let themes = config_file.themes.iter().map(|t| {
        Theme {
            name: t.name.clone(),
            primary: t.primary.clone(),
            secondary: t.secondary.clone(),
        }
    }).collect();
    let config = Config {
        separator: config_file.separator.clone(),
        modules,
        segments,
        home_dir,
        mode: config_file.mode.clone(),
        theme: config_file.theme.clone(),
        themes,
    };
    config
}
