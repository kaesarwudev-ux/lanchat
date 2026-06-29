use crate::config::AppConfig;
use crate::core::{PeerId, UserId};
use crate::utils::color::is_valid_hex_color;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Identity {
    pub peer_id: PeerId,
    // Persistent key material will move into the security module in a later unit.
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PresenceState {
    Online,
    Idle,
    Busy,
    Offline,
}

#[derive(Debug, Clone)]
pub struct UserProfile {
    pub user_id: UserId,
    pub username: String,
    pub display_name: String,
    pub color: String,
    pub status: Option<String>,
    pub bio: Option<String>,
    pub presence: PresenceState,
}

#[derive(Debug, Clone)]
pub struct PeerInfo {
    pub peer_id: PeerId,
    pub username: String,
    pub display_name: String,
    pub tcp_port: u16,
    pub app_version: String,
    pub last_seen: i64,
    pub presence: PresenceState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredUserProfile {
    user_id: UserId,
    username: String,
    display_name: String,
    color: String,
    status: Option<String>,
    bio: Option<String>,
    presence: PresenceState,
}

impl UserProfile {
    pub fn load_or_create() -> Result<Self> {
        let path = AppConfig::data_path("profile.json")?;

        if path.exists() {
            let raw = fs::read_to_string(&path)
                .with_context(|| format!("failed to read profile {}", path.display()))?;
            let stored: StoredUserProfile = serde_json::from_str(&raw)
                .with_context(|| format!("failed to parse profile {}", path.display()))?;

            let mut profile = Self {
                user_id: stored.user_id,
                username: sanitize_username(&stored.username),
                display_name: stored.display_name.trim().to_string(),
                color: stored.color,
                status: stored.status,
                bio: stored.bio,
                presence: stored.presence,
            };

            if profile.display_name.is_empty() {
                profile.display_name = profile.username.clone();
            }

            if !is_valid_hex_color(&profile.color) {
                profile.color = default_color().to_string();
            }

            return Ok(profile);
        }

        let seed = Uuid::new_v4().simple().to_string();
        let username = format!("user_{}", &seed[..8]);
        let profile = Self {
            user_id: UserId(Uuid::new_v4()),
            username: username.clone(),
            display_name: username,
            color: default_color().to_string(),
            status: Some("Online".to_string()),
            bio: None,
            presence: PresenceState::Online,
        };

        profile.save()?;
        Ok(profile)
    }

    pub fn save(&self) -> Result<()> {
        let path = AppConfig::data_path("profile.json")?;
        AppConfig::ensure_parent_dir(&path)?;
        let stored = StoredUserProfile {
            user_id: self.user_id,
            username: sanitize_username(&self.username),
            display_name: self.display_name.trim().to_string(),
            color: if is_valid_hex_color(&self.color) {
                self.color.clone()
            } else {
                default_color().to_string()
            },
            status: self.status.clone(),
            bio: self.bio.clone(),
            presence: self.presence.clone(),
        };
        let raw = serde_json::to_string_pretty(&stored).context("failed to serialize profile")?;
        fs::write(&path, raw)
            .with_context(|| format!("failed to write profile {}", path.display()))?;
        Ok(())
    }
}

fn sanitize_username(value: &str) -> String {
    let cleaned: String = value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || *character == '_')
        .collect();

    if cleaned.is_empty() {
        "user_local".to_string()
    } else {
        cleaned
    }
}

fn default_color() -> &'static str {
    "#7A5CFF"
}
