# Sprint Roadmap — TV Movie Spin

Every sprint follows the mandatory workflow in `AGENTS.md`:
**1 Plan + Scope → 2 Implement → 3 Test + Verify → 4 Commit + Push**, with a `worklog.md` entry per phase transition and `CHANGELOG.md` updated before commit. Branch per sprint: `sprint/<n>-<slug>`.

Blueprint phase mapping: **V1 (MVP)** = Sprints 1–5 + 8 release · **V2** = Sprints 6–7 · **V3** = backlog.

| Sprint | Name | Status |
|---|---|---|
| 0 | Docs, architecture suite & repo setup | ✅ Done (2026-12-15) |
| 1 | Tauri + Vite scaffold → one-click `.exe` | ✅ Done (2026-12-16) |
| 2 | TMDB client, curation gates, SQLite, Settings/token | ✅ Done (2026-12-16) |
| 3 | Core loop UI: controls + Banish hand | ✅ Done (2026-12-16) |
| 4 | Mystery draw (3 clue cards) + fallback relaxation | ✅ Done (2026-12-16) |
| 5 | Reveal: poster/hook/trailer/providers, mulligan, history | ✅ Done (2026-12-16) |
| 6 | Wildcard modifiers | ✅ Done (2026-12-16) |
| 7 | Polish, accessibility, offline/error states, performance | ✅ Done (2026-12-16) |
| 8 | V1.0 release: packaging, GitHub Release, smoke test | ✅ Done (2026-12-16) — v1.0.0 |
| — | Backlog (V2/V3 extras) | 🧊 Parked |

---

## Sprint 0 — Docs, architecture suite & repo setup ✅
- **Goal:** Repo, docs, decisions, and workflow ready before any code.
- **Scope:** `docs/architecture/01–08` + ADRs 0001/0002, this roadmap, `AGENTS.md`, `README.md`, `worklog.md`, `.gitignore`, `LICENSE` (MIT), `SECURITY.md`, `CHANGELOG.md`, `.env.example`, CI skeleton; public GitHub repo `tv-movie-spin`.
- **Exit criteria:** All files present & linked; decisions recorded (Tauri v2 + vanilla TS, user token, public/MIT); first commit pushed. **Met 2026-12-15.**

## Sprint 1 — Tauri + Vite scaffold → one-click `.exe` ✅
- **Goal:** Prove the deliverable shape before features.
- **Scope:** `npm create tauri-app` (vanilla-ts), single window app shell (top bar placeholder, TMDB attribution footer, Settings gear stub), ESLint/Prettier/Vitest + `cargo fmt/clippy` wiring, CI Windows build job activated on app paths/tags. Verify WebView2 assumption on cleanest available profile.
- **Out of scope:** TMDB calls, SQLite schema, game logic.
- **Exit criteria:** `npm run tauri build` succeeds; portable `.exe` launches, shows shell, closes cleanly; tests/lint commands run green; worklog records exe size + WebView2 finding. **Met 2026-12-16:** portable exe 4.06 MiB + NSIS setup 1.30 MiB; launched from a foreign folder, window titled "TV Movie Spin", graceful close; WebView2 `158.0.4370.61` present on dev machine (clean-profile check deferred to Sprint 8 smoke test); ESLint/typecheck/Vitest (2 tests), `cargo fmt --check`/`clippy -D warnings`/`cargo test` (1 test), `npm audit` clean.

## Sprint 2 — TMDB client, curation gates, SQLite, Settings/token ✅
- **Goal:** Data layer end-to-end (headless-verifiable), token UX shell.
- **Scope:** Rust `TmdbClient` trait + `reqwest` impl; discover query builder with hard gates (US+`en`, vote floors, quality floor, era, `without_genres`); smart page randomization; SQLite schema/migrations/cache/history (docs 03–04); Settings modal: paste token → Rust validates + persists (doc 06); `fixtures/tmdb/` sanitized responses + unit/integration tests (no live key in CI).
- **Exit criteria:** `cargo test` green incl. query-builder, migration, history-exclusion tests; manual: paste token, run a debug draw command, see 3 gated titles cached locally; no token anywhere in git/logs. **Met 2026-12-16 (headless):** 24 Rust tests green (query gates, wiremock HTTP incl. Bearer/401-no-leak, migrations, history exclusion, fallback relaxation, both-format draw); 7 frontend tests green; `.exe` (8.46 MiB portable / 3.16 MiB NSIS) launches and creates `%LocalAppData%\tv-movie-spin\roulette.db` (`user_version=1`, schema verified externally). Real-token manual run via Settings → "Debug: draw 3 titles" is the maintainer's 1-minute check (agent never receives a token).

