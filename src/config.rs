use serde::{Deserialize, Serialize};
use std::{env, fs, path::PathBuf, fs::create_dir_all};

#[derive(Serialize, Deserialize, Clone)]
pub struct LauncherConfig {
    pub accounts: Vec<String>,
    pub last_account: usize,
    pub enable_rpc: bool,
    pub debug_mode: bool,
    pub java_path: Option<PathBuf>,
    pub java_memory: u64,
}


impl Default for LauncherConfig {
    fn default() -> Self {
        Self {
            accounts: vec![],
            last_account: 0,
            enable_rpc: true,
            debug_mode: false,
            java_path: detect_java_path(),
            java_memory: 4096,
        }
    }
}

fn detect_java_path() -> Option<PathBuf> {
    if let Ok(java_home) = env::var("JAVA_HOME") {
        let mut p = PathBuf::from(java_home);

        if cfg!(target_os = "windows") {
            p.push("bin");
            p.push("java.exe");
        } else {
            p.push("bin");
            p.push("java");
        }

        if p.exists() {
            return Some(p);
        }
    }

    None
}
pub fn clear_accounts() -> Result<(), Box<dyn std::error::Error>> {
    let mut cfg = load_config();

    cfg.accounts.clear();
    cfg.last_account = 0;

    let mut p = base_dir();
    p.push("config.json");

    fs::write(p, serde_json::to_string_pretty(&cfg)?)?;
    Ok(())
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

    let mut cfg = if let Ok(txt) = fs::read_to_string(&p) {
        serde_json::from_str(&txt).unwrap_or_default()
    } else {
        LauncherConfig::default()
    };

    if cfg.java_path.is_none() {
        cfg.java_path = detect_java_path();
    }

    cfg
}


pub fn save_config(cfg: &LauncherConfig) {
    let mut p = base_dir();
    p.push("config.json");
    let _ = fs::write(p, serde_json::to_string_pretty(cfg).unwrap());
}
