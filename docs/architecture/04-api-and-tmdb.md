# 04 — API & TMDB Integration

Base: `https://api.themoviedb.org/3`, auth: Bearer Read Access Token (user-supplied, doc 06) via the Rust client only. No API key in URLs/logs/frontend.

## Curation gates (hard requirements)

Every `discover` query MUST include:

| Gate | Movies | TV |
|---|---|---|
| Origin + language | `with_origin_country=US`, `with_original_language=en` | same |
| Popularity floor | `vote_count.gte=1500` (Crowd Pleaser: `5000`) | `vote_count.gte=500` (Crowd Pleaser: `5000`) |
| Quality floor | `vote_average.gte=7.0` (Critics' Darling: `8.0`) | same |

Plus user filters: era (`primary_release_date` for movies / `first_air_date` for TV ranges), `without_genres=<banished IDs>`, runtime cap (movies `< 120` min, or `<= 115` with Tight Pacing — enforced via detail fetch/filter since `discover` has no runtime param), Easy Binge (TV seasons `<= 3`, enforced via detail fetch).

Example:

```http
GET /3/discover/movie?with_origin_country=US&with_original_language=en
  &vote_count.gte=1500&vote_average.gte=7.0
  &primary_release_date.gte=2010-01-01&primary_release_date.lte=2019-12-31
  &without_genres=10749,18&sort_by=popularity.desc&page=7
```

## Draw algorithm

1. Fetch `page=1` → read `total_pages`; cap pool at `min(total_pages, 20)` (≈ top 400 popular matches).
2. Pick a random page `1..N` and random index; gather candidates across pages until 3 distinct titles (dedupe by `(tmdb_id, media_type)`), excluding `watched`/`vetoed` (doc 03).
3. For TV runtime/season and movie runtime constraints, fetch details (`/movie/{id}`, `/tv/{id}`) and filter; keep drawing until 3 pass or pages/candidates exhausted.
4. **Format = Both:** draw from movie and TV pools (e.g. alternate/random until 3 total).
5. Cache every fetched title in SQLite before returning (doc 03).

## Fallback relaxation (anti-zero-result)

If the filtered pool yields **< 3** titles: run **one** silent pass with the vote-count floor halved (movies 1500→750, TV 500→250), return `expanded_pool: true` so the UI shows *"Expanded pool slightly to find 3 matches"*. Never relax origin/language or quality floor silently. If still < 3, return what exists with a clear empty-state message suggesting wider era / fewer banishes.

## Reveal-time lookups (on flip)

- **US providers:** `GET /{movie|tv}/{id}/watch/providers` → `results.US.flatrate[].provider_name` (Netflix, Max, Hulu, Prime Video, Disney+, Apple TV+, …). Cache into `us_providers`.
- **Trailer:** `GET /{movie|tv}/{id}/videos` → first `site=YouTube, type=Trailer` (fallback: Teaser). Link opens externally in the user's browser.
- **Poster:** `https://image.tmdb.org/t/p/w500{poster_path}`, cached to disk; fall back to a styled placeholder on failure/offline.
- **Hook text:** `overview` trimmed to 2 sentences in UI.

## Errors, limits, etiquette

- Respect TMDB rate limits: sequential detail fetches, small concurrency (≤ 3), no retry storms; on `429` honor `Retry-After` once, then surface a "TMDB is busy — retry" state. On `401`, prompt for a valid token in Settings. Offline → serve cache or a clear offline state.
- Never log tokens, full URLs with credentials, or response bodies containing user data.
- **Attribution required:** show *"This product uses the TMDB API but is not endorsed or certified by TMDB"* in-app (footer/About) and in `README.md`.