## Sprint 3 — Core loop UI: controls + Banish hand ✅
- **Goal:** Playable first half of the loop against the real (cached) data layer.
- **Scope:** Top controls (format/era/runtime-cap with TV-disable rule); 5-card Banish hand with genre mapping incl. **Drama pitfall rule** (doc 05); banish 2–3 selection, burn animation, `without_genres` wired to Sprint 2 draw.
- **Exit criteria:** Banishing Horror visibly excludes horror from drawn pools (verify via cached titles); keyboard-only banish works; reduced-motion respected; frontend tests for selection rules green. **Met 2026-12-16:** `genreIdsForBanished("movie", ["horror"…])` contains 27 (unit-tested) and draw tests prove `without_genres` reaches TMDB requests; runtime cap enforced in draw service (27 Rust tests); 16 frontend tests green incl. selection rules; UIA smoke test: 5 cards dealt → confirm disabled → 2 toggled → confirm enabled → Rust draw invoked (no-token error shown). Reduced-motion handled by the global CSS rule (full a11y pass Sprint 7).

## Sprint 4 — Mystery draw (3 clue cards) + fallback relaxation ✅
- **Goal:** The signature face-down draw.
- **Scope:** Draw command returning 3 distinct clue DTOs (year • genres • rating • runtime/seasons, no title/poster); face-down card UI + deal animation; single-pass fallback relaxation with "Expanded pool" badge; empty/error states (no token, offline, zero results).
- **Exit criteria:** Full flow controls→banish→3 clue cards works live; forced narrow-filter case (e.g. 90s + Horror + Crowd-Pleaser-scale floors) either relaxes with badge or explains itself — never a dead screen or silent foreign/low-quality filler. **Met live 2026-12-16** with the maintainer's saved token (UI-only verification, token file never read by agent): default Both draw and narrow Movies/90s-&-Older/Under-2-Hours/Horror-banished draw both dealt 3 clue cards honoring every filter (runtimes 110–118 min, years ≤1999, no Horror genres); fallback unit-tested (Sprint 2) + badge wiring verified. Two live-found defects fixed in-sprint: `[hidden]` CSS override making the badge always-visible, and page-1 popularity bias (now gathers+shuffles a ~60-title raw pool across random pages before evaluating, per doc 04).

