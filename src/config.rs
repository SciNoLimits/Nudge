use crate::engine::config_dir;
use std::fs;

pub struct Config { pub theme: String, pub icons: String, pub rows: usize, pub width: usize, pub border: bool, pub desc: bool, pub fuzzy: bool }
pub const KEYS: [&str; 7] = ["theme", "icons", "rows", "width", "border", "desc", "fuzzy"];

impl Config {
    pub fn load() -> Config {
        let mut c = Config { theme: "dark".into(), icons: "unicode".into(), rows: 8, width: 72, border: true, desc: true, fuzzy: true };
        for line in fs::read_to_string(config_dir().join("config")).unwrap_or_default().lines() {
            if let Some((k, v)) = line.split_once('=') { let _ = c.set(k.trim(), v.trim()); }
        }
        c
    }
    pub fn set(&mut self, key: &str, v: &str) -> Result<(), String> {
        let pick = |all: &[&str]| all.contains(&v).then(|| v.to_string()).ok_or(format!("{key} must be one of: {}", all.join(", ")));
        let num = |lo: usize, hi: usize| v.parse().ok().filter(|n| (lo..=hi).contains(n)).ok_or(format!("{key} must be {lo} to {hi}"));
        let flag = || match v { "on" => Ok(true), "off" => Ok(false), _ => Err(format!("{key} must be on or off")) };
        match key {
            "theme" => self.theme = pick(&["dark", "light", "monokai", "plain"])?,
            "icons" => self.icons = pick(&["unicode", "ascii", "none"])?,
            "rows" => self.rows = num(3, 20)?,
            "width" => self.width = num(30, 120)?,
            "border" => self.border = flag()?,
            "desc" => self.desc = flag()?,
            "fuzzy" => self.fuzzy = flag()?,
            _ => return Err(format!("unknown option '{key}' (options: {})", KEYS.join(", "))),
        }
        Ok(())
    }
    pub fn get(&self, key: &str) -> String {
        let flag = |b: bool| if b { "on" } else { "off" }.to_string();
        match key {
            "theme" => self.theme.clone(),
            "icons" => self.icons.clone(),
            "rows" => self.rows.to_string(),
            "width" => self.width.to_string(),
            "border" => flag(self.border),
            "desc" => flag(self.desc),
            _ => flag(self.fuzzy),
        }
    }
    pub fn save(&self) -> std::io::Result<()> {
        fs::create_dir_all(config_dir())?;
        let text: String = KEYS.iter().map(|k| format!("{k}={}\n", self.get(k))).collect();
        fs::write(config_dir().join("config"), text)
    }
}
