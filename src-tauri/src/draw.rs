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

/// Movie runtime cap from the top bar (doc 05). Enforced via the
/// details endpoint because `discover` has no runtime parameter (doc 04).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeCap {
    Any,
    /// "Under 2 Hours": movie runtime strictly below 120 minutes.
    Under2Hours,
}

pub const UNDER_2H_MAX_MINUTES: i32 = 120;

impl RuntimeCap {
    pub fn from_frontend(s: Option<&str>) -> Result<Self, String> {
        match s {
            None | Some("any") | Some("Any Length") => Ok(RuntimeCap::Any),
            Some("under2h") | Some("Under 2 Hours") => Ok(RuntimeCap::Under2Hours),
            Some(other) => Err(format!("Unknown runtime cap: {other}")),
        }
    }

    fn allows(self, media_type: MediaType, details: &TmdbDetails) -> bool {
        match (self, media_type) {
            (RuntimeCap::Under2Hours, MediaType::Movie) => {
                matches!(details.runtime, Some(r) if r < UNDER_2H_MAX_MINUTES)
            }
            _ => true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrawRequest {
    pub format: String,
    pub era: String,
    #[serde(default)]
    pub without_genres: Vec<i32>,
    #[serde(default)]
    pub runtime_cap: Option<String>,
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

/// A discover candidate plus its (best-effort) details enrichment.
#[derive(Debug, Clone)]
struct AcceptedTitle {
    title: TmdbTitle,
    details: TmdbDetails,
}

/// Fetch details and apply the runtime cap. Details failure yields
/// default (empty) details: accepted unless the cap needs a known
/// movie runtime, in which case an unknown runtime is rejected.
async fn evaluate_candidate(
    client: &dyn TmdbClient,
    token: &str,
    media_type: MediaType,
    raw: TmdbTitle,
    cap: RuntimeCap,
) -> Option<AcceptedTitle> {
    let details = client
        .details(token, media_type, raw.id)
        .await
        .unwrap_or_default();
    if cap.allows(media_type, &details) {
        Some(AcceptedTitle {
            title: raw,
            details,
        })
    } else {
        None
    }
}

/// Raw candidates gathered per pass (~3 pages of 20) before evaluation —
/// smart page randomization (doc 04) needs a pool to shuffle, otherwise
/// page 1's top hits would win every draw.
const RAW_POOL_TARGET: usize = 60;

/// Gather raw (unevaluated) candidates: page 1 for `total_pages`, then
/// shuffled remaining pages (cap `MAX_PAGES`) until the pool reaches
/// `RAW_POOL_TARGET` or pages run out. Dedupes against `seen` (updated
/// here) and skips history-excluded IDs.
async fn gather_raw_pool(
    client: &dyn TmdbClient,
    token: &str,
    base: &DiscoverParams,
    excluded: &HashSet<i64>,
    seen: &mut HashSet<i64>,
) -> Result<Vec<TmdbTitle>, String> {
    fn add_to_pool(
        pool: &mut Vec<TmdbTitle>,
        results: Vec<TmdbTitle>,
        excluded: &HashSet<i64>,
        seen: &mut HashSet<i64>,
    ) {
        for t in results {
            if !excluded.contains(&t.id) && seen.insert(t.id) {
                pool.push(t);
            }
        }
    }

    let mut pool: Vec<TmdbTitle> = Vec::new();
    let first = client
        .discover(token, &base.clone().with_page(1))
        .await
        .map_err(|e| e.user_message())?;
    let cap = first.total_pages.min(MAX_PAGES);
    add_to_pool(&mut pool, first.results, excluded, seen);

    for page in shuffled_pages(cap) {
        if pool.len() >= RAW_POOL_TARGET {
            break;
        }
        let resp = client
            .discover(token, &base.clone().with_page(page))
            .await
            .map_err(|e| e.user_message())?;
        add_to_pool(&mut pool, resp.results, excluded, seen);
    }
    Ok(pool)
}

/// One collection pass: gather a raw pool, shuffle it, then evaluate
/// candidates (details + runtime cap) in shuffled order until
/// `target` are accepted — so any gathered title can win the draw.
#[allow(clippy::too_many_arguments)]
async fn run_pass(
    client: &dyn TmdbClient,
    token: &str,
    media_type: MediaType,
    base: &DiscoverParams,
    runtime_cap: RuntimeCap,
    excluded: &HashSet<i64>,
    seen: &mut HashSet<i64>,
    accepted: &mut Vec<AcceptedTitle>,
    target: usize,
) -> Result<(), String> {
    let mut pool = gather_raw_pool(client, token, base, excluded, seen).await?;
    pool.shuffle(&mut rand::thread_rng());
    for raw in pool {
        if accepted.len() >= target {
            break;
        }
        if let Some(acc) = evaluate_candidate(client, token, media_type, raw, runtime_cap).await {
            accepted.push(acc);
        }
    }
    Ok(())
}

/// Collect up to `target` distinct eligible titles for one media type.
/// Returns `(accepted, expanded_pool)` — `expanded_pool` is true when
/// the single relaxed fallback pass was needed to reach the target.
#[allow(clippy::too_many_arguments)]
async fn collect_pool(
    client: &dyn TmdbClient,
    token: &str,
    media_type: MediaType,
    era: Era,
    without_genres: &[i32],
    excluded: &HashSet<i64>,
    runtime_cap: RuntimeCap,
    target: usize,
) -> Result<(Vec<AcceptedTitle>, bool), String> {
    let base = DiscoverParams::new(media_type, era, without_genres.to_vec());
    let mut seen: HashSet<i64> = HashSet::new();
    let mut accepted: Vec<AcceptedTitle> = Vec::new();

    run_pass(
        client,
        token,
        media_type,
        &base,
        runtime_cap,
        excluded,
        &mut seen,
        &mut accepted,
        target,
    )
    .await?;

    if accepted.len() >= target {
        return Ok((accepted, false));
    }

    // Single silent fallback pass: halve the vote-count floor (doc 04).
    // Runtime-rejected titles stay in `seen` (their runtime won't change).
    run_pass(
        client,
        token,
        media_type,
        &base.relaxed(),
        runtime_cap,
        excluded,
        &mut seen,
        &mut accepted,
        target,
    )
    .await?;

    Ok((accepted, true))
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
    let runtime_cap = RuntimeCap::from_frontend(request.runtime_cap.as_deref())?;
    const TARGET: usize = 3;

    let expanded_pool: bool;
    let mut selected: Vec<(MediaType, AcceptedTitle)> = Vec::new();

    let collect = |media_type: MediaType| {
        let client_ref = client;
        let without = request.without_genres.clone();
        let excluded = db.excluded_ids(media_type).unwrap_or_default();
        async move {
            collect_pool(
                client_ref,
                token,
                media_type,
                era,
                &without,
                &excluded,
                runtime_cap,
                TARGET,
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
                let mut rest: Vec<(MediaType, AcceptedTitle)> = movies[1..]
                    .iter()
                    .map(|t| (MediaType::Movie, t.clone()))
                    .chain(shows[1..].iter().map(|t| (MediaType::Tv, t.clone())))
                    .collect();
                rest.shuffle(&mut rand::thread_rng());
                selected.extend(rest.into_iter().take(TARGET - selected.len()));
            } else {
                let mut rest: Vec<(MediaType, AcceptedTitle)> = movies
                    .into_iter()
                    .map(|t| (MediaType::Movie, t))
                    .chain(shows.into_iter().map(|t| (MediaType::Tv, t)))
                    .collect();
                rest.shuffle(&mut rand::thread_rng());
                selected = rest.into_iter().take(TARGET).collect();
            }
        }
    }

    // Details were fetched during collection; cache before returning (doc 04).
    let mut titles = Vec::new();
    for (media_type, accepted) in &selected {
        let cached = to_cached(*media_type, &accepted.title, &accepted.details);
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

        async fn watch_providers(
            &self,
            _token: &str,
            _media_type: MediaType,
            _id: i64,
        ) -> Result<Vec<String>, TmdbError> {
            Ok(vec![])
        }

        async fn trailer_url(
            &self,
            _token: &str,
            _media_type: MediaType,
            _id: i64,
        ) -> Result<Option<String>, TmdbError> {
            Ok(None)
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
            runtime_cap: Some("any".to_string()),
        }
    }

    fn request_with_runtime(format: &str, runtime_cap: &str) -> DrawRequest {
        DrawRequest {
            runtime_cap: Some(runtime_cap.to_string()),
            ..request(format)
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
                ..Default::default()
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
                ..Default::default()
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

    #[tokio::test]
    async fn under_2h_cap_rejects_long_and_unknown_runtimes() {
        let (_dir, db) = open_temp();
        let mut fake = FakeClient::default();
        fake.pages.insert(
            (MediaType::Movie, 1, 1500),
            response(&[51, 52, 53, 54, 55, 56], 1),
        );
        let mut runtime = |id: i64, mins: Option<i32>| {
            fake.details.insert(
                (MediaType::Movie, id),
                TmdbDetails {
                    runtime: mins,
                    number_of_seasons: None,
                    ..Default::default()
                },
            );
        };
        runtime(51, Some(150)); // too long
        runtime(52, None); // unknown under cap -> rejected
        runtime(53, Some(90));
        runtime(54, Some(119));
        runtime(55, Some(120)); // not < 120
        runtime(56, Some(100));

        let out = draw_titles(&fake, "tok", &db, &request_with_runtime("movie", "under2h"))
            .await
            .expect("draw");
        let ids: HashSet<i64> = out.titles.iter().map(|t| t.tmdb_id).collect();
        assert_eq!(ids, HashSet::from([53, 54, 56]));
        assert!(!out.expanded_pool);
        assert_eq!(db.count_titles().unwrap(), 3, "only accepted titles cached");
    }

    #[tokio::test]
    async fn runtime_cap_does_not_filter_tv() {
        let (_dir, db) = open_temp();
        let mut fake = FakeClient::default();
        fake.pages
            .insert((MediaType::Tv, 1, 500), response(&[61, 62, 63], 1));
        // No details at all: TV accepted regardless of the (inapplicable) cap.
        let out = draw_titles(&fake, "tok", &db, &request_with_runtime("tv", "under2h"))
            .await
            .expect("draw");
        assert_eq!(out.titles.len(), 3);
    }

    #[tokio::test]
    async fn unknown_runtime_cap_is_rejected() {
        let (_dir, db) = open_temp();
        let fake = FakeClient::default();
        let err = draw_titles(&fake, "tok", &db, &request_with_runtime("movie", "bogus"))
            .await
            .unwrap_err();
        assert!(err.contains("Unknown runtime cap"), "got: {err}");
    }

    #[tokio::test]
    async fn draw_gathers_candidates_across_random_pages() {
        let (_dir, db) = open_temp();
        let mut fake = FakeClient::default();
        fake.pages
            .insert((MediaType::Movie, 1, 1500), response(&[71], 3));
        fake.pages
            .insert((MediaType::Movie, 2, 1500), response(&[72], 3));
        fake.pages
            .insert((MediaType::Movie, 3, 1500), response(&[73], 3));

        let out = draw_titles(&fake, "tok", &db, &request("movie"))
            .await
            .expect("draw");
        let ids: HashSet<i64> = out.titles.iter().map(|t| t.tmdb_id).collect();
        assert_eq!(ids, HashSet::from([71, 72, 73]));
        assert!(!out.expanded_pool);
    }

    #[test]
    fn format_parsing_rejects_unknown_values() {
        assert_eq!(DrawFormat::from_frontend("both").unwrap(), DrawFormat::Both);
        assert!(DrawFormat::from_frontend("books").is_err());
    }
}
