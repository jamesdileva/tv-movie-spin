//! TMDB HTTP client behind a trait (doc 02/04).
//!
//! All network access to TMDB goes through here, from the Rust backend
//! only, with the user token as a Bearer header (never in URLs or logs).
//! Tests use wiremock against the real client and fakes for the draw
//! service — CI never needs a live key or network.

use super::query::DiscoverParams;
use super::types::{DiscoverResponse, MediaType, TmdbDetails};
use async_trait::async_trait;
use serde::de::DeserializeOwned;
use std::fmt;
use std::time::Duration;

#[derive(Debug)]
pub enum TmdbError {
    /// 401 — token missing/invalid. Message never includes the token.
    Unauthorized,
    /// 429 — TMDB rate limit.
    RateLimited,
    /// Other non-2xx HTTP status.
    Http(u16),
    /// Transport failure (DNS, timeout, TLS, …).
    Network(String),
    /// 2xx but body did not parse as expected.
    InvalidResponse(String),
}

impl TmdbError {
    /// User-facing message safe to show in the Settings/draw UI.
    pub fn user_message(&self) -> String {
        match self {
            TmdbError::Unauthorized => {
                "TMDB rejected this token. Paste a valid Read Access Token in Settings and try again."
                    .to_string()
            }
            TmdbError::RateLimited => {
                "TMDB is busy (rate limited). Wait a few seconds and try again.".to_string()
            }
            TmdbError::Http(status) => format!("TMDB returned an unexpected error (HTTP {status})."),
            TmdbError::Network(_) => {
                "Could not reach TMDB. Check your internet connection and try again.".to_string()
            }
            TmdbError::InvalidResponse(_) => {
                "TMDB sent a response the app could not read. Try again in a moment.".to_string()
            }
        }
    }
}

impl fmt::Display for TmdbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.user_message())
    }
}

impl std::error::Error for TmdbError {}

#[async_trait]
pub trait TmdbClient: Send + Sync {
    /// `GET /account` — cheap authenticated call used to validate a pasted token.
    async fn validate_token(&self, token: &str) -> Result<(), TmdbError>;
    async fn discover(
        &self,
        token: &str,
        params: &DiscoverParams,
    ) -> Result<DiscoverResponse, TmdbError>;
    /// Runtime (movies) / season count (TV) for clue cards + filters.
    async fn details(
        &self,
        token: &str,
        media_type: MediaType,
        id: i64,
    ) -> Result<TmdbDetails, TmdbError>;
}

pub const DEFAULT_BASE_URL: &str = "https://api.themoviedb.org/3";

pub struct TmdbHttpClient {
    http: reqwest::Client,
    base_url: String,
}

impl TmdbHttpClient {
    pub fn new() -> Result<Self, TmdbError> {
        Self::with_base_url(DEFAULT_BASE_URL)
    }

    pub fn with_base_url(base_url: &str) -> Result<Self, TmdbError> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .user_agent("tv-movie-spin/0.1.0")
            .build()
            .map_err(|e| TmdbError::Network(e.to_string()))?;
        Ok(Self {
            http,
            base_url: base_url.trim_end_matches('/').to_string(),
        })
    }

    async fn get_json<T: DeserializeOwned>(
        &self,
        path: &str,
        token: &str,
        query: Option<&[(String, String)]>,
    ) -> Result<T, TmdbError> {
        let url = format!("{}{}", self.base_url, path);
        let mut req = self.http.get(&url).bearer_auth(token);
        if let Some(q) = query {
            req = req.query(q);
        }
        let resp = req
            .send()
            .await
            .map_err(|e| TmdbError::Network(e.to_string()))?;
        match resp.status().as_u16() {
            200 => resp
                .json::<T>()
                .await
                .map_err(|e| TmdbError::InvalidResponse(e.to_string())),
            401 => Err(TmdbError::Unauthorized),
            429 => Err(TmdbError::RateLimited),
            status => Err(TmdbError::Http(status)),
        }
    }
}

#[async_trait]
impl TmdbClient for TmdbHttpClient {
    async fn validate_token(&self, token: &str) -> Result<(), TmdbError> {
        // Body ignored; status is the signal.
        let _: serde_json::Value = self.get_json("/account", token, None).await?;
        Ok(())
    }

