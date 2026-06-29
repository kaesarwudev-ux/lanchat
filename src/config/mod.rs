pub mod theme;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub theme: String,
    pub compact_mode: bool,
    pub notifications_enabled: bool,
    pub sound_enabled: bool,
    pub show_timestamps: bool,
    pub tcp_port: u16, // 0 for OS-assigned
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: "catppuccin".to_string(),
            compact_mode: false,
            notifications_enabled: true,
            sound_enabled: true,
            show_timestamps: true,
            tcp_port: 0,
        }
    }
}

impl AppConfig {
    pub fn get_config_dir() -> Option<PathBuf> {
        dirs::config_dir().map(|mut p| {
            p.push("lanchat");
            p
        })
    }

    pub fn get_data_dir() -> Option<PathBuf> {
        dirs::data_dir().map(|mut p| {
            p.push("lanchat");
            p
        })
    }

    pub fn config_path() -> Result<PathBuf> {
        let mut path = Self::get_config_dir().context("config directory is unavailable")?;
        path.push("config.toml");
        Ok(path)
    }

    pub fn data_path(file_name: &str) -> Result<PathBuf> {
        let mut path = Self::get_data_dir().context("data directory is unavailable")?;
        path.push(file_name);
        Ok(path)
    }

    pub fn ensure_parent_dir(path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("failed to create directory {}", parent.display()))?;
        }
        Ok(())
    }

    pub fn load_or_create() -> Result<Self> {
        let path = Self::config_path()?;

        if path.exists() {
            let raw = fs::read_to_string(&path)
                .with_context(|| format!("failed to read config {}", path.display()))?;
            let config: Self = toml::from_str(&raw)
                .with_context(|| format!("failed to parse config {}", path.display()))?;
            return Ok(config);
        }

        let config = Self::default();
        config.save()?;
        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        Self::ensure_parent_dir(&path)?;
        let raw = toml::to_string_pretty(self).context("failed to serialize app config")?;
        fs::write(&path, raw)
            .with_context(|| format!("failed to write config {}", path.display()))?;
        Ok(())
    }
}
