//! TMDB API response types + shared enums (doc 04).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaType {
    Movie,
    Tv,
}

impl MediaType {
    /// TMDB path segment: `/movie` or `/tv`.
    pub fn path_segment(self) -> &'static str {
        match self {
            MediaType::Movie => "movie",
            MediaType::Tv => "tv",
        }
    }

    /// Storage string used in SQLite (`'movie'` | `'tv'`).
    pub fn as_str(self) -> &'static str {
        match self {
            MediaType::Movie => "movie",
            MediaType::Tv => "tv",
        }
    }

    pub fn from_storage(s: &str) -> Option<Self> {
        match s {
            "movie" => Some(MediaType::Movie),
            "tv" => Some(MediaType::Tv),
            _ => None,
        }
    }
}

/// Release-era filter (top bar). `Pre2000` = "90s & Older".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Era {
    All,
    #[serde(rename = "2020s")]
    Y2020s,
    #[serde(rename = "2010s")]
    Y2010s,
    #[serde(rename = "2000s")]
    Y2000s,
    #[serde(rename = "pre2000")]
    Pre2000,
}

impl Era {
    /// Inclusive `(gte, lte)` ISO dates; `None` bound = unbounded.
    pub fn date_range(self) -> (Option<&'static str>, Option<&'static str>) {
        match self {
            Era::All => (None, None),
            Era::Y2020s => (Some("2020-01-01"), Some("2029-12-31")),
            Era::Y2010s => (Some("2010-01-01"), Some("2019-12-31")),
            Era::Y2000s => (Some("2000-01-01"), Some("2009-12-31")),
            Era::Pre2000 => (None, Some("1999-12-31")),
        }
    }

    pub fn from_frontend(s: &str) -> Result<Self, String> {
        match s {
            "All" => Ok(Era::All),
            "2020s" => Ok(Era::Y2020s),
            "2010s" => Ok(Era::Y2010s),
            "2000s" => Ok(Era::Y2000s),
            "90s & Older" | "pre2000" => Ok(Era::Pre2000),
            other => Err(format!("Unknown era filter: {other}")),
        }
    }
}

/// One title from a TMDB `discover` response. Movies use `title` /
/// `release_date`; TV uses `name` / `first_air_date`.
#[derive(Debug, Clone, Deserialize)]
pub struct TmdbTitle {
    pub id: i64,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub release_date: Option<String>,
    #[serde(default)]
    pub first_air_date: Option<String>,
    #[serde(default)]
    pub vote_average: f64,
    #[serde(default)]
    pub vote_count: i64,
    #[serde(default)]
    pub genre_ids: Vec<i32>,
    #[serde(default)]
    pub overview: Option<String>,
    #[serde(default)]
    pub poster_path: Option<String>,
}

impl TmdbTitle {
    pub fn display_title(&self) -> String {
        self.title
            .clone()
            .or_else(|| self.name.clone())
            .unwrap_or_else(|| "Untitled".to_string())
    }

    pub fn release_year(&self) -> Option<i32> {
        let date = self
            .release_date
            .as_deref()
            .or(self.first_air_date.as_deref())?;
        date.split('-').next()?.parse::<i32>().ok()
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct DiscoverResponse {
    #[serde(default)]
    pub page: u32,
    #[serde(default)]
    pub total_pages: u32,
    #[serde(default)]
    pub total_results: u32,
    #[serde(default)]
    pub results: Vec<TmdbTitle>,
}

/// Subset of `/movie/{id}` / `/tv/{id}` details: runtime/seasons for
/// the draw (Sprint 2+) plus the identity fields the Sprint 5 reveal
/// needs when a title is not already in the local cache.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TmdbDetails {
    #[serde(default)]
    pub id: Option<i64>,
    #[serde(default)]
    pub runtime: Option<i32>,
    #[serde(default)]
    pub number_of_seasons: Option<i32>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub release_date: Option<String>,
    #[serde(default)]
    pub first_air_date: Option<String>,
    #[serde(default)]
    pub vote_average: Option<f64>,
    #[serde(default)]
    pub vote_count: Option<i64>,
    #[serde(default)]
    pub genre_ids: Vec<i32>,
    #[serde(default)]
    pub overview: Option<String>,
    #[serde(default)]
    pub poster_path: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_type_storage_roundtrip() {
        assert_eq!(MediaType::from_storage("movie"), Some(MediaType::Movie));
        assert_eq!(MediaType::from_storage("tv"), Some(MediaType::Tv));
        assert_eq!(MediaType::from_storage("book"), None);
        assert_eq!(MediaType::Movie.path_segment(), "movie");
        assert_eq!(MediaType::Tv.path_segment(), "tv");
    }

    #[test]
    fn era_ranges_are_inclusive_decades() {
        assert_eq!(Era::All.date_range(), (None, None));
        assert_eq!(
            Era::Y2010s.date_range(),
            (Some("2010-01-01"), Some("2019-12-31"))
        );
        assert_eq!(Era::Pre2000.date_range(), (None, Some("1999-12-31")));
        assert_eq!(Era::from_frontend("90s & Older").unwrap(), Era::Pre2000);
        assert!(Era::from_frontend("1800s").is_err());
    }

    #[test]
    fn movie_fixture_parses_with_title_aliases() {
        let raw = include_str!("../../../fixtures/tmdb/discover_movie_page.json");
        let resp: DiscoverResponse = serde_json::from_str(raw).expect("parse movie fixture");
        assert_eq!(resp.total_pages, 500);
        let first = &resp.results[0];
        assert_eq!(first.display_title(), "Inception");
        assert_eq!(first.release_year(), Some(2010));
        assert_eq!(first.genre_ids, vec![28, 878, 12]);
    }

    #[test]
    fn tv_fixture_parses_with_name_aliases() {
        let raw = include_str!("../../../fixtures/tmdb/discover_tv_page.json");
        let resp: DiscoverResponse = serde_json::from_str(raw).expect("parse tv fixture");
        let first = &resp.results[0];
        assert_eq!(first.display_title(), "Severance");
        assert_eq!(first.release_year(), Some(2022));
        // Drama (18) coexists with Mystery (9648) — see doc 05.
        assert!(first.genre_ids.contains(&18));
    }
}
