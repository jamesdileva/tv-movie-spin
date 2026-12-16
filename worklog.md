# Worklog — TV Movie Spin

Append-only sprint log. Newest entry on top. Every sprint records: **Planned → Implemented → Verified → Committed/Pushed**, per `AGENTS.md`.

Format:

```markdown
## YYYY-MM-DD — Sprint N: <name>
- **Status:** Planned | In progress | Verified | Shipped vX.Y.Z
- **Plan/Scope:** …
- **Implemented:** …
- **Tested/Verified:** … (exact commands + outcomes)
- **Commit/Push:** <branch, commit/PR link>
- **Decisions/Notes/Follow-ups:** … (link ADRs)
```

---

## 2026-12-16 — Sprint 2: TMDB client, curation gates, SQLite, Settings/token
- **Status:** Verified
- **Plan/Scope:** Branch `sprint/2-tmdb-data-layer`. Rust: `TmdbClient` trait + reqwest impl; discover query builder with hard gates (US+`en`, vote floors 1500/500, quality 7.0, era, `without_genres`); smart page randomization (cap 20pp) + single-pass fallback relaxation (vote floor halved, `expanded_pool` flag); SQLite schema/migrations/cache/history (docs 03–04); Settings token: Rust validates (`GET /account`) + persists in `%LocalAppData%\tv-movie-spin\config.json`, frontend never stores it; sanitized `fixtures/tmdb/` + tests (no live key anywhere). Temporary debug-draw button in shell for maintainer manual verification (real loop UI is Sprint 3–4). Real-token manual run can't be done by the agent (no token must be pasted into chat) — verified headlessly via wiremock + fake-client draw tests against a temp DB; maintainer can repeat with their own token in Settings.
- **Implemented:**
  - `src-tauri/src/tmdb/` — `types` (MediaType/Era/TmdbTitle alias-aware parsing), `query` (deterministic gated params; `relaxed()` halves only the vote floor), `client` (`#[async_trait] TmdbClient`, reqwest+rustls `TmdbHttpClient`, Bearer header, 401→Unauthorized / 429→RateLimited mapping, error messages never contain the token).
  - `src-tauri/src/store/db.rs` — `Db` over `rusqlite` (bundled, WAL, busy_timeout), forward-only migrations via `user_version` (v1 = doc 03 schema), title upsert/get/count, history record/status, `excluded_ids` (watched+vetoed), settings KV. Parameterized SQL throughout.
  - `src-tauri/src/draw.rs` — draw service: page-1 total_pages cap 20, shuffled remaining pages, dedupe + exclusion, one relaxed fallback pass setting `expanded_pool`, Both-format selection (≥1 of each when both pools non-empty), best-effort details enrichment (`148 min` / `2 seasons`), cache-before-return.
  - `src-tauri/src/config.rs` + `commands.rs` — token save/load (`config.json`, dev env fallback `TMDB_READ_ACCESS_TOKEN`), thin commands `get_token_status` / `set_tmdb_token` (validates via `/account` then persists; token never returned to frontend, cleared from the DOM after save) / `draw_titles`; `AppState` managed in `lib.rs` setup.
  - Data-dir decision: pinned to documented `%LocalAppData%\tv-movie-spin\` (env `LOCALAPPDATA`, Tauri identifier folder as fallback) instead of the identifier-named folder — fixed now while no user data exists.
  - Frontend: Settings modal wired (status line, Save token → validating feedback, errors inline), temporary "Debug: draw 3 titles" button + output (removed Sprint 3–4), bridge types for token/draw. Fixtures: discover movie/TV, account, movie/TV details, 401 body under `fixtures/tmdb/`.
- **Tested/Verified:**
  - `cargo test` ✅ **24 passed** — query gates (movie/TV/relaxed), fixture parsing (title/name aliases), wiremock HTTP (Bearer header, gate query params, 401 maps without leaking token, details runtime/seasons), config roundtrip + empty rejection, DB migration/idempotent reopen, upsert overwrite, history exclusion (saved stays drawable), draw service (3-and-cache, watched never dealt, fallback sets `expanded_pool`, both-format ≥1 each). `cargo fmt --check` ✅, `cargo clippy --all-targets -- -D warnings` ✅.
  - Frontend: `npm run format` ✅, `lint` ✅, `typecheck` ✅, `test` ✅ (7 tests: app_info ×2, token status/set/error ×4, draw passthrough), `build` ✅.
  - `npm run tauri build` ✅ — portable **`tv-movie-spin.exe` 8.46 MiB**, NSIS setup **3.16 MiB**. Launch smoke ✅ from foreign folder: window "TV Movie Spin" responding, graceful close; on launch it created `%LocalAppData%\tv-movie-spin\roulette.db` (verified externally via Python sqlite3: `user_version=1`, `cached_titles`/`user_history`/`settings` + indexes present, 0 rows, no `config.json` until a token is saved).
  - Secrets scan ✅ (no token/JWT/key patterns in tree; `.env`/DB/config gitignored). Real-token manual draw remains the maintainer's Settings check.
- **Commit/Push:** branch `sprint/2-tmdb-data-layer`, `feat(sprint-2): TMDB client, curation gates, SQLite store, Settings token flow` → pushed; solo fast-forward `main` per `AGENTS.md`.
- **Decisions/Notes/Follow-ups:** `rand` pinned to 0.8 (stable `thread_rng`/`SliceRandom` API); reqwest 0.13 with rustls + `json`/`query` features. Details enrichment is best-effort (discover-gated titles still drawn if a details call fails). Next: Sprint 3 — top controls + Banish hand wired to `draw_titles` (genre mapping incl. Drama pitfall, debug button removed).

## 2026-12-16 — Sprint 1: Tauri + Vite scaffold → one-click `.exe`
- **Status:** Verified
- **Plan/Scope:** Branch `sprint/1-tauri-scaffold`. Scaffold Tauri v2 + Vite vanilla-TS (no TMDB/SQLite/game logic — Sprint 2+); single-window app shell: top bar placeholder (format/era/runtime), TMDB attribution footer, Settings gear + modal stub (token input disabled/deferred to Sprint 2 storage — Sprint 1 only proves the shell/modal open-close); ESLint/Prettier/Vitest + `cargo fmt`/`clippy` wiring; update CI Windows build job to trigger on `main`/`sprint/**`/tags. Risks: Tauri v2 template drift from current CLI, WebView2 bootstrapper size, first-build time.
- **Implemented:**
  - Scaffolded with `create-tauri-app@4.7.5` (`--template vanilla-ts --manager npm`, identifier `com.jamesdileva.tvmoviespin`) in a temp dir and merged (repo `README`/`.gitignore` kept).
  - Renamed to TV Movie Spin everywhere (`package.json`, `Cargo.toml`/`tv-movie-spin` + `tv_movie_spin_lib`, `tauri.conf.json` product/window title, 1100×750 min 900×600); removed template greet demo + opener plugin (least-privilege per doc 06: capability is `core:default` only; external-link handling returns in Sprint 5 with a scoped capability).
  - Shell (`index.html`/`src/main.ts`/`src/styles.css`): dark cinematic top bar with disabled format/era/runtime placeholders, Settings button + `<dialog>` stub (token input present but disabled, Sprint 2 wires storage+validation), 3 placeholder mystery cards, version label fed by new Rust `app_info` command via typed `src/api/bridge.ts` (browser fallback for Vite-only dev), TMDB attribution footer, reduced-motion + focus-visible styles.
  - Hardening: strict CSP in `tauri.conf.json` (`self` + TMDB image host + Vite HMR connect for dev); bundle target NSIS (installer produced cleanly) with `downloadBootstrapper` WebView2 mode; portable app binary remains the primary artifact.
  - Tooling: ESLint 9 flat config, Prettier scoped to code files (`.prettierignore`), Vitest 5 (upgraded from 3 to clear dev-only advisories; `npm audit` now 0 vulnerabilities), `cargo fmt`/`clippy -D warnings`. `package-lock.json` + `Cargo.lock` committed for reproducible builds. CI `build-exe` now runs lint/typecheck/tests/fmt/clippy/`tauri build` on Windows for `main`/`sprint/**`/`v*` tags and uploads both `.exe` artifacts.
- **Tested/Verified:**
  - `npm run lint` ✅, `npm run typecheck` ✅, `npm run test` ✅ (Vitest 5.1.2, 2 tests: bridge success + fallback), `npm run format:check` scope-formatted ✅, `npm audit` ✅ 0 vulnerabilities.
  - `cargo fmt --check` ✅, `cargo clippy --all-targets -- -D warnings` ✅, `cargo test` ✅ (1 test: `app_info`).
  - `npm run tauri build` ✅ (release ~5 min): portable `tv-movie-spin.exe` **4.06 MiB**, NSIS `TV Movie Spin_0.1.0_x64-setup.exe` **1.30 MiB**.
  - Launch smoke test ✅: copied portable exe to a foreign folder (`%TEMP%\opencode\tms-smoke\`), launched → process responding, window title "TV Movie Spin"; screenshot (temp only, not committed) confirms shell renders (top bar, disabled controls, placeholder cards, attribution footer); `CloseMainWindow` graceful exit ✅.
  - WebView2 finding: present on dev machine at `158.0.4370.61`; clean-machine/bootstrapper behavior still to verify at Sprint 8 smoke test (doc 07).
- **Commit/Push:** branch `sprint/1-tauri-scaffold`, `feat(sprint-1): Tauri v2 + Vite scaffold with one-click .exe shell` → pushed; solo-maintainer fast-forward of `main` per `AGENTS.md` after verification (CI on both refs).
- **Decisions/Notes/Follow-ups:** NSIS installer was clean on first try, so it ships alongside the portable exe (portable stays primary). Template's opener plugin removed until Sprint 5 actually needs external trailer links. Next: Sprint 2 — TMDB client behind trait, curation-gated query builder, SQLite schema, Settings token storage/validation (docs 03/04/06).

## 2026-12-15 — Sprint 0: Docs, architecture suite & repo setup
- **Status:** Verified
- **Plan/Scope:** Create the architecture suite, `AGENTS.md`, `README.md`, `worklog.md`, `.gitignore`, and a public GitHub repo — before any app code. Decide stack, TMDB-key strategy, frontend, repo name/visibility/license with the maintainer.
- **Implemented:**
  - Decisions confirmed with maintainer: **Tauri v2 + Vanilla TypeScript/Vite** (one-click portable `.exe` criterion), **user-pasted TMDB token** in Settings (no bundled key), repo **`tv-movie-spin`, public, MIT**.
  - Architecture suite: `docs/architecture/01`–`08` + index, ADRs `0001`/`0002`, and `docs/sprint-roadmap.md` (Sprints 0–8 + V2/V3 backlog).
  - Root docs: `README.md`, `AGENTS.md` (mandatory sprint workflow: plan+scope → implement → test+verify → commit+push), this `worklog.md`, `CHANGELOG.md`, `SECURITY.md`.
  - Hygiene: `.gitignore` (Rust/Node/env/DB/secrets), `.env.example` (placeholder only), `.editorconfig`, MIT `LICENSE`, `.github/workflows/ci.yml` skeleton (docs-check now; Windows `.exe` build from Sprint 1).
  - Original blueprint preserved verbatim at repo root.
- **Tested/Verified:**
  - Toolchain present locally: Rust/Cargo 1.98, Node 24, .NET 10 (not used), `gh` authenticated as `jamesdileva`.
  - All suite files present on disk; links in `README.md`/`AGENTS.md` resolve to created paths; `.gitignore` rules reviewed (no real secrets exist yet to leak).
  - GitHub repo created public as `tv-movie-spin` (MIT detected, topics added); initial commit `8c1c3fd` pushed; GitHub Actions CI run `49686690554` completed **success** (docs-check; Windows `.exe` job is `workflow_dispatch`-only until Sprint 1).
- **Commit/Push:** branch `main`, initial commit `docs: Sprint 0 architecture suite, sprint roadmap, and repo scaffold` → `github.com/jamesdileva/tv-movie-spin`.
- **Decisions/Notes/Follow-ups:**
  - ADR `0001-tauri-vanilla-ts.md` — Tauri v2 + vanilla TS rationale (vs WPF/WinUI, React, Electron, PySide).
  - ADR `0002-user-supplied-tmdb-token.md` — no bundled key in a public repo/binary.
  - Best practices added beyond the original ask (flagged to maintainer): MIT `LICENSE`, `SECURITY.md`, `CHANGELOG.md` (SemVer), `.env.example`, `.editorconfig`, GitHub Actions CI skeleton, TMDB attribution (required by TMDB terms), mock-fixture testing rule (no live key in CI), unsigned-`.exe`/SmartScreen caveat documented in `07-packaging-and-releases.md`.
  - Next: Sprint 1 — Tauri+Vite scaffold; exit = `npm run tauri build` produces a launchable `.exe`.

## 2026-12-15 — Sprint 0 (cont.): Sprint 1 scope locked
- **Status:** Planned
- **Plan/Scope:** Sprint 1: Tauri v2 + Vite/TS scaffold, window/app shell, Settings modal shell (token input, stored Rust-side Sprint 2), CI Windows build. Exit: one-click `.exe` builds and launches.
- **Follow-ups:** Confirm WebView2 availability on target machines; decide portable-only vs +NSIS installer in `07-packaging-and-releases.md` when scaffolding.