    async fn discover(
        &self,
        token: &str,
        params: &DiscoverParams,
    ) -> Result<DiscoverResponse, TmdbError> {
        self.get_json(
            &params.discover_path(),
            token,
            Some(&params.to_query_pairs()),
        )
        .await
    }

    async fn details(
        &self,
        token: &str,
        media_type: MediaType,
        id: i64,
    ) -> Result<TmdbDetails, TmdbError> {
        let path = format!("/{}/{}", media_type.path_segment(), id);
        self.get_json(&path, token, None).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tmdb::query::DiscoverParams;
    use crate::tmdb::types::Era;
    use wiremock::matchers::{header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const TOKEN: &str = "test-token-not-real";

    fn fixture(name: &str) -> String {
        match name {
            "account" => include_str!("../../../fixtures/tmdb/account.json").to_string(),
            "movie" => include_str!("../../../fixtures/tmdb/discover_movie_page.json").to_string(),
            "movie_details" => {
                include_str!("../../../fixtures/tmdb/movie_details.json").to_string()
            }
            "tv_details" => include_str!("../../../fixtures/tmdb/tv_details.json").to_string(),
            "unauthorized" => {
                include_str!("../../../fixtures/tmdb/error_unauthorized.json").to_string()
            }
            _ => panic!("unknown fixture {name}"),
        }
    }

    #[tokio::test]
    async fn validate_token_succeeds_with_bearer_header() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/account"))
            .and(header("authorization", format!("Bearer {TOKEN}")))
            .respond_with(
                ResponseTemplate::new(200).set_body_raw(fixture("account"), "application/json"),
            )
            .mount(&server)
            .await;

        let client = TmdbHttpClient::with_base_url(&server.uri()).unwrap();
        client.validate_token(TOKEN).await.expect("valid token");
    }

    #[tokio::test]
    async fn validate_token_maps_401_without_leaking_token() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/account"))
            .respond_with(
                ResponseTemplate::new(401)
                    .set_body_raw(fixture("unauthorized"), "application/json"),
            )
            .mount(&server)
            .await;

        let client = TmdbHttpClient::with_base_url(&server.uri()).unwrap();
        let err = client.validate_token(TOKEN).await.unwrap_err();
        assert!(matches!(err, TmdbError::Unauthorized));
        assert!(!err.user_message().contains(TOKEN));
    }

    #[tokio::test]
    async fn discover_sends_curation_gates_and_parses_fixture() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/discover/movie"))
            .and(query_param("with_origin_country", "US"))
            .and(query_param("with_original_language", "en"))
            .and(query_param("vote_count.gte", "1500"))
            .and(query_param("vote_average.gte", "7.0"))
            .and(query_param("primary_release_date.gte", "2010-01-01"))
            .and(query_param("without_genres", "10749,18"))
            .and(query_param("page", "7"))
            .respond_with(
                ResponseTemplate::new(200).set_body_raw(fixture("movie"), "application/json"),
            )
            .mount(&server)
            .await;

        let client = TmdbHttpClient::with_base_url(&server.uri()).unwrap();
        let params =
            DiscoverParams::new(MediaType::Movie, Era::Y2010s, vec![10749, 18]).with_page(7);
        let resp = client.discover(TOKEN, &params).await.expect("discover");
        assert_eq!(resp.results.len(), 2);
        assert_eq!(resp.results[0].display_title(), "Inception");
    }

    #[tokio::test]
    async fn details_parses_runtime_and_seasons() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/movie/27205"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_raw(fixture("movie_details"), "application/json"),
            )
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/tv/95396"))
            .respond_with(
                ResponseTemplate::new(200).set_body_raw(fixture("tv_details"), "application/json"),
            )
            .mount(&server)
            .await;

        let client = TmdbHttpClient::with_base_url(&server.uri()).unwrap();
        let movie = client
            .details(TOKEN, MediaType::Movie, 27205)
            .await
            .expect("movie details");
        assert_eq!(movie.runtime, Some(148));
        let tv = client
            .details(TOKEN, MediaType::Tv, 95396)
            .await
            .expect("tv details");
        assert_eq!(tv.number_of_seasons, Some(2));
    }
}
