//! `discover` query builder with the hard curation gates (doc 04).
//!
//! Every query carries the non-negotiable gates: US origin, English
//! original language, per-media vote-count floor, and the quality floor.
//! User filters (era, banished genres) layer on top; the one documented
//! relaxation (fallback pass) only halves the vote-count floor.

use super::types::{Era, MediaType};

pub const MOVIE_VOTE_FLOOR: i32 = 1500;
pub const TV_VOTE_FLOOR: i32 = 500;
pub const QUALITY_FLOOR: f64 = 7.0;
/// Smart page randomization never goes deeper than this (doc 04).
pub const MAX_PAGES: u32 = 20;

#[derive(Debug, Clone, PartialEq)]
pub struct DiscoverParams {
    pub media_type: MediaType,
    pub era: Era,
    pub without_genres: Vec<i32>,
    pub vote_count_min: i32,
    pub vote_average_min: f64,
    pub page: u32,
}

impl DiscoverParams {
    pub fn new(media_type: MediaType, era: Era, without_genres: Vec<i32>) -> Self {
        Self {
            vote_count_min: default_vote_floor(media_type),
            vote_average_min: QUALITY_FLOOR,
            media_type,
            era,
            without_genres,
            page: 1,
        }
    }

    pub fn with_page(mut self, page: u32) -> Self {
        self.page = page;
        self
    }

    /// Fallback pass (doc 04): halve the vote-count floor. Nothing else relaxes.
    pub fn relaxed(&self) -> Self {
        let mut p = self.clone();
        p.vote_count_min = (p.vote_count_min / 2).max(1);
        p
    }

    /// Ordered query parameters for `GET /discover/{movie|tv}`.
    /// Deterministic order so tests can assert the exact gate set.
    pub fn to_query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs: Vec<(String, String)> = vec![
            ("with_origin_country".into(), "US".into()),
            ("with_original_language".into(), "en".into()),
            ("vote_count.gte".into(), self.vote_count_min.to_string()),
            (
                "vote_average.gte".into(),
                format!("{:.1}", self.vote_average_min),
            ),
            ("sort_by".into(), "popularity.desc".into()),
            ("page".into(), self.page.to_string()),
        ];

        let date_param = match self.media_type {
            MediaType::Movie => "primary_release_date",
            MediaType::Tv => "first_air_date",
        };
        let (gte, lte) = self.era.date_range();
        if let Some(gte) = gte {
            pairs.push((format!("{date_param}.gte"), gte.to_string()));
        }
        if let Some(lte) = lte {
            pairs.push((format!("{date_param}.lte"), lte.to_string()));
        }

        if !self.without_genres.is_empty() {
            let joined = self
                .without_genres
                .iter()
                .map(|g| g.to_string())
                .collect::<Vec<_>>()
                .join(",");
            pairs.push(("without_genres".into(), joined));
        }

        pairs
    }

    pub fn discover_path(&self) -> String {
        format!("/discover/{}", self.media_type.path_segment())
    }
}

pub fn default_vote_floor(media_type: MediaType) -> i32 {
    match media_type {
        MediaType::Movie => MOVIE_VOTE_FLOOR,
        MediaType::Tv => TV_VOTE_FLOOR,
    }
}

#[cfg(test)]
fn pair<'a>(pairs: &'a [(String, String)], key: &str) -> Option<&'a str> {
    pairs
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn movie_query_carries_all_gates() {
        let q = DiscoverParams::new(MediaType::Movie, Era::Y2010s, vec![10749, 18])
            .with_page(7)
            .to_query_pairs();
        assert_eq!(pair(&q, "with_origin_country"), Some("US"));
        assert_eq!(pair(&q, "with_original_language"), Some("en"));
        assert_eq!(pair(&q, "vote_count.gte"), Some("1500"));
        assert_eq!(pair(&q, "vote_average.gte"), Some("7.0"));
        assert_eq!(pair(&q, "sort_by"), Some("popularity.desc"));
        assert_eq!(pair(&q, "page"), Some("7"));
        assert_eq!(pair(&q, "primary_release_date.gte"), Some("2010-01-01"));
        assert_eq!(pair(&q, "primary_release_date.lte"), Some("2019-12-31"));
        assert_eq!(pair(&q, "without_genres"), Some("10749,18"));
    }

    #[test]
    fn tv_query_uses_tv_floor_and_first_air_date() {
        let q = DiscoverParams::new(MediaType::Tv, Era::Pre2000, vec![]).to_query_pairs();
        assert_eq!(pair(&q, "vote_count.gte"), Some("500"));
        assert_eq!(pair(&q, "first_air_date.lte"), Some("1999-12-31"));
        assert_eq!(pair(&q, "first_air_date.gte"), None);
        assert_eq!(pair(&q, "without_genres"), None);
        assert_eq!(pair(&q, "page"), Some("1"));
    }

    #[test]
    fn relaxed_halves_only_the_vote_floor() {
        let movie = DiscoverParams::new(MediaType::Movie, Era::Y2020s, vec![27]);
        let relaxed = movie.relaxed();
        assert_eq!(relaxed.vote_count_min, 750);
        assert_eq!(relaxed.vote_average_min, QUALITY_FLOOR);
        assert_eq!(relaxed.era, Era::Y2020s);
        assert_eq!(relaxed.without_genres, vec![27]);

        let tv = DiscoverParams::new(MediaType::Tv, Era::All, vec![]);
        assert_eq!(tv.relaxed().vote_count_min, 250);
    }

    #[test]
    fn discover_paths_match_media_type() {
        assert_eq!(
            DiscoverParams::new(MediaType::Movie, Era::All, vec![]).discover_path(),
            "/discover/movie"
        );
        assert_eq!(
            DiscoverParams::new(MediaType::Tv, Era::All, vec![]).discover_path(),
            "/discover/tv"
        );
    }
}
