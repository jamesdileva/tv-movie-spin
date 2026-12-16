# 08 — Testing & Quality

Golden rule: **CI and contributors must be able to run the full suite with no TMDB key and no network.** All TMDB access sits behind the Rust `TmdbClient` trait (doc 02); tests use sanitized fixtures in `fixtures/tmdb/`.

## Test layers

| Layer | Tooling (planned) | Covers |
|---|---|---|
| Rust unit | `cargo test` | Query builder (gates, era ranges, `without_genres`), page-cap math, fallback-relaxation trigger, genre-label→ID mapping (Drama pitfall), season/runtime filters |
| Rust integration | `cargo test` + temp SQLite | Schema migrations, cache upsert/TTL, history exclusion (watched/vetoed never re-dealt), settings/token persistence (fake token) |
| Contract/fixture | `cargo test` | `discover`, `watch/providers`, `videos` responses parsed from sanitized JSON fixtures — no live calls |
| Frontend unit | Vitest (Sprint 1+) | Game-loop state machine, banish selection rules (2–3), mulligan-once rule, modifier compatibility, bridge DTO handling |
| E2E (mocked) | Tauri/WebDriver or Playwright-driven web build vs mock bridge (Sprint 7+) | Full loop: controls → banish → draw 3 → flip → providers shown → save/veto persisted — all against fixtures |
| Manual checklist | Roadmap exit criteria | Visual/animation feel, keyboard-only play, reduced-motion, offline/no-token states, clean-profile first run |

## Per-sprint verification (mirrors `AGENTS.md`)

1. `cargo test` + `cargo clippy` (deny warnings) + `cargo fmt --check`
2. `npm test` (Vitest) + `npm run build` (typecheck via `tsc`)
3. `npm run tauri build` → launch the `.exe`, walk the sprint's exit-criteria checklist
4. `git status` / `git diff --cached` — confirm no `.env*`, `*.db`, caches, or token files staged
5. Record exact commands + outcomes in `worklog.md`

## Fixtures policy

- Capture real TMDB responses once (dev machine, personal token), then **sanitize**: strip nothing secret exists in responses, but never commit tokens/URLs with keys; keep only fields the app uses; trim to minimal representative payloads (1–2 pages of `discover`, one providers payload per media type, one videos payload).
- Fixtures must include edge cases: empty results (`total_pages: 0`), a Drama-tagged prestige TV entry (regression guard for doc 05), a title with no US `flatrate` providers, and a 429-shaped error body.

## Quality gates

- Rust: `rustfmt`, `clippy -D warnings`. Frontend: ESLint + Prettier + strict TS (`tsc --noEmit` in build). EditorConfig at repo root.
- No secrets in history: pre-commit eyeball of `git diff --cached` (solo project; `gitleaks`/`trufflehog` optional upgrade in backlog).
- Performance smoke (Sprint 7+): cached draw `< 50 ms` perceived; animations transform/opacity-only; cold `.exe` launch documented in worklog.
- Accessibility spot-checks per UI sprint: keyboard-only completion of the loop, focus visibility, reduced-motion pass.
