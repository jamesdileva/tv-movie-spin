//! Thin Tauri commands (doc 02): validate → service → DTO.
//! Business rules live in `draw`, `tmdb`, `store`, and `config`.

use crate::config;
use crate::draw::{DrawOutcome, DrawRequest, draw_titles as draw_titles_service};
use crate::store::Db;
use crate::tmdb::TmdbClient;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::State;

pub struct AppState {
    pub db: Arc<Db>,
    pub data_dir: PathBuf,
    pub tmdb: Arc<dyn TmdbClient>,
}

#[derive(Serialize)]
pub struct AppInfo {
    name: &'static str,
    version: &'static str,
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo {
        name: "TV Movie Spin",
        version: env!("CARGO_PKG_VERSION"),
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TokenStatus {
    pub has_token: bool,
}

#[tauri::command]
pub fn get_token_status(state: State<'_, AppState>) -> Result<TokenStatus, String> {
    Ok(TokenStatus {
        has_token: config::has_token(&state.data_dir),
    })
}

/// Validate a pasted token against TMDB, then persist it locally.
/// The token itself is never returned to the frontend (doc 06).
#[tauri::command]
pub async fn set_tmdb_token(
    token: String,
    state: State<'_, AppState>,
) -> Result<TokenStatus, String> {
    let token = token.trim().to_string();
    if token.is_empty() {
        return Err("Paste your TMDB Read Access Token first.".to_string());
    }
    state
        .tmdb
        .validate_token(&token)
        .await
        .map_err(|e| e.user_message())?;
    config::save_token(&state.data_dir, &token)?;
    // Best-effort mirror for potential support/debugging; config is truth.
    let _ = state.db.set_setting("has_token", "true");
    Ok(TokenStatus { has_token: true })
}

#[tauri::command]
pub async fn draw_titles(
    request: DrawRequest,
    state: State<'_, AppState>,
) -> Result<DrawOutcome, String> {
    let token = config::load_token(&state.data_dir).ok_or_else(|| {
        "No TMDB token saved yet. Open Settings and paste your free TMDB Read Access Token."
            .to_string()
    })?;
    draw_titles_service(state.tmdb.as_ref(), &token, &state.db, &request).await
}

#[cfg(test)]
mod tests {
    use super::app_info;

    #[test]
    fn app_info_returns_product_name_and_version() {
        let info = app_info();
        assert_eq!(info.name, "TV Movie Spin");
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
    }
}
