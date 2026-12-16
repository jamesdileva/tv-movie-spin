# 03 — Data Model (SQLite)

Database: `roulette.db` in `%LocalAppData%\tv-movie-spin\`, via `rusqlite` (bundled SQLite). Created/migrated on first launch; **WAL** mode preferred for concurrent read/write safety.

## Schema (V1)

```sql
CREATE TABLE cached_titles (
    tmdb_id INTEGER NOT NULL,
    media_type TEXT NOT NULL,            -- 'movie' | 'tv'
    title TEXT NOT NULL,
    release_year INTEGER,
    vote_average REAL,
    vote_count INTEGER,
    runtime_or_seasons TEXT,             -- display string, e.g. '118 min' | '3 seasons'
    runtime_minutes INTEGER,             -- movies: for Tight Pacing / <2h cap checks
    number_of_seasons INTEGER,           -- tv:   for Easy Binge (<=3) checks
    genre_ids TEXT,                      -- JSON array, e.g. '[878,53]'
    overview TEXT,
    poster_path TEXT,                    -- TMDB path; bytes cached under poster-cache/
    us_providers TEXT,                   -- JSON array, e.g. '["Netflix","Max"]'
    cached_at TEXT DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (tmdb_id, media_type)
);

CREATE TABLE user_history (
    tmdb_id INTEGER NOT NULL,
    media_type TEXT NOT NULL,
    status TEXT NOT NULL,                -- 'watched' | 'vetoed' | 'saved'
    updated_at TEXT DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (tmdb_id, media_type)
);

CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
    -- e.g. has_token (bool). The token itself lives in config, NOT here (doc 06).
);

CREATE INDEX idx_history_status ON user_history(status);
CREATE INDEX idx_cache_type_year ON cached_titles(media_type, release_year);
```

## Rules

- **Identity** is `(tmdb_id, media_type)` everywhere (a movie and a series can share a numeric TMDB id).
- **Exclusion:** draws exclude titles present in `user_history` with status `watched` or `vetoed`. `saved` titles remain drawable (user may re-pick to watch); excluding saved is a backlog toggle, not V1 default.
- **Cache freshness:** `cached_at` drives TTL (planned default 30 days for metadata; posters are immutable per path). Stale rows are refreshed lazily on next fetch, never blocking a draw.
- **Migrations:** versioned, forward-only SQL applied at startup (tracked via `PRAGMA user_version`). Schema changes require a migration + test with a temp DB (doc 08). No destructive auto-repair: on corruption, back up the file as `roulette.db.corrupt-<ts>` and recreate.
- **JSON columns** (`genre_ids`, `us_providers`) are fine at this scale; query-time filtering happens via TMDB params + in-memory checks, not SQL JSON queries.

## Local layout

```
%LocalAppData%\tv-movie-spin\
  roulette.db            # SQLite (never in git)
  config.json            # settings + token location details (doc 06; gitignored)
  poster-cache/          # poster images keyed by tmdb path hash
```

All of it is deletable without breaking the app (rebuilt from TMDB on demand). Export/import of history is V3 backlog (roadmap).
