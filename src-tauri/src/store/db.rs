//! SQLite store: schema/migrations, title cache, watch history (doc 03).
//!
//! DB file: `<app_data_dir>/roulette.db` (WAL). Migrations are
//! forward-only and tracked via `PRAGMA user_version`.

use crate::tmdb::types::MediaType;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;
use std::sync::Mutex;

pub const SCHEMA_VERSION: i32 = 1;
pub const DB_FILENAME: &str = "roulette.db";

const SCHEMA_V1: &str = "
CREATE TABLE cached_titles (
    tmdb_id INTEGER NOT NULL,
    media_type TEXT NOT NULL,
    title TEXT NOT NULL,
    release_year INTEGER,
    vote_average REAL,
    vote_count INTEGER,
    runtime_or_seasons TEXT,
    runtime_minutes INTEGER,
    number_of_seasons INTEGER,
    genre_ids TEXT,
    overview TEXT,
    poster_path TEXT,
    us_providers TEXT,
    cached_at TEXT DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (tmdb_id, media_type),
    CHECK (media_type IN ('movie', 'tv'))
);

CREATE TABLE user_history (
    tmdb_id INTEGER NOT NULL,
    media_type TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('watched', 'vetoed', 'saved')),
    updated_at TEXT DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (tmdb_id, media_type)
);

CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE INDEX idx_history_status ON user_history(status);
CREATE INDEX idx_cache_type_year ON cached_titles(media_type, release_year);
";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CachedTitle {
    pub tmdb_id: i64,
    pub media_type: MediaType,
    pub title: String,
    pub release_year: Option<i32>,
    pub vote_average: f64,
    pub vote_count: i64,
    pub runtime_or_seasons: Option<String>,
    pub runtime_minutes: Option<i32>,
    pub number_of_seasons: Option<i32>,
    #[serde(default)]
    pub genre_ids: Vec<i32>,
    pub overview: Option<String>,
    pub poster_path: Option<String>,
    #[serde(default)]
    pub us_providers: Vec<String>,
    pub cached_at: Option<String>,
}

pub struct Db {
    conn: Mutex<Connection>,
}

fn err_string(e: impl std::fmt::Display) -> String {
    format!("Database error: {e}")
}

