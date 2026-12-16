//! Reveal service (doc 05 step 4, doc 04): DB-first title lookup,
//! US providers + trailer enrichment (best effort), poster bytes
//! cached on disk and returned as a data URL, 2-sentence hook.

use crate::store::{CachedTitle, Db};
use crate::tmdb::TmdbClient;
use crate::tmdb::types::{MediaType, TmdbDetails};
use base64::Engine;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Serialize)]
pub struct RevealOutcome {
    pub tmdb_id: i64,
    pub media_type: MediaType,
    pub title: String,
    pub release_year: Option<i32>,
    pub vote_average: f64,
    pub vote_count: i64,
    pub genre_ids: Vec<i32>,
    pub hook: Option<String>,
    pub runtime_or_seasons: Option<String>,
    pub poster_data_url: Option<String>,
    pub trailer_url: Option<String>,
    pub us_providers: Vec<String>,
}

/// First two sentences of an overview (sentence = text ending in
/// `.`/`!`/`?` followed by space or end). Returns the whole trimmed
/// text when it has fewer than two sentences.
pub fn two_sentence_hook(overview: Option<&str>) -> Option<String> {
    let text = overview?.trim();
    if text.is_empty() {
        return None;
    }
    let mut sentences = 0usize;
    let mut end = text.len();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    for (i, (byte_idx, ch)) in chars.iter().enumerate() {
        if matches!(ch, '.' | '!' | '?') {
            let next_is_end = i + 1 >= chars.len();
            let next_is_space = i + 1 < chars.len() && chars[i + 1].1 == ' ';
            if next_is_end || next_is_space {
                sentences += 1;
                if sentences == 2 {
                    end = byte_idx + ch.len_utf8();
                    break;
                }
            }
        }
    }
    let hook = text[..end].trim();
    if hook.is_empty() {
        None
    } else {
        Some(hook.to_string())
    }
}

fn display_from_details(media_type: MediaType, d: &TmdbDetails) -> CachedTitle {
    let (runtime_or_seasons, runtime_minutes, number_of_seasons) = match media_type {
        MediaType::Movie => (d.runtime.map(|r| format!("{r} min")), d.runtime, None),
        MediaType::Tv => {
            let display = d.number_of_seasons.map(|s| {
                if s == 1 {
                    "1 season".to_string()
                } else {
                    format!("{s} seasons")
                }
            });
            (display, None, d.number_of_seasons)
        }
    };
    let release_year = d
        .release_date
        .as_deref()
        .or(d.first_air_date.as_deref())
        .and_then(|date| date.split('-').next())
        .and_then(|y| y.parse::<i32>().ok());

    CachedTitle {
        tmdb_id: d.id.unwrap_or(0),
        media_type,
        title: d
            .title
            .clone()
            .or_else(|| d.name.clone())
            .unwrap_or_else(|| "Untitled".to_string()),
        release_year,
        vote_average: d.vote_average.unwrap_or(0.0),
        vote_count: d.vote_count.unwrap_or(0),
        runtime_or_seasons,
        runtime_minutes,
        number_of_seasons,
        genre_ids: d.genre_ids.clone(),
        overview: d.overview.clone(),
        poster_path: d.poster_path.clone(),
        us_providers: Vec::new(),
        cached_at: None,
    }
}

pub fn poster_cache_path(data_dir: &Path, media_type: MediaType, id: i64) -> PathBuf {
    data_dir
        .join("poster-cache")
        .join(format!("{}_{}.jpg", media_type.as_str(), id))
}

