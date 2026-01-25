use serde::{Deserialize, Serialize};
use std::{env, fs, path::PathBuf, fs::create_dir_all};

#[derive(Serialize, Deserialize, Clone)]
pub struct LauncherConfig {
    pub accounts: Vec<String>,
    pub last_account: usize,
    pub enable_rpc: bool,
    pub debug_mode: bool,
}

impl Default for LauncherConfig {
    fn default() -> Self {
        Self {
            accounts: vec![],
            last_account: 0,
            enable_rpc: true,
            debug_mode: false,
        }
    }
}

fn base_dir() -> PathBuf {
    let base = if cfg!(target_os = "windows") {
        env::var("APPDATA").unwrap()
    } else {
        format!("{}/.local/share", env::var("HOME").unwrap())
    };

    let mut p = PathBuf::from(base);
    p.push("dawnclient");
    create_dir_all(&p).ok();
    p
}

pub fn load_config() -> LauncherConfig {
    let mut p = base_dir();
    p.push("config.json");

    if let Ok(txt) = fs::read_to_string(&p) {
        serde_json::from_str(&txt).unwrap_or_default()
    } else {
        LauncherConfig::default()
    }
}

pub fn save_config(cfg: &LauncherConfig) {
    let mut p = base_dir();
    p.push("config.json");
    let _ = fs::write(p, serde_json::to_string_pretty(cfg).unwrap());
}