impl Db {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Could not create app data folder: {e}"))?;
        }
        let conn = Connection::open(path).map_err(err_string)?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON; PRAGMA busy_timeout=5000;",
        )
        .map_err(err_string)?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "Database lock poisoned")?;
        let version: i32 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(err_string)?;
        match version {
            0 => {
                conn.execute_batch(SCHEMA_V1).map_err(err_string)?;
                conn.pragma_update(None, "user_version", SCHEMA_VERSION)
                    .map_err(err_string)?;
                Ok(())
            }
            SCHEMA_VERSION => Ok(()),
            other => Err(format!(
                "Database schema version {other} is newer than supported {SCHEMA_VERSION}; \
                 back up roulette.db and delete it to rebuild."
            )),
        }
    }

    pub fn schema_version(&self) -> Result<i32, String> {
        let conn = self.conn.lock().map_err(|_| "Database lock poisoned")?;
        conn.query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(err_string)
    }

    pub fn upsert_title(&self, t: &CachedTitle) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "Database lock poisoned")?;
        conn.execute(
            "INSERT INTO cached_titles
                (tmdb_id, media_type, title, release_year, vote_average, vote_count,
                 runtime_or_seasons, runtime_minutes, number_of_seasons,
                 genre_ids, overview, poster_path, us_providers)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
             ON CONFLICT(tmdb_id, media_type) DO UPDATE SET
                 title=excluded.title,
                 release_year=excluded.release_year,
                 vote_average=excluded.vote_average,
                 vote_count=excluded.vote_count,
                 runtime_or_seasons=excluded.runtime_or_seasons,
                 runtime_minutes=excluded.runtime_minutes,
                 number_of_seasons=excluded.number_of_seasons,
                 genre_ids=excluded.genre_ids,
                 overview=excluded.overview,
                 poster_path=excluded.poster_path,
                 us_providers=excluded.us_providers,
                 cached_at=CURRENT_TIMESTAMP",
            params![
                t.tmdb_id,
                t.media_type.as_str(),
                t.title,
                t.release_year,
                t.vote_average,
                t.vote_count,
                t.runtime_or_seasons,
                t.runtime_minutes,
                t.number_of_seasons,
                serde_json::to_string(&t.genre_ids).unwrap_or_else(|_| "[]".into()),
                t.overview,
                t.poster_path,
                serde_json::to_string(&t.us_providers).unwrap_or_else(|_| "[]".into()),
            ],
        )
        .map_err(err_string)?;
        Ok(())
    }

    pub fn get_title(
        &self,
        tmdb_id: i64,
        media_type: MediaType,
    ) -> Result<Option<CachedTitle>, String> {
        let conn = self.conn.lock().map_err(|_| "Database lock poisoned")?;
        conn.query_row(
            "SELECT tmdb_id, media_type, title, release_year, vote_average, vote_count,
                    runtime_or_seasons, runtime_minutes, number_of_seasons,
                    genre_ids, overview, poster_path, us_providers, cached_at
             FROM cached_titles WHERE tmdb_id = ?1 AND media_type = ?2",
            params![tmdb_id, media_type.as_str()],
            row_to_title,
        )
        .optional()
        .map_err(err_string)
    }

    /// All cached titles for one media type (offline draw fallback).
    pub fn list_titles_by_media(&self, media_type: MediaType) -> Result<Vec<CachedTitle>, String> {
        let conn = self.conn.lock().map_err(|_| "Database lock poisoned")?;
        let mut stmt = conn
            .prepare(
                "SELECT tmdb_id, media_type, title, release_year, vote_average, vote_count,
                        runtime_or_seasons, runtime_minutes, number_of_seasons,
                        genre_ids, overview, poster_path, us_providers, cached_at
                 FROM cached_titles WHERE media_type = ?1",
            )
            .map_err(err_string)?;
        let rows = stmt
            .query_map(params![media_type.as_str()], row_to_title)
            .map_err(err_string)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(err_string)?);
        }
        Ok(out)
    }

    /// True when the cached row is older than `max_age_days`
    /// (or has no timestamp) — reveal refreshes stale titles (Sprint 7).
    pub fn is_stale(
        &self,
        tmdb_id: i64,
        media_type: MediaType,
        max_age_days: i32,
    ) -> Result<bool, String> {
        let conn = self.conn.lock().map_err(|_| "Database lock poisoned")?;
        let modifier = format!("-{max_age_days} days");
        let stale: i64 = conn
            .query_row(
                "SELECT CASE
                     WHEN cached_at IS NULL THEN 1
                     WHEN cached_at < datetime('now', ?3) THEN 1
                     ELSE 0
                 END
                 FROM cached_titles WHERE tmdb_id = ?1 AND media_type = ?2",
                params![tmdb_id, media_type.as_str(), modifier],
                |r| r.get(0),
            )
            .optional()
            .map_err(err_string)?
            .unwrap_or(1);
        Ok(stale == 1)
    }

    #[cfg(test)]
    pub(crate) fn set_cached_at(
        &self,
        tmdb_id: i64,
        media_type: MediaType,
        ts: &str,
    ) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "Database lock poisoned")?;
        conn.execute(
            "UPDATE cached_titles SET cached_at = ?3 WHERE tmdb_id = ?1 AND media_type = ?2",
            params![tmdb_id, media_type.as_str(), ts],
        )
        .map_err(err_string)?;
        Ok(())
    }

    pub fn count_titles(&self) -> Result<i64, String> {
        let conn = self.conn.lock().map_err(|_| "Database lock poisoned")?;
        conn.query_row("SELECT COUNT(*) FROM cached_titles", [], |r| r.get(0))
            .map_err(err_string)
    }

    /// Record watched/vetoed/saved. Rejects anything else.
    pub fn record_history(
        &self,
        tmdb_id: i64,
        media_type: MediaType,
        status: &str,
    ) -> Result<(), String> {
        if !matches!(status, "watched" | "vetoed" | "saved") {
            return Err(format!("Unknown history status: {status}"));
        }
        let conn = self.conn.lock().map_err(|_| "Database lock poisoned")?;
        conn.execute(
            "INSERT INTO user_history (tmdb_id, media_type, status) VALUES (?1, ?2, ?3)
             ON CONFLICT(tmdb_id, media_type) DO UPDATE SET
                 status=excluded.status, updated_at=CURRENT_TIMESTAMP",
            params![tmdb_id, media_type.as_str(), status],
        )
        .map_err(err_string)?;
        Ok(())
    }

    pub fn history_status(
        &self,
        tmdb_id: i64,
        media_type: MediaType,
    ) -> Result<Option<String>, String> {
        let conn = self.conn.lock().map_err(|_| "Database lock poisoned")?;
        conn.query_row(
            "SELECT status FROM user_history WHERE tmdb_id = ?1 AND media_type = ?2",
            params![tmdb_id, media_type.as_str()],
            |r| r.get(0),
        )
        .optional()
        .map_err(err_string)
    }

    /// IDs the draw must never deal again: watched + vetoed for one media type.
    pub fn excluded_ids(&self, media_type: MediaType) -> Result<HashSet<i64>, String> {
        let conn = self.conn.lock().map_err(|_| "Database lock poisoned")?;
        let mut stmt = conn
            .prepare(
                "SELECT tmdb_id FROM user_history
                 WHERE media_type = ?1 AND status IN ('watched', 'vetoed')",
            )
            .map_err(err_string)?;
        let rows = stmt
            .query_map(params![media_type.as_str()], |r| r.get::<_, i64>(0))
            .map_err(err_string)?;
        let mut ids = HashSet::new();
        for row in rows {
            ids.insert(row.map_err(err_string)?);
        }
        Ok(ids)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "Database lock poisoned")?;
        conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, value],
        )
        .map_err(err_string)?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, String> {
        let conn = self.conn.lock().map_err(|_| "Database lock poisoned")?;
        conn.query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |r| r.get(0),
        )
        .optional()
        .map_err(err_string)
    }
}