fn bytes_to_data_url(bytes: &[u8]) -> String {
    format!(
        "data:image/jpeg;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    )
}

fn read_cached_poster(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    if bytes.is_empty() {
        return None;
    }
    Some(bytes_to_data_url(&bytes))
}

/// Serve the poster from disk cache if present; otherwise download
/// from TMDB's image CDN, cache the bytes, and return a data URL.
/// Any failure (offline, bad path, oversize) yields `None` — the UI
/// shows a styled placeholder instead.
async fn poster_data_url(
    data_dir: &Path,
    media_type: MediaType,
    id: i64,
    poster_path: Option<&str>,
) -> Option<String> {
    let cache_path = poster_cache_path(data_dir, media_type, id);
    if let Some(url) = read_cached_poster(&cache_path) {
        return Some(url);
    }
    let poster_path = poster_path?;
    if poster_path.contains("..") || poster_path.contains("://") {
        return None;
    }
    let url = format!(
        "https://image.tmdb.org/t/p/w500{}",
        if poster_path.starts_with('/') {
            poster_path.to_string()
        } else {
            format!("/{poster_path}")
        }
    );
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .ok()?;
    let resp = client.get(&url).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let bytes = resp.bytes().await.ok()?;
    if bytes.is_empty() || bytes.len() > 2_000_000 {
        return None;
    }
    if let Some(parent) = cache_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(&cache_path, &bytes);
    Some(bytes_to_data_url(&bytes))
}

pub async fn reveal_title(
    client: &dyn TmdbClient,
    token: &str,
    db: &Db,
    data_dir: &Path,
    media_type: MediaType,
    id: i64,
) -> Result<RevealOutcome, String> {
    // DB-first: draws cache every dealt title. Fall back to the
    // details endpoint (and cache the result) on a miss. Rows older
    // than 30 days are refreshed best-effort (Sprint 7 TTL); a
    // failed refresh keeps the stale cached copy.
    let mut cached = match db.get_title(id, media_type)? {
        Some(t) => t,
        None => {
            let details = client
                .details(token, media_type, id)
                .await
                .map_err(|e| e.user_message())?;
            let mut t = display_from_details(media_type, &details);
            t.tmdb_id = id;
            t
        }
    };
    if db.is_stale(id, media_type, 30).unwrap_or(false)
        && let Ok(details) = client.details(token, media_type, id).await
    {
        let mut refreshed = display_from_details(media_type, &details);
        refreshed.tmdb_id = id;
        cached = refreshed;
    }

    // Enrichment is best-effort: providers/trailer failures degrade to
    // empty/absent in the UI, never block the reveal itself.
    let providers = client
        .watch_providers(token, media_type, id)
        .await
        .unwrap_or_default();
    cached.us_providers = providers.clone();
    let _ = db.upsert_title(&cached);

    let trailer_url = client
        .trailer_url(token, media_type, id)
        .await
        .unwrap_or_default();
    let poster = poster_data_url(data_dir, media_type, id, cached.poster_path.as_deref()).await;

    Ok(RevealOutcome {
        tmdb_id: cached.tmdb_id,
        media_type: cached.media_type,
        title: cached.title.clone(),
        release_year: cached.release_year,
        vote_average: cached.vote_average,
        vote_count: cached.vote_count,
        genre_ids: cached.genre_ids.clone(),
        hook: two_sentence_hook(cached.overview.as_deref()),
        runtime_or_seasons: cached.runtime_or_seasons.clone(),
        poster_data_url: poster,
        trailer_url,
        us_providers: providers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tmdb::client::TmdbError;
    use crate::tmdb::query::DiscoverParams;
    use crate::tmdb::types::{DiscoverResponse, TmdbDetails};
    use async_trait::async_trait;
    use std::collections::HashMap;

    #[test]
    fn hook_takes_first_two_sentences() {
        assert_eq!(
            two_sentence_hook(Some("One. Two! Three? Four.")),
            Some("One. Two!".to_string())
        );
        assert_eq!(
            two_sentence_hook(Some("Only one sentence.")),
            Some("Only one sentence.".to_string())
        );
        assert_eq!(
            two_sentence_hook(Some("No terminator at all")),
            Some("No terminator at all".to_string())
        );
        assert_eq!(two_sentence_hook(Some("  ")), None);
        assert_eq!(two_sentence_hook(None), None);
    }

    #[test]
    fn poster_cache_hit_returns_data_url() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = poster_cache_path(dir.path(), MediaType::Movie, 27205);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"fake-jpeg-bytes").unwrap();
        let url = read_cached_poster(&path).expect("cached");
        assert!(url.starts_with("data:image/jpeg;base64,"));
        assert!(url.len() > "data:image/jpeg;base64,".len());
        assert_eq!(read_cached_poster(&dir.path().join("missing.jpg")), None);
    }

    #[derive(Default)]
    struct FakeRevealClient {
        details: HashMap<i64, TmdbDetails>,
        fail_details: bool,
    }

    #[async_trait]
    impl TmdbClient for FakeRevealClient {
        async fn validate_token(&self, _t: &str) -> Result<(), TmdbError> {
            Ok(())
        }
        async fn discover(
            &self,
            _t: &str,
            _p: &DiscoverParams,
        ) -> Result<DiscoverResponse, TmdbError> {
            Ok(DiscoverResponse {
                page: 1,
                total_pages: 0,
                total_results: 0,
                results: vec![],
            })
        }
        async fn details(
            &self,
            _t: &str,
            _m: MediaType,
            id: i64,
        ) -> Result<TmdbDetails, TmdbError> {
            if self.fail_details {
                return Err(TmdbError::Unauthorized);
            }
            Ok(self.details.get(&id).cloned().unwrap_or_default())
        }
        async fn watch_providers(
            &self,
            _t: &str,
            _m: MediaType,
            _id: i64,
        ) -> Result<Vec<String>, TmdbError> {
            Ok(vec!["Netflix".to_string(), "Max".to_string()])
        }
        async fn trailer_url(
            &self,
            _t: &str,
            _m: MediaType,
            _id: i64,
        ) -> Result<Option<String>, TmdbError> {
            Ok(Some("https://www.youtube.com/watch?v=abc".to_string()))
        }
    }

    fn inception() -> CachedTitle {
        CachedTitle {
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
            overview: Some("A thief steals secrets. He is offered a deal. Chaos ensues.".into()),
            poster_path: None,
            us_providers: vec![],
            cached_at: None,
        }
    }

    #[tokio::test]
    async fn reveal_from_cache_enriches_and_trims_hook() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = Db::open(&dir.path().join("t.db")).expect("db");
        db.upsert_title(&inception()).unwrap();
        let client = FakeRevealClient::default();

        let out = reveal_title(&client, "tok", &db, dir.path(), MediaType::Movie, 27205)
            .await
            .expect("reveal");
        assert_eq!(out.title, "Inception");
        assert_eq!(
            out.hook.as_deref(),
            Some("A thief steals secrets. He is offered a deal.")
        );
        assert_eq!(
            out.us_providers,
            vec!["Netflix".to_string(), "Max".to_string()]
        );
        assert_eq!(
            out.trailer_url.as_deref(),
            Some("https://www.youtube.com/watch?v=abc")
        );
        // Providers persisted back into the cache row.
        let stored = db.get_title(27205, MediaType::Movie).unwrap().unwrap();
        assert_eq!(stored.us_providers.len(), 2);
    }

    #[tokio::test]
    async fn reveal_miss_fetches_details_and_caches() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = Db::open(&dir.path().join("t.db")).expect("db");
        let mut client = FakeRevealClient::default();
        client.details.insert(
            95396,
            TmdbDetails {
                id: Some(95396),
                name: Some("Severance".into()),
                first_air_date: Some("2022-02-18".into()),
                number_of_seasons: Some(2),
                vote_average: Some(8.4),
                vote_count: Some(2500),
                genre_ids: vec![18, 9648],
                overview: Some("Mark leads a team. Memories are split.".into()),
                ..Default::default()
            },
        );

        let out = reveal_title(&client, "tok", &db, dir.path(), MediaType::Tv, 95396)
            .await
            .expect("reveal");
        assert_eq!(out.title, "Severance");
        assert_eq!(out.release_year, Some(2022));
        assert_eq!(out.runtime_or_seasons.as_deref(), Some("2 seasons"));
        assert!(db.get_title(95396, MediaType::Tv).unwrap().is_some());
    }

    #[tokio::test]
    async fn fresh_cache_reveal_needs_no_details_call() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = Db::open(&dir.path().join("t.db")).expect("db");
        db.upsert_title(&inception()).unwrap();
        let client = FakeRevealClient {
            fail_details: true,
            ..Default::default()
        };
        let out = reveal_title(&client, "tok", &db, dir.path(), MediaType::Movie, 27205)
            .await
            .expect("fresh cache reveal");
        assert_eq!(out.title, "Inception");
    }

    #[tokio::test]
    async fn stale_cache_reveal_refreshes_from_details() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = Db::open(&dir.path().join("t.db")).expect("db");
        db.upsert_title(&inception()).unwrap();
        db.set_cached_at(27205, MediaType::Movie, "2000-01-01 00:00:00")
            .unwrap();
        let mut client = FakeRevealClient::default();
        client.details.insert(
            27205,
            TmdbDetails {
                id: Some(27205),
                title: Some("Inception Refreshed".into()),
                runtime: Some(148),
                vote_average: Some(8.4),
                vote_count: Some(38000),
                genre_ids: vec![28, 878],
                overview: Some("Fresh overview here.".into()),
                ..Default::default()
            },
        );
        let out = reveal_title(&client, "tok", &db, dir.path(), MediaType::Movie, 27205)
            .await
            .expect("stale refresh reveal");
        assert_eq!(out.title, "Inception Refreshed");
        assert_eq!(out.hook.as_deref(), Some("Fresh overview here."));
    }

    #[tokio::test]
    async fn reveal_propagates_details_failure_on_miss() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = Db::open(&dir.path().join("t.db")).expect("db");
        let client = FakeRevealClient {
            fail_details: true,
            ..Default::default()
        };
        let err = reveal_title(&client, "tok", &db, dir.path(), MediaType::Movie, 1)
            .await
            .unwrap_err();
        assert!(err.contains("rejected"), "got: {err}");
    }
}
