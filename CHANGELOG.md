# Changelog

All notable changes to TV Movie Spin are documented here.
Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [SemVer](https://semver.org/).

## [Unreleased]

### Added
- Sprint 5: flip & commit — 3D card flip into a reveal panel (disk-cached poster, title/meta, 2-sentence hook, US subscription provider badges, YouTube trailer opened via host-validated Rust opener command); pure flip/mulligan/commit state machine (`src/state/reveal.ts`) with exactly one mulligan per draw; Watch/Save/Veto persisted to `user_history` (watched/vetoed excluded from future draws). Backend: `watch_providers`/`trailer_url` TMDB client methods, DB-first reveal service with poster cache + best-effort enrichment. Layout fix: stage scrolls safely when content exceeds the window height.
- Sprint 4: face-down mystery draw — Rust `draw_mystery` command returns clue-only DTOs (year/genres/rating/runtime-or-seasons, no title/poster/overview); Step-3 card UI with staggered deal animation, expanded-pool badge, and loading/empty/error states; per-media genre display names (`src/state/mystery.ts`). Fixes from live testing: global `[hidden]` CSS rule (badge was always visible), and draw randomization now gathers+shuffles a ~60-title pool across random pages before evaluating (page-1 top hits no longer win every draw).
- Sprint 3: enabled top controls (format/era/runtime-cap, runtime auto-disabled for TV-only) and the Step-1 Banish hand — 5 random genre cards from a per-media TMDB genre pool (`src/state/genres.ts`; plain Drama never offered, Horror/Romance movies-only, correct movie/TV genre IDs), banish 2–3 or skip with burn styling, keyboard-native buttons; confirm/skip draws via the Sprint 2 service into a pool-check panel (Sprint 2 debug button removed). Runtime cap (`<120 min`) now enforced in the draw service via details filtering. README gains step-by-step TMDB-token instructions; Sprint 8 gains the maintainer-requested final polish+audit gate.
- Sprint 2: Rust data layer — `TmdbClient` trait + reqwest (rustls) impl (Bearer auth, 401/429 mapping without token leakage); discover query builder enforcing curation gates (US + `en`, vote floors 1500 movie / 500 TV, quality 7.0, era ranges, `without_genres`); draw service with smart page randomization (≤20 pages), watched/vetoed exclusion, and single-pass vote-floor-halving fallback (`expanded_pool`); SQLite (`rusqlite`, WAL, `user_version` migrations) with `cached_titles`/`user_history`/`settings`; Settings token flow (Rust validates via `GET /account`, persists to `%LocalAppData%\tv-movie-spin\config.json`, frontend only sees `has_token`; dev `.env` fallback); sanitized `fixtures/tmdb/`; temporary "Debug: draw 3 titles" shell button (removed with real loop UI in Sprint 3–4). Portable `.exe` grows to ~8.5 MiB.
- Sprint 1: Tauri v2 + Vite vanilla-TS scaffold — single-window app shell (top-bar placeholders for format/era/runtime, Settings modal stub with disabled TMDB token input, TMDB attribution footer), Rust `app_info` bridge command, strict CSP, least-privilege Tauri capability (`core:default` only; no opener/shell plugin). `npm run tauri build` produces a portable `.exe` (~4.1 MiB) and NSIS setup `.exe` (~1.3 MiB). Tooling wired: ESLint, Prettier (code files), Vitest, `cargo fmt`/`clippy -D warnings`; `npm audit` clean (Vitest upgraded past dev-only advisories). CI `build-exe` job now runs the full Windows gate on `main`/`sprint/**`/tags `v*`.
- Sprint 0: architecture suite (`docs/architecture/01`–`08`), ADRs, sprint roadmap, `AGENTS.md` sprint workflow, `README.md`, `worklog.md`, MIT `LICENSE`, `SECURITY.md`, `.gitignore`, `.env.example`, GitHub Actions CI skeleton. No app code yet — scaffold is Sprint 1.

<!-- Release sprints add entries like:
## [1.0.0] - YYYY-MM-DD
### Added
- ...
-->
