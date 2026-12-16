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

## 2026-12-16 — Sprint 8: V1.0 release (+ final polish pass & audit)
- **Status:** Verified — shipped v1.0.0
- **Plan/Scope:** Branch `sprint/8-release-v1`. Maintainer-requested final audit gate before tagging: dependency audits (npm + cargo), dead-code/TODO/`unwrap` scan, security re-check (token logging, capabilities, CSP, opener validation), docs-link audit, duplicate-crate review — findings fixed or recorded. Then custom app icon (replacing Tauri template icons), version bump to 1.0.0 everywhere, README screenshot + final size/perf notes, clean-profile smoke test (fresh `LOCALAPPDATA`), production build, tag `v1.0.0`, GitHub Release with portable `.exe` + NSIS setup + SHA-256 sums.
- **Implemented:**
  - Audit findings fixed: `cargo update` cleared all 11 RustSec advisories in transitive deps (rustls/quinn families); custom icon (dark tile, amber spin-ring + play, PIL-generated png/ico set; template Square/Store/icns icons removed, bundle icon list trimmed to the Windows set); version 1.0.0 in package/Cargo/tauri.conf/fallback/UI-agent strings; README screenshot (`docs/images/mystery-draw.png`, cropped app window) + v1.0.0 badge + final verified sizes; sprint-note footer text generalized.
  - Audit record: `npm audit` 0 vulnerabilities; `cargo audit` 0 vulnerabilities after update (3 unmaintained warnings: `zbus*`, Linux D-Bus transitives of the opener plugin, not compiled into the Windows binary); no TODO/FIXME/XXX/HACK anywhere; no `console.*`/`println!`/`dbg!` in production code; production `unwrap/expect` = only the standard Tauri `run().expect(...)` startup line (all other hits are tests); token handling re-verified (no logging, Bearer-only in Rust, capabilities still `core:default` + plugin Rust API only, strict CSP, YouTube-only opener validator); docs links 23 checked / 0 broken; duplicate crates are transitive version splits (incl. dev-only wiremock base64) with no safe unification.
- **Tested/Verified:**
  - Full gate green: Rust **49 tests**, frontend **34 tests**, clippy `-D warnings`, fmt, ESLint, typecheck, Prettier — `npm audit` 0, `cargo audit` 0 vulns.
  - Production build ✅: portable `tv-movie-spin.exe` 8.74 MiB, NSIS setup 3.24 MiB (`TV Movie Spin_1.0.0_x64-setup.exe`).
  - Clean-profile smoke ✅: fresh temp `LOCALAPPDATA` → app launches, creates `tv-movie-spin\roulette.db`, Settings shows "No TMDB token saved yet." — first-run experience verified.
  - Screenshot flow ✅: banish-skip → wildcard → mystery draw captured cropped to the app window for the README.
- **Commit/Push:** branch `sprint/8-release-v1`, `chore(release): v1.0.0 — final audit, custom icon, release packaging` → pushed, fast-forwarded `main`, tagged `v1.0.0`; GitHub Release `v1.0.0` published with portable exe, NSIS setup, and SHA-256 sums.
- **Decisions/Notes/Follow-ups:** Release is **unsigned** (SmartScreen "More info → Run anyway" expected; hashes published) — code-signing remains a backlog decision in `07-packaging-and-releases.md`. Backlog carries history reset/export, pre-warm (V3), and signing. Sprint 7 vs 8 split confirmed in hindsight: 7 hardened features; 8 verified + shipped.

## 2026-12-16 — Sprint 7: Polish & hardening (feature polish)
- **Status:** Verified
- **Plan/Scope:** Branch `sprint/7-polish-hardening`. **Sprint 7 vs 8 clarification (maintainer asked):** Sprint 7 = feature polish/hardening (below); Sprint 8 = final audit gate + icon + release packaging (verification, not new polish features). Both kept.
  - Backend: offline cache fallback (network failure on discover of a pool → draw from local `cached_titles` honoring floors/era/genres/caps/history, flagged `from_cache`); 30-day reveal TTL refresh (`cached_at` via SQL `datetime('now','-30 days')`, best-effort refresh, stale kept on failure).
  - Frontend: focus management (first wildcard card on entering Step 2, first mystery card after deal, reveal title on flip), reduced-motion animation-delay neutralization, hover lift on enabled mystery cards, offline-cache badge.
  - Mocked full-loop E2E service test (draw→reveal→record watched→redraw excludes); launch/draw timing measurements recorded.
