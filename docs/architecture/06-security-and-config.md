# 06 — Security & Config

## Token model (decided: user-supplied, ADR 0002)

- **No bundled/shared TMDB key** in source, binary, or releases. A public `.exe` with an embedded personal key would leak the key and burn the owner's rate limits.
- First run (and whenever missing/invalid): Settings modal asks for the user's free TMDB **Read Access Token** (TMDB → Settings → API). Help text links there; paste-only input, show/hide toggle, Validate button (`GET /account` or a cheap authenticated call).
- Storage: local app config only — `%LocalAppData%\tv-movie-spin\config.json` (mode 0600-equivalent intent; on Windows this is a per-user profile path). The same directory holds `roulette.db` (doc 03). **Never** in repo, frontend storage, logs, or error messages.
- Frontend sends the token to Rust **once** via a Tauri command (`set_token`); Rust persists it and thereafter attaches it as a Bearer header server-side (Rust-side only). The webview never re-reads it; `get_token_status → { has_token: bool }` is the only read-back.
- Dev convenience: optional `.env` with `TMDB_READ_ACCESS_TOKEN` (see `.env.example`) is loaded by Rust in dev builds only; `.env*` is gitignored. If both exist, Settings value wins.

## Tauri hardening

- **Capabilities allowlist:** grant only the plugins/commands actually used (core window, dialog if needed). No shell plugin, no filesystem scope beyond app-data dirs, no updater fetching arbitrary URLs.
- **CSP:** strict `default-src 'self'`; allow only TMDB image host for posters and `https://www.youtube.com` links as anchors (opened externally). No remote scripts/styles.
- **External links** (trailer, TMDB token help) open via the OS browser through a single allowlisted handler; never arbitrary URL opening from API data without host check (YouTube/TMDB hosts only).
- **Input validation** at command boundary (format enum, era enum, genre IDs ⊆ known pool, modifier enum); all SQL parameterized (`rusqlite` binds, no string interpolation).
- **No telemetry/analytics/error beacons.** Crash/error surfaces stay in-app.

## Privacy posture

Local-first: history, vetoes, cache, and token never leave `%LocalAppData%\tv-movie-spin\` except TMDB API calls the user initiates by drawing/flipping. Deleting that folder fully resets the app. Bug reports: warn users to redact `config.json` (token) before sharing logs/DBs — see `SECURITY.md`.

## Config summary

| Item | Where | In git? |
|---|---|---|
| TMDB token (real) | `%LocalAppData%\tv-movie-spin\config.json` or local `.env` (dev) | ❌ never |
| `.env.example` placeholder | repo root | ✅ placeholder only |
| DB / poster cache / history | `%LocalAppData%\tv-movie-spin\` | ❌ (.gitignore backstop) |
| Sprint/build settings | `src-tauri/tauri.conf.json`, `package.json` | ✅ no secrets |