fn parse_json_vec<T: serde::de::DeserializeOwned>(raw: Option<String>) -> Vec<T> {
    raw.and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn row_to_title(row: &rusqlite::Row<'_>) -> rusqlite::Result<CachedTitle> {
    let media_str: String = row.get(1)?;
    Ok(CachedTitle {
        tmdb_id: row.get(0)?,
        media_type: MediaType::from_storage(&media_str).unwrap_or(MediaType::Movie),
        title: row.get(2)?,
        release_year: row.get(3)?,
        vote_average: row.get(4)?,
        vote_count: row.get(5)?,
        runtime_or_seasons: row.get(6)?,
        runtime_minutes: row.get(7)?,
        number_of_seasons: row.get(8)?,
        genre_ids: parse_json_vec(row.get::<_, Option<String>>(9)?),
        overview: row.get(10)?,
        poster_path: row.get(11)?,
        us_providers: parse_json_vec(row.get::<_, Option<String>>(12)?),
        cached_at: row.get(13)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_title(id: i64, media_type: MediaType) -> CachedTitle {
        CachedTitle {
            tmdb_id: id,
            media_type,
            title: format!("Title {id}"),
            release_year: Some(2010),
            vote_average: 8.4,
            vote_count: 38000,
            runtime_or_seasons: Some("148 min".into()),
            runtime_minutes: Some(148),
            number_of_seasons: None,
            genre_ids: vec![28, 878],
            overview: Some("A hook.".into()),
            poster_path: Some("/poster.jpg".into()),
            us_providers: vec!["Netflix".into()],
            cached_at: None,
        }
    }

    fn open_temp(dir: &tempfile::TempDir) -> Db {
        Db::open(&dir.path().join(DB_FILENAME)).expect("open db")
    }

    #[test]
    fn migration_creates_schema_and_reopen_is_idempotent() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = open_temp(&dir);
        assert_eq!(db.schema_version().unwrap(), SCHEMA_VERSION);

        db.upsert_title(&sample_title(1, MediaType::Movie))
            .expect("upsert");
        drop(db);

        let db2 = open_temp(&dir);
        assert_eq!(db2.schema_version().unwrap(), SCHEMA_VERSION);
        assert_eq!(db2.count_titles().unwrap(), 1);
    }

    #[test]
    fn upsert_then_get_roundtrip_and_overwrite() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = open_temp(&dir);

        db.upsert_title(&sample_title(42, MediaType::Tv)).unwrap();
        let got = db.get_title(42, MediaType::Tv).unwrap().expect("present");
        assert_eq!(got.title, "Title 42");
        assert_eq!(got.genre_ids, vec![28, 878]);
        assert_eq!(got.us_providers, vec!["Netflix".to_string()]);
        assert!(got.cached_at.is_some());

        let mut updated = sample_title(42, MediaType::Tv);
        updated.title = "Renamed".into();
        db.upsert_title(&updated).unwrap();
        assert_eq!(db.count_titles().unwrap(), 1);
        assert_eq!(
            db.get_title(42, MediaType::Tv).unwrap().unwrap().title,
            "Renamed"
        );
        // Same numeric id, different media type = different row.
        assert!(db.get_title(42, MediaType::Movie).unwrap().is_none());
    }

    #[test]
    fn history_exclusion_covers_watched_and_vetoed_only() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = open_temp(&dir);

        db.record_history(1, MediaType::Movie, "watched").unwrap();
        db.record_history(2, MediaType::Movie, "vetoed").unwrap();
        db.record_history(3, MediaType::Movie, "saved").unwrap();
        db.record_history(1, MediaType::Tv, "saved").unwrap();

        let excluded = db.excluded_ids(MediaType::Movie).unwrap();
        assert!(excluded.contains(&1));
        assert!(excluded.contains(&2));
        assert!(!excluded.contains(&3), "saved stays drawable");

        let tv_excluded = db.excluded_ids(MediaType::Tv).unwrap();
        assert!(tv_excluded.is_empty());

        assert_eq!(
            db.history_status(2, MediaType::Movie).unwrap().as_deref(),
            Some("vetoed")
        );
        assert!(db.record_history(9, MediaType::Movie, "bogus").is_err());
    }

    #[test]
    fn list_by_media_and_stale_detection() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = open_temp(&dir);
        db.upsert_title(&sample_title(1, MediaType::Movie)).unwrap();
        db.upsert_title(&sample_title(2, MediaType::Tv)).unwrap();
        db.upsert_title(&sample_title(3, MediaType::Movie)).unwrap();

        let movies = db.list_titles_by_media(MediaType::Movie).unwrap();
        assert_eq!(movies.len(), 2);
        assert!(movies.iter().all(|t| t.media_type == MediaType::Movie));
        assert_eq!(db.list_titles_by_media(MediaType::Tv).unwrap().len(), 1);

        // Fresh rows are not stale; backdated rows are.
        assert!(!db.is_stale(1, MediaType::Movie, 30).unwrap());
        db.set_cached_at(1, MediaType::Movie, "2000-01-01 00:00:00")
            .unwrap();
        assert!(db.is_stale(1, MediaType::Movie, 30).unwrap());
        // Missing rows report stale (caller fetches fresh details).
        assert!(db.is_stale(999, MediaType::Movie, 30).unwrap());
    }

    #[test]
    fn settings_roundtrip() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = open_temp(&dir);
        assert_eq!(db.get_setting("has_token").unwrap(), None);
        db.set_setting("has_token", "true").unwrap();
        assert_eq!(
            db.get_setting("has_token").unwrap().as_deref(),
            Some("true")
        );
    }
}