- **Implemented:**
  - Backend: `Db::{list_titles_by_media, is_stale}` (+ test-only `set_cached_at`); draw errors now propagate as `TmdbError` internally so only transport failures trigger the per-pool `cached_pool` fallback (same gates/floors/era/genres/caps/history + single vote-halving relaxation, shuffled); `DrawOutcome/MysteryDrawOutcome.from_cache`; reveal refreshes >30-day rows best-effort (fresh cache skips details entirely).
  - Frontend: offline badge (`Offline — showing cached titles`), focus to first wildcard/mystery card and reveal `<h3 tabindex=-1>` after flip, mystery hover lift, deal animations now `backwards` fill (hover transform works after deal) + reduced-motion `animation-delay: 0`.
- **Tested/Verified:**
  - Rust: `cargo test` ✅ **49 passed** — offline fallback filters (2010s+under2h+romance-banish → only the surviving cached movie; unfiltered serves 3 with `from_cache`), full mocked loop (draw→reveal→watched→redraw excludes picked title), TTL fresh-skip + stale-refresh, DB list/stale; clippy `-D warnings` ✅, fmt ✅.
  - Frontend: format/lint/typecheck ✅, Vitest **34 passed** ✅, build ✅.
  - **Live UIA keyboard loop + timings:** launch-to-window 486 ms warm (3,699 ms cold first run after rebuild), genre toggle (AT toggle) → wildcard step focus on first wildcard card → played Crowd Pleaser via Enter → draw 1,914 ms with focus landing on first mystery card → flip via Enter, focus on reveal title (*Raging Bull*, fuboTV badge), reveal 821 ms; offline badge correctly absent online.
- **Commit/Push:** branch `sprint/7-polish-hardening`, `feat(sprint-7): polish & hardening — offline cache, TTL, focus, E2E` → pushed; solo fast-forward `main`.
- **Decisions/Notes/Follow-ups:** Sprint 8 proceeds immediately in the same session per maintainer instruction: final audit gate (deps/security/dead-code/docs) + custom icon + 1.0.0 release.

## 2026-12-16 — Sprint 6: Wildcard modifiers (Step 2)
- **Status:** Verified
- **Plan/Scope:** Branch `sprint/6-wildcards`. Insert Step 2 between banish and mystery draw: deal 2 format-compatible wildcards, play 0–1. Modifiers: Critics' Darling (quality floor 8.0), Easy Binge (TV seasons 1–3, unknown rejected), Tight Pacing (movie runtime ≤115, stacks with top-bar <120 cap), Crowd Pleaser (vote floor 5000; fallback relaxation still only halves the vote floor, quality floor never relaxes). Backend `modifier` on the draw request, validated at the boundary; frontend pure wildcard module mirrors compatibility. Live-verify by playing the dealt wildcard and checking drawn clues obey it.
- **Implemented:**
  - Backend (`draw.rs`): `Modifier` enum + frontend parsing/validation; Critics/Crowd reshape discover floors via `apply_to_params` (relaxation halves vote floor only, quality never relaxes); Easy Binge/Tight Pacing enforced in candidate evaluation alongside the top-bar runtime cap (unknown seasons/runtime rejected under their modifiers); threaded through collect/run/evaluate. Draw-test `FakeClient` now applies param floors like TMDB so tests exercise real filtering.
  - Frontend: `src/state/wildcards.ts` (compatibility pools, Fisher–Yates deal, `togglePlayed` switch/unplay) + Step-2 section dealt after banish confirm/skip (cards show label/blurb/Tap-to-play→Played, focus-preserving in-place toggle, "Draw mystery cards" proceeds with 0–1 played); bridge `DrawRequest.modifier`.
