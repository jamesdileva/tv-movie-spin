//! Draw service: smart page randomization + history exclusion +
//! single-pass fallback relaxation (doc 04). Returns 3 distinct,
//! gated titles and caches them before returning.

use crate::store::{CachedTitle, Db};
use crate::tmdb::TmdbClient;
use crate::tmdb::query::{DiscoverParams, MAX_PAGES};
use crate::tmdb::types::{Era, MediaType, TmdbDetails, TmdbTitle};
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawFormat {
    MovieOnly,
    TvOnly,
    Both,
}

impl DrawFormat {
    pub fn from_frontend(s: &str) -> Result<Self, String> {
        match s {
            "movie" | "Movies" => Ok(DrawFormat::MovieOnly),
            "tv" | "TV Shows" | "tv shows" => Ok(DrawFormat::TvOnly),
            "both" | "Both" => Ok(DrawFormat::Both),
            other => Err(format!("Unknown format filter: {other}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrawRequest {
    pub format: String,
    pub era: String,
    #[serde(default)]
    pub without_genres: Vec<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrawOutcome {
    pub titles: Vec<CachedTitle>,
    pub expanded_pool: bool,
}

fn shuffled_pages(cap: u32) -> Vec<u32> {
    let mut pages: Vec<u32> = (2..=cap).collect();
    pages.shuffle(&mut rand::thread_rng());
    pages
}

fn add_candidates(
    resp_results: &[TmdbTitle],
    excluded: &HashSet<i64>,
    seen: &mut HashSet<i64>,
    out: &mut Vec<TmdbTitle>,
) {
    for t in resp_results {
        if excluded.contains(&t.id) || !seen.insert(t.id) {
            continue;
        }
        out.push(t.clone());
    }
}

/// Collect up to `target` distinct eligible titles for one media type.
/// Returns `(candidates, expanded_pool)` — `expanded_pool` is true when
/// the single relaxed fallback pass was needed to reach the target.
async fn collect_pool(
    client: &dyn TmdbClient,
    token: &str,
    media_type: MediaType,
    era: Era,
    without_genres: &[i32],
    excluded: &HashSet<i64>,
    target: usize,
) -> Result<(Vec<TmdbTitle>, bool), String> {
    let base = DiscoverParams::new(media_type, era, without_genres.to_vec());
    let mut seen: HashSet<i64> = HashSet::new();
    let mut candidates: Vec<TmdbTitle> = Vec::new();

    let first = client
        .discover(token, &base.clone().with_page(1))
        .await
        .map_err(|e| e.user_message())?;
    let cap = first.total_pages.min(MAX_PAGES);
    add_candidates(&first.results, excluded, &mut seen, &mut candidates);

    for page in shuffled_pages(cap) {
        if candidates.len() >= target {
            break;
        }
        let resp = client
            .discover(token, &base.clone().with_page(page))
            .await
            .map_err(|e| e.user_message())?;
        add_candidates(&resp.results, excluded, &mut seen, &mut candidates);
    }

    if candidates.len() >= target {
        return Ok((candidates, false));
    }

    // Single silent fallback pass: halve the vote-count floor (doc 04).
    let relaxed_base = base.relaxed();
    let first = client
        .discover(token, &relaxed_base.clone().with_page(1))
        .await
        .map_err(|e| e.user_message())?;
    let cap = first.total_pages.min(MAX_PAGES);
    add_candidates(&first.results, excluded, &mut seen, &mut candidates);
    for page in shuffled_pages(cap) {
        if candidates.len() >= target {
            break;
        }
        let resp = client
            .discover(token, &relaxed_base.clone().with_page(page))
            .await
            .map_err(|e| e.user_message())?;
        add_candidates(&resp.results, excluded, &mut seen, &mut candidates);
    }

    Ok((candidates, true))
}

fn to_cached(media_type: MediaType, t: &TmdbTitle, details: &TmdbDetails) -> CachedTitle {
    let (runtime_or_seasons, runtime_minutes, number_of_seasons) = match media_type {
        MediaType::Movie => (
            details.runtime.map(|r| format!("{r} min")),
            details.runtime,
            None,
        ),
        MediaType::Tv => {
            let display = details.number_of_seasons.map(|s| {
                if s == 1 {
                    "1 season".to_string()
                } else {
                    format!("{s} seasons")
                }
            });
            (display, None, details.number_of_seasons)
        }
    };

    CachedTitle {
        tmdb_id: t.id,
        media_type,
        title: t.display_title(),
        release_year: t.release_year(),
        vote_average: t.vote_average,
        vote_count: t.vote_count,
        runtime_or_seasons,
        runtime_minutes,
        number_of_seasons,
        genre_ids: t.genre_ids.clone(),
        overview: t.overview.clone(),
        poster_path: t.poster_path.clone(),
        us_providers: Vec::new(),
        cached_at: None,
    }
}

pub async fn draw_titles(
    client: &dyn TmdbClient,
    token: &str,
    db: &Db,
    request: &DrawRequest,
) -> Result<DrawOutcome, String> {
    let format = DrawFormat::from_frontend(&request.format)?;
    let era = Era::from_frontend(&request.era)?;
    const TARGET: usize = 3;

    let expanded_pool: bool;
    let mut selected: Vec<(MediaType, TmdbTitle)> = Vec::new();

    let collect = |media_type: MediaType| {
        let client_ref = client;
        let without = request.without_genres.clone();
        let excluded = db.excluded_ids(media_type).unwrap_or_default();
        async move {
            collect_pool(
                client_ref, token, media_type, era, &without, &excluded, TARGET,
            )
            .await
        }
    };

    match format {
        DrawFormat::MovieOnly => {
            let (mut pool, expanded) = collect(MediaType::Movie).await?;
            expanded_pool = expanded;
            pool.truncate(TARGET);
            selected = pool.into_iter().map(|t| (MediaType::Movie, t)).collect();
        }
        DrawFormat::TvOnly => {
            let (mut pool, expanded) = collect(MediaType::Tv).await?;
            expanded_pool = expanded;
            pool.truncate(TARGET);
            selected = pool.into_iter().map(|t| (MediaType::Tv, t)).collect();
        }
        DrawFormat::Both => {
            let (movies, movie_expanded) = collect(MediaType::Movie).await?;
            let (shows, tv_expanded) = collect(MediaType::Tv).await?;
            expanded_pool = movie_expanded || tv_expanded;

            if !movies.is_empty() && !shows.is_empty() {
                // At least one of each, third picked from the remaining pool.
                selected.push((MediaType::Movie, movies[0].clone()));
                selected.push((MediaType::Tv, shows[0].clone()));
                let mut rest: Vec<(MediaType, TmdbTitle)> = movies[1..]
                    .iter()
                    .map(|t| (MediaType::Movie, t.clone()))
                    .chain(shows[1..].iter().map(|t| (MediaType::Tv, t.clone())))
                    .collect();
                rest.shuffle(&mut rand::thread_rng());
                selected.extend(rest.into_iter().take(TARGET - selected.len()));
            } else {
                let mut rest: Vec<(MediaType, TmdbTitle)> = movies
                    .into_iter()
                    .map(|t| (MediaType::Movie, t))
                    .chain(shows.into_iter().map(|t| (MediaType::Tv, t)))
                    .collect();
                rest.shuffle(&mut rand::thread_rng());
                selected = rest.into_iter().take(TARGET).collect();
            }
        }
    }

    // Enrich with details (best effort) and cache before returning (doc 04).
    let mut titles = Vec::new();
    for (media_type, raw) in &selected {
        let details = client
            .details(token, *media_type, raw.id)
            .await
            .unwrap_or_default();
        let cached = to_cached(*media_type, raw, &details);
        db.upsert_title(&cached)?;
        titles.push(cached);
    }

    Ok(DrawOutcome {
        titles,
        expanded_pool,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tmdb::client::TmdbError;
    use crate::tmdb::query::DiscoverParams;
    use crate::tmdb::types::{DiscoverResponse, TmdbDetails, TmdbTitle};
    use async_trait::async_trait;
    use std::collections::HashMap;

    #[derive(Default)]
    struct FakeClient {
        pages: HashMap<(MediaType, u32, i32), DiscoverResponse>,
        details: HashMap<(MediaType, i64), TmdbDetails>,
    }

    #[async_trait]
    impl TmdbClient for FakeClient {
        async fn validate_token(&self, _token: &str) -> Result<(), TmdbError> {
            Ok(())
        }

        async fn discover(
            &self,
            _token: &str,
            params: &DiscoverParams,
        ) -> Result<DiscoverResponse, TmdbError> {
            self.pages
                .get(&(params.media_type, params.page, params.vote_count_min))
                .cloned()
                .ok_or(TmdbError::Http(404))
        }

        async fn details(
            &self,
            _token: &str,
            media_type: MediaType,
            id: i64,
        ) -> Result<TmdbDetails, TmdbError> {
            Ok(self
                .details
                .get(&(media_type, id))
                .cloned()
                .unwrap_or_default())
        }
    }

    fn title(id: i64) -> TmdbTitle {
        TmdbTitle {
            id,
            title: Some(format!("Fake {id}")),
            name: None,
            release_date: Some("2015-05-01".into()),
            first_air_date: None,
            vote_average: 8.0,
            vote_count: 5000,
            genre_ids: vec![28],
            overview: Some("Fake overview.".into()),
            poster_path: None,
        }
    }

    fn response(ids: &[i64], total_pages: u32) -> DiscoverResponse {
        DiscoverResponse {
            page: 1,
            total_pages,
            total_results: ids.len() as u32,
            results: ids.iter().map(|&id| title(id)).collect(),
        }
    }

    fn request(format: &str) -> DrawRequest {
        DrawRequest {
            format: format.to_string(),
            era: "All".to_string(),
            without_genres: vec![],
        }
    }

    fn open_temp() -> (tempfile::TempDir, Db) {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = Db::open(&dir.path().join("test.db")).expect("db");
        (dir, db)
    }

    #[tokio::test]
    async fn movie_draw_collects_three_and_caches_with_runtime() {
        let (_dir, db) = open_temp();
        let mut fake = FakeClient::default();
        fake.pages
            .insert((MediaType::Movie, 1, 1500), response(&[11, 12, 13], 1));
        fake.details.insert(
            (MediaType::Movie, 11),
            TmdbDetails {
                runtime: Some(148),
                number_of_seasons: None,
            },
        );

        let out = draw_titles(&fake, "tok", &db, &request("movie"))
            .await
            .expect("draw");
        assert_eq!(out.titles.len(), 3);
        assert!(!out.expanded_pool);
        assert_eq!(db.count_titles().unwrap(), 3);
        let eleven = out.titles.iter().find(|t| t.tmdb_id == 11).unwrap();
        assert_eq!(eleven.runtime_or_seasons.as_deref(), Some("148 min"));
        assert_eq!(eleven.runtime_minutes, Some(148));
    }

    #[tokio::test]
    async fn watched_titles_are_never_dealt() {
        let (_dir, db) = open_temp();
        db.record_history(11, MediaType::Movie, "watched").unwrap();
        let mut fake = FakeClient::default();
        fake.pages
            .insert((MediaType::Movie, 1, 1500), response(&[11, 12, 13, 14], 1));

        let out = draw_titles(&fake, "tok", &db, &request("Movies"))
            .await
            .expect("draw");
        let ids: HashSet<i64> = out.titles.iter().map(|t| t.tmdb_id).collect();
        assert_eq!(ids, HashSet::from([12, 13, 14]));
    }

    #[tokio::test]
    async fn fallback_relaxes_vote_floor_once_when_under_three() {
        let (_dir, db) = open_temp();
        let mut fake = FakeClient::default();
        fake.pages
            .insert((MediaType::Movie, 1, 1500), response(&[21], 1));
        fake.pages
            .insert((MediaType::Movie, 1, 750), response(&[21, 22, 23], 1));

        let out = draw_titles(&fake, "tok", &db, &request("movie"))
            .await
            .expect("draw");
        assert_eq!(out.titles.len(), 3);
        assert!(out.expanded_pool);
    }

    #[tokio::test]
    async fn both_format_includes_each_media_with_season_display() {
        let (_dir, db) = open_temp();
        let mut fake = FakeClient::default();
        fake.pages
            .insert((MediaType::Movie, 1, 1500), response(&[31, 32, 33], 1));
        fake.pages
            .insert((MediaType::Tv, 1, 500), response(&[41, 42, 43], 1));
        fake.details.insert(
            (MediaType::Tv, 41),
            TmdbDetails {
                runtime: None,
                number_of_seasons: Some(2),
            },
        );

        let out = draw_titles(&fake, "tok", &db, &request("both"))
            .await
            .expect("draw");
        assert_eq!(out.titles.len(), 3);
        assert!(out.titles.iter().any(|t| t.media_type == MediaType::Movie));
        assert!(out.titles.iter().any(|t| t.media_type == MediaType::Tv));
        if let Some(tv) = out.titles.iter().find(|t| t.tmdb_id == 41) {
            assert_eq!(tv.runtime_or_seasons.as_deref(), Some("2 seasons"));
            assert_eq!(tv.number_of_seasons, Some(2));
        }
    }

    #[test]
    fn format_parsing_rejects_unknown_values() {
        assert_eq!(DrawFormat::from_frontend("both").unwrap(), DrawFormat::Both);
        assert!(DrawFormat::from_frontend("books").is_err());
    }
}
