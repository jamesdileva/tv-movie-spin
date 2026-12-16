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

/// Optional wildcard modifier played at Step 2 (doc 05). At most one
/// per draw; format-compatibility is enforced by the frontend deal,
/// and the values are re-validated here at the command boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modifier {
    CriticsDarling,
    EasyBinge,
    TightPacing,
    CrowdPleaser,
}

pub const CRITICS_MIN_RATING: f64 = 8.0;
pub const CROWD_PLEASER_MIN_VOTES: i32 = 5000;
pub const TIGHT_PACING_MAX_MINUTES: i32 = 115;
pub const EASY_BINGE_MAX_SEASONS: i32 = 3;

impl Modifier {
    pub fn from_frontend(s: Option<&str>) -> Result<Option<Self>, String> {
        match s {
            None => Ok(None),
            Some("critics-darling") => Ok(Some(Modifier::CriticsDarling)),
            Some("easy-binge") => Ok(Some(Modifier::EasyBinge)),
            Some("tight-pacing") => Ok(Some(Modifier::TightPacing)),
            Some("crowd-pleaser") => Ok(Some(Modifier::CrowdPleaser)),
            Some(other) => Err(format!("Unknown wildcard modifier: {other}")),
        }
    }

    /// Floor-style modifiers reshape the discover params. The fallback
    /// relaxation (halving the vote floor) still applies on top, and
    /// the quality floor is never relaxed (doc 04).
    fn apply_to_params(self, mut params: DiscoverParams) -> DiscoverParams {
        match self {
            Modifier::CriticsDarling => params.vote_average_min = CRITICS_MIN_RATING,
            Modifier::CrowdPleaser => params.vote_count_min = CROWD_PLEASER_MIN_VOTES,
            Modifier::EasyBinge | Modifier::TightPacing => {}
        }
        params
    }