- **Tested/Verified:**
  - Rust: `cargo test` ✅ **44 passed** — per-modifier draws (Critics 8.0+ only incl. fallback staying ≥8.0 with `expanded_pool`, Crowd 5000+ only excluding 4999, Easy Binge seasons {2,5,1,12,3}→{2,1,3}, Tight Pacing 116/130 out, 115 in), params/floor unit tests, unknown modifier rejected; clippy/fmt ✅.
  - Frontend: format/lint/typecheck ✅, Vitest **34 passed** — compatibility (Easy Binge ∉ Movies pool, Tight Pacing ∉ TV pool, any-seed deals), deal integrity, toggle play/switch/unplay.
  - `npm run tauri build` ✅. **Live spot-check (UI Automation + screenshots):** Movies format dealt Critics' Darling + Tight Pacing only (no Easy Binge); played Critics' Darling with Sci-Fi/Action banished → drawn movies rated 8.3/8.6/8.0 (all ≥8.0) with no banished genres — banish+wildcard combined filtering works live.
- **Commit/Push:** branch `sprint/6-wildcards`, `feat(sprint-6): wildcard modifiers Step 2 (deal 2, play 0-1)` → pushed; solo fast-forward `main` per `AGENTS.md`.
- **Decisions/Notes/Follow-ups:** Step numbering is now 1 Banish → 2 Wildcard → 3 Mystery (matches blueprint). Next: Sprint 7 — polish, accessibility, performance, offline/error audit, mocked E2E loop test.

## 2026-12-16 — Sprint 5: Flip & commit (reveal, mulligan, history actions)
- **Status:** Verified
- **Plan/Scope:** Branch `sprint/5-reveal-commit`. Complete the loop: flip a mystery card → reveal poster (Rust-downloaded + disk-cached, data-URL to webview), title, 2-sentence hook, YouTube trailer (opened externally via a host-validated Rust opener command — no shell, JS opener API unused), US `flatrate` provider badges. **1 Mulligan** per draw (first pick becomes unchoosable, flip a second, then lock). **Watch/Save/Veto** recorded via `record_history` command into `user_history` (watched/vetoed already excluded by the draw service). Live-verified through the built app's UI with the maintainer's saved token (token file never read).
- **Implemented:**
  - Backend: `TmdbClient::{watch_providers, trailer_url}` (+ US-flatrate selection, Trailer>Teaser>any-YouTube preference, wiremock tests, `watch_providers_*`/`videos_trailer` fixtures); extended `TmdbDetails` for reveal fallback. New `reveal` service: DB-first lookup → details fallback + cache, best-effort providers (persisted back to cache) + trailer, poster download→`poster-cache/{media}_{id}.jpg`→base64 data URL (validated path, 2 MB cap), `two_sentence_hook`. Commands: `reveal_title`, `record_history`, `open_external` (strict youtube.com/watch URL validator + `tauri-plugin-opener` Rust API; plugin registered, no JS opener permission/shell).
  - Frontend: pure `src/state/reveal.ts` flip/mulligan/commit machine (revealed card blocks others; mulligan clears reveal + kills card so exactly one extra flip; choose locks); mystery cards are now flip `<button>`s (3D inner faces, poster thumb on back, deal classes retained); reveal panel (poster/placeholder, meta, hook, provider badges incl. empty-state, trailer button, Watch/Save/Veto/Mulligan, status lines); bridge `revealTitle`/`recordHistory`/`openTrailer`.
  - Live-found fixes: stage scroll (`overflow-y:auto` + `justify-content:safe center`) so tall reveal content top-aligns instead of clipping; state-machine bug where a second flip after mulligan allowed a third (any revealed card now blocks further flips).