## Sprint 5 — Reveal, providers, mulligan, history actions (→ V1 feature-complete) ✅
- **Goal:** Complete the loop; the pick you watch.
- **Scope:** Flip reveal (poster via local cache, title, 2-sentence hook, YouTube trailer link, US `flatrate` provider badges); **1 Mulligan** rule (only when first pick already seen); Watched/Veto/Save actions persisted to `user_history` and enforced in subsequent draws; poster placeholder/offline fallbacks.
- **Exit criteria:** End-to-end loop on the built `.exe`: draw → flip → providers correct vs TMDB → mark watched → confirm it never re-deals; mulligan spends exactly once; fixtures cover no-providers + seen-title cases. **Met live 2026-12-16** (maintainer's token, UI-only): flip → poster (disk-cached) + 2-sentence hook + US provider badges (HBO Max / Paramount+ channels / Prime Video etc.) + YouTube trailer opens externally; Mulligan spent exactly once (first card dead, button gone, second flip commits); Watch recorded `watched` and Save recorded `saved` in SQLite (verified externally), watched titles excluded by the draw service (unit-proven). Fixtures cover US-flatrate, rent/buy-only (no badges), and trailer-over-teaser/Vimeo selection.

## Sprint 6 — Wildcard modifiers (V2) ✅
- **Goal:** Deal 2, play 0–1 modifiers that reshape the pool.
- **Scope:** *Critics' Darling* (8.0+), *Easy Binge* TV ≤ 3 seasons, *Tight Pacing* ≤ 115 min, *Crowd Pleaser* 5,000+ votes; format-compatibility filtering of dealt cards; UI deal/play affordances.
- **Exit criteria:** Each modifier demonstrably changes the draw (assert via cached candidate sets in tests + manual spot-check); incompatible modifiers never dealt; combined with banishes still yields graceful fallback. **Met 2026-12-16:** 44 Rust tests incl. per-modifier draw filtering (8.0+ only, 5000+ votes only, seasons 1–3 only, ≤115 min incl. boundary) + unknown-modifier rejection; 34 frontend tests incl. compatibility pools; live spot-check: Movies format dealt Critics' Darling + Tight Pacing (no Easy Binge), played Critics' Darling with Sci-Fi/Action banished → all 3 drawn movies ≥8.0 (8.3/8.6/8.0) with no banished genres.

## Sprint 7 — Polish, accessibility, performance (V2) ✅
- **Goal:** 60 fps feel + finish-line robustness.
- **Scope:** Animation pass (flip/tilt/burn timing, transform/opacity only), hover tilt, reduced-motion + full keyboard play + focus/ARIA polish, cache TTL/refresh behavior, offline-from-cache draws, error-copy pass, loading/empty states audit, mocked E2E full-loop test.
- **Exit criteria:** Keyboard-only full loop verified; reduced-motion verified; cached-draw responsiveness spot-checked & logged; E2E (mock) green in CI/local. **Met 2026-12-16:** offline cache fallback + 30-day reveal TTL implemented/tested (49 Rust tests incl. full mocked loop draw→reveal→watched→redraw-excludes); focus lands on first wildcard card, first mystery card, and reveal title (UIA-verified live); reduced-motion neutralizes deal delays; warm launch ≈0.5 s to window (3.7 s cold first-run), network draw ≈1.9 s, reveal ≈0.8 s (live measurements). Sprint 8's separate final audit gate (verification + icon + release) follows — not a second feature-polish pass.

## Sprint 8 — V1.0 release (+ final polish pass & audit) ✅
- **Goal:** One-click `.exe` in users' hands.
- **Scope:** **Final polish pass + audit first** (maintainer-requested gate, 2026-12-16): full-code audit (dead code, TODOs, `unwrap`/error paths), dependency audit (`cargo audit`/`npm audit`, lockfile freshness), security re-check (token handling, CSP/capabilities, no secrets in history), accessibility + performance pass (keyboard-only loop, reduced motion, cold-launch/cache timings), docs audit (links, README accuracy, architecture-vs-code drift), custom app icon. Then final packaging (portable `.exe` primary; NSIS installer if clean), version bump to `1.0.0` everywhere, `CHANGELOG.md` release section, README screenshots/GIF + SmartScreen/WebView2/token notes, CI tag-triggered release build, GitHub Release `v1.0.0` with exe + SHA-256 sums.
- **Exit criteria:** Polish/audit checklist completed and recorded in `worklog.md` (findings fixed or explicitly deferred to backlog); clean-profile smoke test (launch → token → full draw → history exclusion); release assets verified downloadable; no secrets/local data in repo or release assets.

## Backlog (scope changes require roadmap + worklog update per `AGENTS.md`)
- **V3 Offline pre-warm:** one click caches top ~1,000 US movies/TV locally for zero-internet play (blueprint V3).
- Export/import history (JSON/CSV); "clear history / reset app" button.
- Saved-title exclusion toggle; second-mulligan house rule setting.
- Code-signing decision (cert cost/identity) for SmartScreen; `gitleaks` pre-commit scans.
- Era two-handle year slider (only if select proves limiting); additional locales/origins (explicitly out of V1 curation scope — requires ADR).
