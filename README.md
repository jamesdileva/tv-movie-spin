# TV Movie Spin

**Slay the Spire card drafting meets a curated, zero-scroll US movie & TV picker.**

Stop scrolling streaming catalogues for 30 minutes. Play a 15-second card hand and land on *one* guaranteed, mainstream, high-rated US movie or TV show.

A single, standalone, locally run Windows `.exe` — no browser tabs, no cloud accounts, no background services, no telemetry.

![Status](https://img.shields.io/badge/status-v1.0.0%20released-brightgreen)
![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20.exe-lightgrey)

![TV Movie Spin mystery draw](docs/images/mystery-draw.png)

*Three face-down mystery cards — clues only, no spoilers. Flip one to commit.*

## How it works (the 15-second loop)

1. **Banish** — 5 genre/vibe cards are dealt. Banish 2–3 to remove those genres from tonight's draw.
2. **Wildcard (optional)** — Deal 2 modifier cards, play 0–1: *Critics' Darling* (8.0+), *Easy Binge* (TV ≤ 3 seasons), *Tight Pacing* (≤ 115 min), *Crowd Pleaser* (5,000+ votes).
3. **Mystery draw** — 3 face-down cards showing only clues: release year • genres • TMDB rating • runtime/seasons.
4. **Flip & commit** — Reveal poster, title, 2-sentence hook, trailer link, and US streaming providers. One mulligan allowed if you've already seen the first pick. Then watch — no re-rolling.

Hard curation gates at the data layer (see [`docs/architecture/04-api-and-tmdb.md`](docs/architecture/04-api-and-tmdb.md)):

- US origin + English original language only
- Popularity floor: movies `vote_count ≥ 1500`, TV `vote_count ≥ 500`
- Quality floor: `vote_average ≥ 7.0` (8.0+ with Critics' Darling)
- Watched/vetoed titles are remembered locally and never dealt again

## Tech stack

| Layer | Choice |
|---|---|
| Desktop shell | [Tauri v2](https://v2.tauri.app/) (Rust backend, system WebView2) |
| Frontend | Vanilla TypeScript + Vite (CSS 3D card animations) |
| Local storage | SQLite via `rusqlite`, in `%LocalAppData%\tv-movie-spin\` |
| Data source | [TMDB API v3](https://developer.themoviedb.org/docs) (user-supplied token) |
| Deliverable | One-click portable Windows `.exe` (~5–8 MB target) via Tauri bundler |

Full rationale: [`docs/architecture/decisions/0001-tauri-vanilla-ts.md`](docs/architecture/decisions/0001-tauri-vanilla-ts.md)

## Prerequisites (Sprint 1+)

- Windows 10/11 with [WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) (preinstalled on Windows 11; Tauri installer can bootstrap it)
- [Rust](https://www.rust-lang.org/tools/install) (`rustup`), which includes Cargo
- [Node.js](https://nodejs.org/) 20+ and npm
- A free [TMDB](https://www.themoviedb.org/) account + **Read Access Token** (see below)

## TMDB token (required, never committed)

This app never ships with a developer's personal API key. A Settings modal asks for **your own** free TMDB Read Access Token. It is stored only on your machine, never in this repo, never logged, and never sent anywhere except TMDB.

**How to get a free token (~2 minutes):**

1. Create a free account at [themoviedb.org](https://www.themoviedb.org/signup) (verify your email).
2. Open your profile menu → **Settings** → **API** section.
3. Copy the **Read Access Token** (the long token on that page — not the short API Key).
4. In TV Movie Spin, open **Settings** (gear button) → paste the token → **Save token**. The app validates it against TMDB.

> ⚠️ Never paste your token into chat, GitHub issues, or screenshots — only into the app's Settings field on your own computer. Never commit a real token: `.env` and local config are gitignored; see [`.env.example`](.env.example) and [`docs/architecture/06-security-and-config.md`](docs/architecture/06-security-and-config.md).

## Development

> V1.0 is complete: full loop (banish → wildcard → mystery draw → flip & commit) in a single window. See `docs/sprint-roadmap.md` for the sprint history and backlog.

```powershell
npm install          # frontend deps (lockfile committed: use `npm ci` for exact repro)
npm run dev          # Vite dev server (browser-only preview, bridge falls back)
npm run tauri dev    # desktop app in dev mode
npm run tauri build  # one-click portable .exe + NSIS setup .exe under src-tauri/target/release/
npm run lint         # ESLint
npm run typecheck    # tsc --noEmit
npm run test         # Vitest (no TMDB key/network needed)
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
```

Verified for V1.0 (2026-12-16): portable `tv-movie-spin.exe` ≈ 8.7 MiB and NSIS setup ≈ 3.2 MiB; the portable exe launches from an arbitrary folder, creates its database under `%LocalAppData%\tv-movie-spin\` on first run (clean-profile tested), and needs the WebView2 runtime (preinstalled on Windows 11; the NSIS installer can bootstrap it). Full gate (ESLint/typecheck/Vitest, `cargo fmt`/`clippy -D warnings`/`cargo test`, `npm audit` + `cargo audit`) runs in CI on Windows. See `worklog.md`.

## Project docs

| Doc | Purpose |
|---|---|
| [`AGENTS.md`](AGENTS.md) | Instructions for AI agents & contributors; mandatory per-sprint workflow |
| [`docs/sprint-roadmap.md`](docs/sprint-roadmap.md) | Sprint plan, scope, exit criteria |
| [`docs/architecture/`](docs/architecture/) | Architecture suite (overview → system design → data → API → UI → security → packaging → testing) |
| [`worklog.md`](worklog.md) | Append-only log of sprint decisions & outcomes |
| [`CHANGELOG.md`](CHANGELOG.md) | Release history (SemVer) |
| [`card-draw-us-movie-tv-roulette-blueprint.md`](card-draw-us-movie-tv-roulette-blueprint.md) | Original idea blueprint (preserved verbatim) |

Every sprint follows: **plan + scope → implement → test + verify → commit + push**.

## Attribution & disclaimer

This product uses the TMDB API but is not endorsed or certified by TMDB. This product uses the TMDB API but is not endorsed or certified by TMDB — required attribution for TMDB data/posters.

## License

MIT — see [`LICENSE`](LICENSE). TMDB data and artwork remain subject to TMDB terms.