- **Tested/Verified:**
  - Rust: `cargo test` ✅ **38 passed** (providers US-only + rent/buy-none, trailer preference, hook trimming, poster cache hit, reveal cache-hit/miss/failure, strict YouTube URL validation), clippy `-D warnings` ✅, fmt ✅.
  - Frontend: format/lint/typecheck ✅, Vitest **28 passed** (flip machine: first/second flip gating, mulligan-once + dead card, choose-locks, bridge reveal/history/trailer args).
  - `npm run tauri build` ✅. **Live end-to-end (maintainer token, UI Automation via keyboard activation):** Run 1 flipped *Evil Dead Burn* — real poster, 2-sentence hook, HBO Max badges, trailer opened YouTube externally, Watch → "Locked in"; Run 2 flipped *The Godfather* (Paramount+/fuboTV badges) → Mulligan spent (button disappears, status confirms, first card dead) → flipped *Criminal Minds* (Prime Video/Disney+/Hulu badges) → Save → "Saved for later"; trailer opened. DB verified externally: history rows `watched Evil Dead Burn`, `saved Criminal Minds`; provider lists persisted per title; 3 poster files in `poster-cache/`. (Automated test picks are now in the maintainer's real history — watched title excluded from future draws as designed.)
- **Commit/Push:** branch `sprint/5-reveal-commit`, `feat(sprint-5): flip & commit — reveal, mulligan, history actions` → pushed; solo fast-forward `main` per `AGENTS.md`.
- **Decisions/Notes/Follow-ups:** Reveal is DB-first (draws cache titles) with details-endpoint fallback; providers/trailer/poster failures degrade to empty/placeholder, never block the reveal. Next: Sprint 6 — wildcard modifiers (Critics' Darling, Easy Binge, Tight Pacing, Crowd Pleaser) inserted between banish and mystery draw.

## 2026-12-16 — Sprint 4: Mystery draw (3 face-down clue cards)
- **Status:** Verified
- **Plan/Scope:** Branch `sprint/4-mystery-draw`. Replace the Sprint 3 pool-check readout with the face-down mystery draw: new Rust `draw_mystery` command returning clue-only DTOs (`tmdb_id`, `media_type`, `release_year`, `genre_ids`, `vote_average`, `runtime_or_seasons` — structurally no title/overview/poster for the frontend), face-down card UI with staggered deal animation (reduced-motion safe), expanded-pool badge, loading/empty/error states (incl. no-token). Flip/reveal is Sprint 5. Maintainer has saved a TMDB token on this machine — live verification runs through the built app's UI only; the agent never reads the token/config file.
- **Implemented:**
  - Backend: `draw_mystery` command + `MysteryClue`/`MysteryDrawOutcome` DTOs (`commands.rs`, handler in `lib.rs`; old `draw_titles` command removed). Draw service now gathers a raw pool (page 1 + shuffled pages to ~60 titles, deduped/excluded), shuffles it, then evaluates (details + runtime cap) — fixing the page-1 popularity bias found live (same 2026 movie led consecutive draws).
  - Frontend: `src/state/mystery.ts` (per-media genre name tables, `formatClueLines` → year/genres/rating/runtime-or-seasons with fallbacks); Step-3 mystery section replaces pool-check (face-down cards, `deal-1/2/3` staggered animation classes — no inline styles, CSP-safe — expanded badge, loading/only-N/match-count status, error line, Start over). Bridge `drawTitles`→`drawMystery` with clue types.
  - Live-found bugfix: global `[hidden] { display:none !important }` — `.expanded-badge`'s author `display:inline-block` was overriding the `hidden` attribute, showing the badge on every draw.
- **Tested/Verified:**
  - Rust: `cargo test` ✅ **29 passed** (new: clue serialization contains no title/poster/overview keys; multi-page gather across pages 1–3), clippy `-D warnings` ✅, fmt ✅.
  - Frontend: format/lint/typecheck ✅, Vitest **20 passed** (new mystery genre-label/clue-line tests), build ✅.
  - `npm run tauri build` ✅. **Live UI verification with the maintainer's saved token** (UI Automation + screenshots, temp only): default Both draw dealt 3 clue cards (confirm flow intact, no token error); narrow case via UIA combo selection — Movies + 90s & Older + Under 2 Hours, banished Horror+Mystery from a dealt 5-card hand (screenshot-verified) — dealt 3 movies ≤1999 (1999/1986/1984), all <120 min (113/110/118), zero Horror genres; expanded badge correctly hidden when fallback unused. Earlier same-day draw had shown the always-visible-badge bug, now fixed.
- **Commit/Push:** branch `sprint/4-mystery-draw`, `feat(sprint-4): face-down mystery draw with clue-only cards` → pushed; solo fast-forward `main` per `AGENTS.md`.
- **Decisions/Notes/Follow-ups:** Genre display names resolved in the frontend per media type (movie/TV name tables differ). Sprint 8 polish+audit gate stands. Note live clue variety: long-running TV (e.g. 38-season animated) can appear under current gates — Easy Binge wildcard (Sprint 6) caps seasons ≤3. Next: Sprint 5 — flip & commit (poster/hook/trailer/providers, 1 mulligan, watched/veto/save).

## 2026-12-16 — Sprint 3: Controls + Banish hand (first half of the loop)
- **Status:** Verified
- **Plan/Scope:** Branch `sprint/3-controls-banish`. Enable top controls (format/era/runtime-cap; runtime auto-disabled for TV-only); 5-card Banish hand with per-media TMDB genre mapping (movie/TV genre IDs differ — e.g. Sci-Fi 878 vs 10765; plain Drama 18 never offered, Romance/Melodrama movies-only, Horror movies-only since TV has no Horror genre id); banish 2–3 (+ explicit skip), burn animation, keyboard-native buttons, reduced-motion respected; `without_genres` wired into the Sprint 2 draw. Runtime cap enforced in the draw service via details (`<120 min`, movies; unknown runtime rejected under the cap) so the control is functional, not decorative. Sprint 2 debug button replaced by a pool-check readout after banishing (mystery cards are Sprint 4). Maintainer will save their own TMDB token later (how-to added to `README.md`); verification stays headless (state-machine tests + fake-client draw tests + build/smoke).
- **Implemented:**
  - `src/state/genres.ts` (+ tests): per-media genre pool (8 movie / 6 TV / 8 both cards), `eligibleGenreCards`, `dealBanishHand` (Fisher–Yates, injectable RNG), `toggleBanished` (caps at 3), `canConfirmBanish` (2–3), `genreIdsForBanished`, `isRuntimeCapDisabled`. Plain Drama (18) never appears in any ID list for any format.
  - UI (`index.html`/`src/main.ts`/`src/styles.css`): controls enabled with real values (`both|movie|tv`, era strings matching the Rust parser, `any|under2h`); format change re-deals and disables+resets runtime for TV-only; Step-1 section with 5 native `<button class=genre-card aria-pressed>` cards (in-place toggle preserves focus for keyboard play), banish burn styling (opacity/tilt/strikethrough, transform/opacity only), Skip + confirm (disabled until 2–3), pool-check panel listing drawn titles or the Rust error (e.g. no-token), Start-over resets. Sprint 2 debug button/output and Sprint 1 placeholder cards removed; dead CSS cleaned.
  - Backend (`draw.rs`): `RuntimeCap` (`Any` / `Under2Hours` <120) parsed + validated at the boundary; collection now evaluates each candidate's details during the pass and rejects over-cap/unknown-runtime movies under the cap (TV unaffected); accepted candidates carry details into caching (no second fetch). Rejected titles stay in `seen` across the relaxed pass.
  - Docs: doc 05 genre mapping corrected to per-media IDs; `README.md` TMDB-token section expanded to a 4-step how-to with a "never paste token into chat/issues" warning; Sprint 8 scope amended with the maintainer-requested final polish+audit gate.
- **Tested/Verified:**
  - Rust: `cargo test` ✅ **27 passed** (3 new: under-2h rejects 150 min / unknown / exactly-120 and keeps 90/119/100 with only accepted titles cached; TV ignores cap; bogus cap rejected), `clippy -D warnings` ✅, `fmt --check` ✅.
  - Frontend: `format`/`lint`/`typecheck` ✅, Vitest **16 passed** (9 new genre/selection tests: Drama-18 absence, movies-only cards, per-media IDs, Horror banish → `[27,35]`, hand integrity, TV never deals movies-only, toggle cap, confirm window, runtime-disable rule).
  - `npm run tauri build` ✅ (portable 8.46 MiB class / NSIS 3.16 MiB). Launch + **UI Automation smoke** ✅ (no token/env token present): window lists 5 genre cards + Skip + disabled confirm; toggling 2 cards via UIA TogglePattern enables confirm; invoking confirm reaches Rust `draw_titles` and displays "No TMDB token saved yet. Open Settings…" in the pool check; graceful close. Keyboard path is native button semantics (Tab/Enter/Space) + same toggle code path.
- **Commit/Push:** branch `sprint/3-controls-banish`, `feat(sprint-3): top controls + banish hand wired to draw` → pushed; solo fast-forward `main` per `AGENTS.md`.
- **Decisions/Notes/Follow-ups:** Maintainer requested an explicit **final polish pass + audit** at the end — added as a Sprint 8 exit gate in the roadmap (before the V1.0 tag), on top of Sprint 7 polish. Maintainer will obtain/save a TMDB token separately (README steps); with a token saved, pool check shows live gated titles (and Horror banishes visibly change the pool). Next: Sprint 4 — 3 face-down mystery clue cards replacing the pool-check readout.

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
