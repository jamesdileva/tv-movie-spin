//! Thin Tauri commands (doc 02): validate → service → DTO.
//! Business rules live in `draw`, `tmdb`, `store`, and `config`.

use crate::config;
use crate::draw::{DrawRequest, draw_titles as draw_titles_service};
use crate::store::{CachedTitle, Db};
use crate::tmdb::TmdbClient;
use crate::tmdb::types::MediaType;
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

/// Clue-only view of a drawn title for the face-down mystery cards
/// (doc 05 step 3). Deliberately has NO title/overview/poster fields:
/// the frontend structurally cannot reveal what it never receives.
/// `tmdb_id`/`media_type` travel along for the Sprint 5 reveal call.
#[derive(Debug, Serialize)]
pub struct MysteryClue {
    pub tmdb_id: i64,
    pub media_type: MediaType,
    pub release_year: Option<i32>,
    pub genre_ids: Vec<i32>,
    pub vote_average: f64,
    pub runtime_or_seasons: Option<String>,
}

fn mystery_clue_from_cached(t: &CachedTitle) -> MysteryClue {
    MysteryClue {
        tmdb_id: t.tmdb_id,
        media_type: t.media_type,
        release_year: t.release_year,
        genre_ids: t.genre_ids.clone(),
        vote_average: t.vote_average,
        runtime_or_seasons: t.runtime_or_seasons.clone(),
    }
}

#[derive(Debug, Serialize)]
pub struct MysteryDrawOutcome {
    pub cards: Vec<MysteryClue>,
    pub expanded_pool: bool,
    pub from_cache: bool,
}

#[tauri::command]
pub async fn draw_mystery(
    request: DrawRequest,
    state: State<'_, AppState>,
) -> Result<MysteryDrawOutcome, String> {
    let token = config::load_token(&state.data_dir).ok_or_else(|| {
        "No TMDB token saved yet. Open Settings and paste your free TMDB Read Access Token."
            .to_string()
    })?;
    let outcome = draw_titles_service(state.tmdb.as_ref(), &token, &state.db, &request).await?;
    Ok(MysteryDrawOutcome {
        cards: outcome
            .titles
            .iter()
            .map(mystery_clue_from_cached)
            .collect(),
        expanded_pool: outcome.expanded_pool,
        from_cache: outcome.from_cache,
    })
}

fn parse_media_type(s: &str) -> Result<MediaType, String> {
    MediaType::from_storage(s).ok_or_else(|| format!("Unknown media type: {s}"))
}

fn load_token_or_err(data_dir: &std::path::Path) -> Result<String, String> {
    config::load_token(data_dir).ok_or_else(|| {
        "No TMDB token saved yet. Open Settings and paste your free TMDB Read Access Token."
            .to_string()
    })
}

#[tauri::command]
pub async fn reveal_title(
    tmdb_id: i64,
    media_type: String,
    state: State<'_, AppState>,
) -> Result<crate::reveal::RevealOutcome, String> {
    let token = load_token_or_err(&state.data_dir)?;
    crate::reveal::reveal_title(
        state.tmdb.as_ref(),
        &token,
        &state.db,
        &state.data_dir,
        parse_media_type(&media_type)?,
        tmdb_id,
    )
    .await
}

#[derive(Debug, Serialize)]
pub struct HistoryAck {
    pub status: String,
}

#[tauri::command]
pub fn record_history(
    tmdb_id: i64,
    media_type: String,
    status: String,
    state: State<'_, AppState>,
) -> Result<HistoryAck, String> {
    state
        .db
        .record_history(tmdb_id, parse_media_type(&media_type)?, &status)?;
    Ok(HistoryAck { status })
}

/// Only `https://www.youtube.com/watch?v=…` (or bare youtube.com) URLs
/// may be opened — the trailer button is the sole caller, and TMDB
/// video keys are the only input that should ever reach the opener.
fn is_youtube_watch_url(url: &str) -> bool {
    let rest = url
        .strip_prefix("https://www.youtube.com/watch?")
        .or_else(|| url.strip_prefix("https://youtube.com/watch?"));
    let Some(rest) = rest else { return false };
    (rest.starts_with("v=") || rest.contains("&v="))
        && rest
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_=&%.".contains(c))
}

#[tauri::command]
pub fn open_external(url: String, app: tauri::AppHandle) -> Result<(), String> {
    if !is_youtube_watch_url(&url) {
        return Err("Only YouTube trailer links can be opened from the app.".to_string());
    }
    use tauri_plugin_opener::OpenerExt;
    app.opener()
        .open_url(&url, None::<&str>)
        .map_err(|_| "Could not open the trailer link in your browser.".to_string())
}

#[cfg(test)]
mod tests {
    use super::{app_info, is_youtube_watch_url, mystery_clue_from_cached};
    use crate::store::CachedTitle;
    use crate::tmdb::types::MediaType;

    #[test]
    fn app_info_returns_product_name_and_version() {
        let info = app_info();
        assert_eq!(info.name, "TV Movie Spin");
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn mystery_clue_serializes_without_title_or_poster() {
        let cached = CachedTitle {
            tmdb_id: 27205,
            media_type: MediaType::Movie,
            title: "Inception".into(),
            release_year: Some(2010),
            vote_average: 8.4,
            vote_count: 38000,
            runtime_or_seasons: Some("148 min".into()),
            runtime_minutes: Some(148),
            number_of_seasons: None,
            genre_ids: vec![28, 878],
            overview: Some("A thief...".into()),
            poster_path: Some("/poster.jpg".into()),
            us_providers: vec![],
            cached_at: None,
        };
        let clue = mystery_clue_from_cached(&cached);
        let json = serde_json::to_value(&clue).expect("serialize clue");
        let obj = json.as_object().expect("object");
        assert!(!obj.contains_key("title"), "clue must not leak the title");
        assert!(!obj.contains_key("poster_path"));
        assert!(!obj.contains_key("overview"));
        assert_eq!(obj["release_year"], 2010);
        assert_eq!(obj["genre_ids"], serde_json::json!([28, 878]));
        assert_eq!(obj["runtime_or_seasons"], "148 min");
        assert_eq!(obj["tmdb_id"], 27205);
    }

    #[test]
    fn youtube_watch_url_validation_is_strict() {
        assert!(is_youtube_watch_url(
            "https://www.youtube.com/watch?v=YoHD9YEpossibly"
        ));
        assert!(is_youtube_watch_url(
            "https://youtube.com/watch?v=abc-123_X"
        ));
        assert!(!is_youtube_watch_url("https://www.youtube.com/watch"));
        assert!(!is_youtube_watch_url("https://youtu.be/abc123"));
        assert!(!is_youtube_watch_url("https://vimeo.com/123"));
        assert!(!is_youtube_watch_url("http://www.youtube.com/watch?v=abc"));
        assert!(!is_youtube_watch_url(
            "https://www.youtube.com/watch?v=abc&x=$(evil)"
        ));
        assert!(!is_youtube_watch_url("javascript:alert(1)"));
    }
}