    /// Detail-checked modifiers (seasons / runtime caps).
    fn allows(self, media_type: MediaType, details: &TmdbDetails) -> bool {
        match (self, media_type) {
            (Modifier::TightPacing, MediaType::Movie) => {
                matches!(details.runtime, Some(r) if r <= TIGHT_PACING_MAX_MINUTES)
            }
            (Modifier::EasyBinge, MediaType::Tv) => {
                matches!(details.number_of_seasons, Some(s) if (1..=EASY_BINGE_MAX_SEASONS).contains(&s))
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
    #[serde(default)]
    pub modifier: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrawOutcome {
    pub titles: Vec<CachedTitle>,
    pub expanded_pool: bool,
    /// True when any pool fell back to the local SQLite cache because
    /// TMDB was unreachable (Sprint 7 offline mode).
    pub from_cache: bool,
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

/// Fetch details and apply the runtime cap + detail-checked modifier.
/// Details failure yields default (empty) details: accepted unless a
/// cap/modifier needs a known value, in which case it is rejected.
async fn evaluate_candidate(
    client: &dyn TmdbClient,
    token: &str,
    media_type: MediaType,
    raw: TmdbTitle,
    cap: RuntimeCap,
    modifier: Option<Modifier>,
) -> Option<AcceptedTitle> {
    let details = client
        .details(token, media_type, raw.id)
        .await
        .unwrap_or_default();
    let modifier_ok = modifier
        .map(|m| m.allows(media_type, &details))
        .unwrap_or(true);
    if cap.allows(media_type, &details) && modifier_ok {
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
) -> Result<Vec<TmdbTitle>, crate::tmdb::TmdbError> {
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
    let first = client.discover(token, &base.clone().with_page(1)).await?;
    let cap = first.total_pages.min(MAX_PAGES);
    add_to_pool(&mut pool, first.results, excluded, seen);

    for page in shuffled_pages(cap) {
        if pool.len() >= RAW_POOL_TARGET {
            break;
        }
        let resp = client
            .discover(token, &base.clone().with_page(page))
            .await?;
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
    modifier: Option<Modifier>,
    excluded: &HashSet<i64>,
    seen: &mut HashSet<i64>,
    accepted: &mut Vec<AcceptedTitle>,
    target: usize,
) -> Result<(), crate::tmdb::TmdbError> {
    let mut pool = gather_raw_pool(client, token, base, excluded, seen).await?;
    pool.shuffle(&mut rand::thread_rng());
    for raw in pool {
        if accepted.len() >= target {
            break;
        }
        if let Some(acc) =
            evaluate_candidate(client, token, media_type, raw, runtime_cap, modifier).await
        {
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
    modifier: Option<Modifier>,
    target: usize,
) -> Result<(Vec<AcceptedTitle>, bool), crate::tmdb::TmdbError> {
    let base = DiscoverParams::new(media_type, era, without_genres.to_vec());
    let base = match modifier {
        Some(m) => m.apply_to_params(base),
        None => base,
    };
    let mut seen: HashSet<i64> = HashSet::new();
    let mut accepted: Vec<AcceptedTitle> = Vec::new();

    run_pass(
        client,
        token,
        media_type,
        &base,
        runtime_cap,
        modifier,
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
    // Runtime/season-rejected titles stay in `seen` (details won't change).
    run_pass(
        client,
        token,
        media_type,
        &base.relaxed(),
        runtime_cap,
        modifier,
        excluded,
        &mut seen,
        &mut accepted,
        target,
    )
    .await?;

    Ok((accepted, true))
}

fn year_in_era(era: Era, year: Option<i32>) -> bool {
    let (gte, lte) = era.date_range();
    let lo = gte
        .and_then(|d| d.split('-').next())
        .and_then(|y| y.parse::<i32>().ok());
    let hi = lte
        .and_then(|d| d.split('-').next())
        .and_then(|y| y.parse::<i32>().ok());
    if lo.is_none() && hi.is_none() {
        return true;
    }
    match year {
        Some(y) => lo.is_none_or(|min| y >= min) && hi.is_none_or(|max| y <= max),
        None => false,
    }
}

/// Offline fallback pool from the local cache (Sprint 7): same gates
/// as the network draw (floors incl. modifier, quality never relaxed,
/// era, banished genres, runtime/season caps, history exclusion),
/// shuffled, with the single vote-floor-halving relaxation pass.
/// Returns `(accepted, expanded_pool)`.
#[allow(clippy::too_many_arguments)]
fn cached_pool(
    db: &Db,
    media_type: MediaType,
    era: Era,
    without_genres: &[i32],
    excluded: &HashSet<i64>,
    runtime_cap: RuntimeCap,
    modifier: Option<Modifier>,
    target: usize,
) -> (Vec<AcceptedTitle>, bool) {
    let base = DiscoverParams::new(media_type, era, without_genres.to_vec());
    let base = match modifier {
        Some(m) => m.apply_to_params(base),
        None => base,
    };
    let all = db.list_titles_by_media(media_type).unwrap_or_default();

    let accept = |c: &CachedTitle, vote_floor: i32, details: &TmdbDetails| -> bool {
        c.vote_count >= i64::from(vote_floor)
            && c.vote_average >= base.vote_average_min
            && year_in_era(era, c.release_year)
            && !c.genre_ids.iter().any(|g| without_genres.contains(g))
            && runtime_cap.allows(media_type, details)
            && modifier
                .map(|m| m.allows(media_type, details))
                .unwrap_or(true)
    };

    let to_accepted = |c: &CachedTitle, details: TmdbDetails| AcceptedTitle {
        title: TmdbTitle {
            id: c.tmdb_id,
            title: Some(c.title.clone()),
            name: None,
            release_date: c.release_year.map(|y| format!("{y}-01-01")),
            first_air_date: None,
            vote_average: c.vote_average,
            vote_count: c.vote_count,
            genre_ids: c.genre_ids.clone(),
            overview: c.overview.clone(),
            poster_path: c.poster_path.clone(),
        },
        details,
    };

    let mut accepted: Vec<AcceptedTitle> = Vec::new();
    let mut expanded = false;
    for vote_floor in [base.vote_count_min, base.vote_count_min / 2] {
        if accepted.len() >= target {
            break;
        }
        if vote_floor != base.vote_count_min {
            expanded = true;
        }
        let mut candidates: Vec<(CachedTitle, TmdbDetails)> = all
            .iter()
            .filter(|c| !excluded.contains(&c.tmdb_id))
            .filter(|c| !accepted.iter().any(|a| a.title.id == c.tmdb_id))
            .map(|c| {
                let details = TmdbDetails {
                    runtime: c.runtime_minutes,
                    number_of_seasons: c.number_of_seasons,
                    ..Default::default()
                };
                (c.clone(), details)
            })
            .filter(|(c, d)| accept(c, vote_floor, d))
            .collect();
        candidates.shuffle(&mut rand::thread_rng());
        for (c, d) in candidates {
            if accepted.len() >= target {
                break;
            }
            accepted.push(to_accepted(&c, d));
        }
    }
    (accepted, expanded)
}

/// Network-first pool collection with per-pool offline cache fallback:
/// only transport failures (`TmdbError::Network`) fall back; auth /
/// rate-limit / HTTP errors surface to the user as before.
#[allow(clippy::too_many_arguments)]
async fn collect_or_cache(
    client: &dyn TmdbClient,
    token: &str,
    db: &Db,
    media_type: MediaType,
    era: Era,
    without_genres: &[i32],
    runtime_cap: RuntimeCap,
    modifier: Option<Modifier>,
    target: usize,
) -> Result<(Vec<AcceptedTitle>, bool, bool), String> {
    let excluded = db.excluded_ids(media_type).unwrap_or_default();
    match collect_pool(
        client,
        token,
        media_type,
        era,
        without_genres,
        &excluded,
        runtime_cap,
        modifier,
        target,
    )
    .await
    {
        Ok((pool, expanded)) => Ok((pool, expanded, false)),
        Err(crate::tmdb::TmdbError::Network(_)) => {
            let (pool, expanded) = cached_pool(
                db,
                media_type,
                era,
                without_genres,
                &excluded,
                runtime_cap,
                modifier,
                target,
            );
            Ok((pool, expanded, true))
        }
        Err(e) => Err(e.user_message()),
    }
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
    let modifier = Modifier::from_frontend(request.modifier.as_deref())?;
    const TARGET: usize = 3;

    let expanded_pool: bool;
    let from_cache: bool;
    let mut selected: Vec<(MediaType, AcceptedTitle)> = Vec::new();

    let collect = |media_type: MediaType| {
        let client_ref = client;
        let without = request.without_genres.clone();
        async move {
            collect_or_cache(
                client_ref,
                token,
                db,
                media_type,
                era,
                &without,
                runtime_cap,
                modifier,
                TARGET,
            )
            .await
        }
    };

    match format {
        DrawFormat::MovieOnly => {
            let (mut pool, expanded, cached) = collect(MediaType::Movie).await?;
            expanded_pool = expanded;
            from_cache = cached;
            pool.truncate(TARGET);
            selected = pool.into_iter().map(|t| (MediaType::Movie, t)).collect();
        }
        DrawFormat::TvOnly => {
            let (mut pool, expanded, cached) = collect(MediaType::Tv).await?;
            expanded_pool = expanded;
            from_cache = cached;
            pool.truncate(TARGET);
            selected = pool.into_iter().map(|t| (MediaType::Tv, t)).collect();
        }
        DrawFormat::Both => {
            let (movies, movie_expanded, movie_cached) = collect(MediaType::Movie).await?;
            let (shows, tv_expanded, tv_cached) = collect(MediaType::Tv).await?;
            expanded_pool = movie_expanded || tv_expanded;
            from_cache = movie_cached || tv_cached;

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
        from_cache,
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
        fail_network: bool,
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
            if self.fail_network {
                return Err(TmdbError::Network("offline (test)".into()));
            }
            // Faithfully apply the param floors like TMDB would, so
            // modifier tests exercise real filtering, not just keys.
            let mut resp = self
                .pages
                .get(&(params.media_type, params.page, params.vote_count_min))
                .cloned()
                .ok_or(TmdbError::Http(404))?;
            resp.results.retain(|t| {
                t.vote_average >= params.vote_average_min
                    && t.vote_count >= i64::from(params.vote_count_min)
            });
            Ok(resp)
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
        title_full(id, 8.0, 5000)
    }

    fn title_full(id: i64, vote_average: f64, vote_count: i64) -> TmdbTitle {
        TmdbTitle {
            id,
            title: Some(format!("Fake {id}")),
            name: None,
            release_date: Some("2015-05-01".into()),
            first_air_date: None,
            vote_average,
            vote_count,
            genre_ids: vec![28],
            overview: Some("Fake overview.".into()),
            poster_path: None,
        }
    }

    fn response_full(items: &[(i64, f64, i64)], total_pages: u32) -> DiscoverResponse {
        DiscoverResponse {
            page: 1,
            total_pages,
            total_results: items.len() as u32,
            results: items
                .iter()
                .map(|&(id, rating, votes)| title_full(id, rating, votes))
                .collect(),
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
            modifier: None,
        }
    }

    fn request_with_runtime(format: &str, runtime_cap: &str) -> DrawRequest {
        DrawRequest {
            runtime_cap: Some(runtime_cap.to_string()),
            ..request(format)
        }
    }

    fn request_with_modifier(format: &str, modifier: &str) -> DrawRequest {
        DrawRequest {
            modifier: Some(modifier.to_string()),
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
    fn modifier_params_raise_the_right_floors() {
        use crate::tmdb::query::DiscoverParams;
        let base = DiscoverParams::new(MediaType::Movie, Era::All, vec![]);
        let critics = Modifier::CriticsDarling.apply_to_params(base.clone());
        assert_eq!(critics.vote_average_min, 8.0);
        assert_eq!(critics.vote_count_min, 1500);
        // Relaxation halves votes only, never the critics quality floor.
        assert_eq!(critics.relaxed().vote_average_min, 8.0);

        let crowd = Modifier::CrowdPleaser.apply_to_params(base);
        assert_eq!(crowd.vote_count_min, 5000);
        assert_eq!(crowd.relaxed().vote_count_min, 2500);

        assert_eq!(
            Modifier::from_frontend(Some("easy-binge")).unwrap(),
            Some(Modifier::EasyBinge)
        );
        assert_eq!(Modifier::from_frontend(None).unwrap(), None);
        assert!(Modifier::from_frontend(Some("nope")).is_err());
    }

    #[tokio::test]
    async fn critics_darling_only_deals_8_plus() {
        let (_dir, db) = open_temp();
        let mut fake = FakeClient::default();
        let page = response_full(
            &[
                (81, 7.5, 5000),
                (82, 8.2, 5000),
                (83, 8.6, 5000),
                (84, 7.9, 5000),
            ],
            1,
        );
        fake.pages.insert((MediaType::Movie, 1, 1500), page.clone());
        fake.pages.insert((MediaType::Movie, 1, 750), page);

        let out = draw_titles(
            &fake,
            "tok",
            &db,
            &request_with_modifier("movie", "critics-darling"),
        )
        .await
        .expect("draw");
        assert!(out.titles.iter().all(|t| t.vote_average >= 8.0));
        let ids: HashSet<i64> = out.titles.iter().map(|t| t.tmdb_id).collect();
        assert_eq!(ids, HashSet::from([82, 83]));
        assert!(out.expanded_pool, "under 3 at 8.0+ must trigger fallback");
    }

    #[tokio::test]
    async fn crowd_pleaser_only_deals_5000_plus_votes() {
        let (_dir, db) = open_temp();
        let mut fake = FakeClient::default();
        fake.pages.insert(
            (MediaType::Movie, 1, 5000),
            response_full(
                &[
                    (91, 8.0, 6000),
                    (92, 8.0, 5200),
                    (93, 8.0, 4999),
                    (94, 8.0, 8000),
                ],
                1,
            ),
        );

        let out = draw_titles(
            &fake,
            "tok",
            &db,
            &request_with_modifier("movie", "crowd-pleaser"),
        )
        .await
        .expect("draw");
        let ids: HashSet<i64> = out.titles.iter().map(|t| t.tmdb_id).collect();
        assert_eq!(ids, HashSet::from([91, 92, 94]));
        assert!(!out.expanded_pool);
    }

    #[tokio::test]
    async fn easy_binge_only_deals_short_tv() {
        let (_dir, db) = open_temp();
        let mut fake = FakeClient::default();
        fake.pages.insert(
            (MediaType::Tv, 1, 500),
            response(&[101, 102, 103, 104, 105], 1),
        );
        for (id, seasons) in [(101, 2), (102, 5), (103, 1), (104, 12), (105, 3)] {
            fake.details.insert(
                (MediaType::Tv, id),
                TmdbDetails {
                    number_of_seasons: Some(seasons),
                    ..Default::default()
                },
            );
        }

        let out = draw_titles(
            &fake,
            "tok",
            &db,
            &request_with_modifier("tv", "easy-binge"),
        )
        .await
        .expect("draw");
        let ids: HashSet<i64> = out.titles.iter().map(|t| t.tmdb_id).collect();
        assert_eq!(ids, HashSet::from([101, 103, 105]));
        assert!(
            out.titles
                .iter()
                .all(|t| t.number_of_seasons.is_some_and(|s| (1..=3).contains(&s)))
        );
    }

    #[tokio::test]
    async fn tight_pacing_caps_movies_at_115_inclusive() {
        let (_dir, db) = open_temp();
        let mut fake = FakeClient::default();
        fake.pages.insert(
            (MediaType::Movie, 1, 1500),
            response(&[111, 112, 113, 114, 115], 1),
        );
        for (id, mins) in [(111, 100), (112, 116), (113, 115), (114, 130), (115, 90)] {
            fake.details.insert(
                (MediaType::Movie, id),
                TmdbDetails {
                    runtime: Some(mins),
                    ..Default::default()
                },
            );
        }

        let out = draw_titles(
            &fake,
            "tok",
            &db,
            &request_with_modifier("movie", "tight-pacing"),
        )
        .await
        .expect("draw");
        let ids: HashSet<i64> = out.titles.iter().map(|t| t.tmdb_id).collect();
        assert_eq!(ids, HashSet::from([111, 113, 115]));
        assert!(
            out.titles
                .iter()
                .all(|t| t.runtime_minutes.is_some_and(|r| r <= 115))
        );
    }

    #[tokio::test]
    async fn unknown_modifier_is_rejected() {
        let (_dir, db) = open_temp();
        let fake = FakeClient::default();
        let err = draw_titles(&fake, "tok", &db, &request_with_modifier("movie", "bogus"))
            .await
            .unwrap_err();
        assert!(err.contains("Unknown wildcard modifier"), "got: {err}");
    }

    fn cached_movie(
        id: i64,
        year: i32,
        votes: i64,
        rating: f64,
        genres: Vec<i32>,
        runtime: i32,
    ) -> CachedTitle {
        CachedTitle {
            tmdb_id: id,
            media_type: MediaType::Movie,
            title: format!("Cached {id}"),
            release_year: Some(year),
            vote_average: rating,
            vote_count: votes,
            runtime_or_seasons: Some(format!("{runtime} min")),
            runtime_minutes: Some(runtime),
            number_of_seasons: None,
            genre_ids: genres,
            overview: Some("Cached overview.".into()),
            poster_path: None,
            us_providers: vec![],
            cached_at: None,
        }
    }

    #[tokio::test]
    async fn offline_draw_falls_back_to_cache_with_all_filters() {
        let (_dir, db) = open_temp();
        let fake = FakeClient {
            fail_network: true,
            ..Default::default()
        };
        db.upsert_title(&cached_movie(201, 2015, 5000, 8.0, vec![28], 100))
            .unwrap();
        db.upsert_title(&cached_movie(202, 2010, 4000, 7.5, vec![35], 180))
            .unwrap();
        db.upsert_title(&cached_movie(203, 1995, 6000, 8.5, vec![18], 110))
            .unwrap();
        db.upsert_title(&cached_movie(204, 2015, 4500, 7.6, vec![10749], 95))
            .unwrap();

        // 2010s + under-2h + romance banished: only 201 survives.
        let req = DrawRequest {
            format: "movie".into(),
            era: "2010s".into(),
            without_genres: vec![10749],
            runtime_cap: Some("under2h".into()),
            modifier: None,
        };
        let out = draw_titles(&fake, "tok", &db, &req)
            .await
            .expect("offline draw");
        assert!(out.from_cache);
        let ids: HashSet<i64> = out.titles.iter().map(|t| t.tmdb_id).collect();
        assert_eq!(ids, HashSet::from([201]));

        // Unfiltered offline draw serves 3 from cache.
        let out2 = draw_titles(&fake, "tok", &db, &request("movie"))
            .await
            .expect("offline draw all");
        assert!(out2.from_cache);
        assert_eq!(out2.titles.len(), 3);
        assert!(out2.titles.iter().all(|t| t.tmdb_id >= 201));
    }

    #[tokio::test]
    async fn full_loop_mocked_draw_reveal_watched_redraw_excludes() {
        let (dir, db) = open_temp();
        let mut fake = FakeClient::default();
        fake.pages.insert(
            (MediaType::Movie, 1, 1500),
            response(&[301, 302, 303, 304], 1),
        );
        for id in [301, 302, 303, 304] {
            fake.details.insert(
                (MediaType::Movie, id),
                TmdbDetails {
                    runtime: Some(100),
                    ..Default::default()
                },
            );
        }

        let first = draw_titles(&fake, "tok", &db, &request("movie"))
            .await
            .expect("first draw");
        assert!(!first.from_cache);
        let picked = first.titles[0].clone();

        let reveal = crate::reveal::reveal_title(
            &fake,
            "tok",
            &db,
            dir.path(),
            MediaType::Movie,
            picked.tmdb_id,
        )
        .await
        .expect("reveal mocked");
        assert_eq!(reveal.title, picked.title);

        db.record_history(picked.tmdb_id, MediaType::Movie, "watched")
            .unwrap();
        let second = draw_titles(&fake, "tok", &db, &request("movie"))
            .await
            .expect("second draw");
        assert_eq!(second.titles.len(), 3);
        assert!(
            second.titles.iter().all(|t| t.tmdb_id != picked.tmdb_id),
            "watched title must never re-deal"
        );
    }

    #[test]
    fn format_parsing_rejects_unknown_values() {
        assert_eq!(DrawFormat::from_frontend("both").unwrap(), DrawFormat::Both);
        assert!(DrawFormat::from_frontend("books").is_err());
    }
}
