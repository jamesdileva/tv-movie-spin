# 02 — System Design

## Shape

```
┌────────────────────────────── WebView2 (frontend) ──────────────────────────────┐
│  Vanilla TS + Vite: screens, card components, game-loop state machine           │
│  Top bar (format/era/runtime) · Banish hand · Wildcards · Mystery draw · Reveal  │
│  Settings modal (token entry — value sent once to Rust, never persisted in JS)  │
└──────────────▲ invoke() (typed Tauri commands) ────────────────┬────────────────┘
               │                                                  │
┌──────────────┴──────────────── Rust backend (src-tauri) ───────┴────────────────┐
│  commands/   thin handlers: validate → service → DTO                             │
│  tmdb/       reqwest client (trait + mock), discover query builder (doc 04)      │
│  store/      rusqlite: cached_titles, user_history, settings (doc 03)            │
│  config/     app-data paths, token load/save (doc 06)                            │
└──────────────┬───────────────────────────────────────────────┬──────────────────┘
               │ HTTPS (Bearer token)                          │ local files
        api.themoviedb.org/3                          %LocalAppData%\tv-movie-spin\
```

## Layers & rules

- **Frontend (`src/`)** owns presentation and game-loop interaction state only: dealt cards, selections, animations, clue-back rendering. It calls Tauri commands; it never calls TMDB directly and never stores the token.
- **Rust backend (`src-tauri/`)** owns all I/O and rules: TMDB client, query construction + curation gates, fallback relaxation, page randomization, SQLite, poster cache, settings/token persistence.
- **Commands are thin.** Each `#[tauri::command]` validates input, delegates to a service/module, returns a serializable DTO. No SQL or HTTP inside command handlers.
- **TMDB behind an interface.** `TmdbClient` trait with a real `reqwest` impl and a fixture/mock impl for tests (doc 08). CI never needs a live key.

## Core flow (one draw)

1. Frontend sends draw settings (format, era, runtime cap, banished genre IDs, played modifier, exclude already-seen).
2. Rust builds the `discover` query (doc 04), checks the local cache, else fetches TMDB: page 1 → `total_pages` (cap 20) → random page/index; collects up to 3 distinct candidates, excluding `watched`/`vetoed`.
3. If < 3 candidates: one silent fallback pass relaxing vote-count floor by 50% + `expanded_pool` flag for a subtle badge (doc 04).
4. Frontend deals 3 face-down clue cards. On flip, Rust lazily fetches details as needed: US watch providers (`flatrate`), trailer link, poster (cached to disk), TV season count.
5. User actions (`watched` / `vetoed` / `saved`, mulligan spending) are recorded in SQLite so future draws exclude them.

## Module map (planned, Sprint 1+)

```
src/
  main.ts, app.ts            # bootstrap, screen routing (single window, views toggled)
  state/game-loop.ts         # draw state machine (doc 05)
  components/                # top-bar, genre-card, wildcard-card, mystery-card, reveal-card, modal
  api/bridge.ts              # typed wrappers over Tauri invoke()
  styles/                    # CSS 3D flips, banish burn, tilt, reduced-motion
src-tauri/src/
  main.rs [lib.rs]           # app setup, plugin/capability wiring
  commands.rs                # thin Tauri commands
  tmdb/{client,query,types}.rs
  store/{db,cache,history,settings}.rs
  config.rs                  # paths + token persistence (doc 06)
fixtures/tmdb/               # sanitized TMDB responses for tests
```

## Key runtime qualities

- **Offline-first reads:** cached titles/posters serve instantly; network only on cache miss or explicit refresh.
- **60 fps animations:** transform/opacity-only CSS 3D (flip, hover tilt, banish dissolve); respect `prefers-reduced-motion`.
- **Failure is graceful:** no token / offline / zero results → clear inline state + actionable button (Settings / widen era / clear banishes), never a dead screen.
