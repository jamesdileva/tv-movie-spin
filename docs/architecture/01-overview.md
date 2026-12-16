# 01 — Overview

## Product

TV Movie Spin eliminates streaming-choice paralysis with a 15-second, Slay-the-Spire-style card draft that returns **one** curated, high-rated, mainstream **US** movie or TV show:

> Deal 5 genre cards → banish 2–3 → optional wildcard modifier → draw 3 face-down mystery cards (clues only) → flip one, get the watch pick (1 mulligan if already seen).

Delivery target: a single standalone Windows `.exe`, locally run, no browser, no accounts/cloud, zero background services.

## Goals

- One confident, high-quality pick in ≤ 15 seconds; zero catalog scrolling.
- Only recognizable mainstream US hits (hard data-layer gates, doc 04) — never obscure foreign filler or duds.
- Instant repeat draws (`< 5 ms` from local SQLite cache once warm) and offline play after pre-warm (V3).
- Tiny, private, one-click-to-run `.exe`; all user data stays in `%LocalAppData%\tv-movie-spin\`.

## Non-goals (V1)

- No user accounts, sync, social/sharing, recommendations engine, or watchlist cloud service.
- No catalog browsing, search, or infinite lists — the game loop *is* the UI.
- No non-US / non-English catalogues, no scraping (TMDB API only), no telemetry/ads.
- No mobile/web version; Windows desktop `.exe` first (Tauri keeps a future port cheap).

## Principles

1. **Curation over coverage.** A smaller, trusted pool beats a huge random one. Gates in doc 04 are requirements, not tuning knobs.
2. **Local-first & private.** SQLite + files on disk; network only to TMDB (and poster/trailer links the user clicks).
3. **Fifteen seconds, one pick, then commit.** Mulligan = 1, then lock in. No endless re-rolls.
4. **Smallest vertical slice per sprint.** Docs/roadmap (`docs/sprint-roadmap.md`) govern scope; see `AGENTS.md` workflow.
5. **No secrets in git, ever.** User-supplied TMDB token only (ADR 0002, doc 06).

## Decisions at a glance

| Decision | Choice | Rationale |
|---|---|---|
| Shell/backend | Tauri v2 (Rust) | ~5–8 MB `.exe`, low RAM, native-feel, excellent CSS 3D card animation path |
| Frontend | Vanilla TypeScript + Vite | Smallest bundle/tooling for a focused single-screen app; no framework lock-in |
| Storage | SQLite (`rusqlite`) + poster file cache | Embedded, offline, `< 5 ms` local draws |
| API | TMDB API v3 via Rust client | Single network boundary; testable with fixtures, no key needed in CI |
| Key strategy | User-pasted token in Settings | Public repo/binary must not leak a personal key (ADR 0002) |
| Packaging | Tauri bundler → GitHub Releases `.exe` | One-click portable exe (doc 07) |

Alternatives considered and rejected: .NET WPF/WinUI (larger self-contained exe, more animation work — viable fallback only if Tauri/WebView2 becomes a blocker), Electron (heavy runtime), PySide (heavy exe, weaker animation). See ADR 0001.
