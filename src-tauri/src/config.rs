//! Local config + TMDB token persistence (doc 06).
//!
//! The token lives only in `<app_data_dir>/config.json` (or, for dev
//! convenience, the `TMDB_READ_ACCESS_TOKEN` env var). It is never logged
//! and never returned to the frontend — the webview only learns
//! `has_token: bool` via `get_token_status`.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const TOKEN_ENV_VAR: &str = "TMDB_READ_ACCESS_TOKEN";

#[derive(Debug, Default, Serialize, Deserialize)]
struct ConfigFile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tmdb_token: Option<String>,
}

pub fn config_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("config.json")
}

/// Load the persisted token, falling back to the dev env var.
pub fn load_token(app_data_dir: &Path) -> Option<String> {
    if let Ok(raw) = fs::read_to_string(config_path(app_data_dir))
        && let Ok(cfg) = serde_json::from_str::<ConfigFile>(&raw)
        && let Some(token) = cfg.tmdb_token.filter(|t| !t.trim().is_empty())
    {
        return Some(token.trim().to_string());
    }
    std::env::var(TOKEN_ENV_VAR)
        .ok()
        .filter(|t| !t.trim().is_empty())
        .map(|t| t.trim().to_string())
}

pub fn has_token(app_data_dir: &Path) -> bool {
    load_token(app_data_dir).is_some()
}

/// Persist the token (trimmed). Creates the app-data dir if needed.
/// Callers must validate the token against TMDB before saving.
pub fn save_token(app_data_dir: &Path, token: &str) -> Result<(), String> {
    let token = token.trim();
    if token.is_empty() {
        return Err("Token is empty.".to_string());
    }
    fs::create_dir_all(app_data_dir)
        .map_err(|e| format!("Could not create app data folder: {e}"))?;
    let cfg = ConfigFile {
        tmdb_token: Some(token.to_string()),
    };
    let body = serde_json::to_string_pretty(&cfg)
        .map_err(|e| format!("Could not serialize config: {e}"))?;
    fs::write(config_path(app_data_dir), body).map_err(|e| format!("Could not save token: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_and_load_token_roundtrip() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert!(load_token(dir.path()).is_none());
        save_token(dir.path(), "  abc123token  ").expect("save");
        assert_eq!(load_token(dir.path()).as_deref(), Some("abc123token"));
        assert!(has_token(dir.path()));
    }

    #[test]
    fn save_rejects_empty_token() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert!(save_token(dir.path(), "   ").is_err());
        assert!(!config_path(dir.path()).exists());
    }
}
