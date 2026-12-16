# AGENTS.md — TV Movie Spin

Canonical instructions for AI agents and human contributors. Read this first, then the architecture suite in `docs/architecture/`.

## Project snapshot

- **What:** Standalone Windows `.exe` — a 15-second card-draft loop that picks one curated, high-rated US movie/TV show (zero catalog scrolling).
- **Stack (decided Sprint 0):** Tauri v2 (Rust) + Vanilla TypeScript/Vite + SQLite (`rusqlite`) + TMDB API v3. See `docs/architecture/decisions/`.
- **Deliverable:** One-click portable `.exe` built with `npm run tauri build`, distributed via GitHub Releases.
- **Origin:** `card-draw-us-movie-tv-roulette-blueprint.md` (preserved verbatim — do not edit it; supersede it via ADRs instead).
- **Status:** Sprint 0 (docs + repo) complete; app scaffold is Sprint 1. See `docs/sprint-roadmap.md`.

## Mandatory sprint workflow

Every sprint MUST follow all four phases, in order. Do not skip verification or the worklog.

### 1. Plan + Scope
- Pick the next sprint from `docs/sprint-roadmap.md`; confirm its Goal/Scope/Exit criteria.
- Append a `Planned` entry to `worklog.md` (date, sprint, scope, risks).
- If scope changes mid-sprint, update the roadmap + worklog in the same commit.
- Create branch `sprint/<n>-<slug>` (e.g. `sprint/1-tauri-scaffold`).

### 2. Implement
- Smallest vertical slice that satisfies the sprint scope. No unrelated refactors.
- Follow the architecture suite (`docs/architecture/01`–`08`). Architecture changes require a new ADR in `docs/architecture/decisions/` in the same PR/commit.
- Keep Tauri commands thin: validation in frontend, business rules + DB + network in Rust.
- All TMDB calls go through the Rust client behind a trait/interface so tests use fixtures/mocks — **never require a live key in CI**.
- Update docs (`README`, architecture, roadmap) whenever behavior, config, or commands change.

### 3. Test + Verify
- Run the full test suite and a production build (see `docs/architecture/08-testing-and-quality.md`).
- Manually verify the sprint's Exit criteria (checklist in `docs/sprint-roadmap.md`); record results in `worklog.md`.
- Verify no secrets staged: `git status` + check `.env*`, `*.db`, token/config files are ignored.
- A sprint is not done until `npm run tauri build` produces a working `.exe` (from Sprint 1 onward).

### 4. Commit + Push
- Conventional Commits: `feat(sprint-1): …`, `fix: …`, `docs: …`, `chore: …`, `test: …`.
- Before committing: update `worklog.md` (outcome + verification), `docs/sprint-roadmap.md` (status), and `CHANGELOG.md` (`Unreleased`).
- Push the sprint branch, open a PR (solo maintainer may fast-forward `main` after verifying, but the branch + verification record are still required).
- Tag releases `vX.Y.Z` (SemVer) only at release sprints; attach the `.exe` to a GitHub Release.

## Hard rules

1. **Never commit secrets.** No TMDB keys/tokens, `.env` files, `%LocalAppData%` DBs, or poster caches. `.gitignore` is the backstop, not the strategy — check `git diff --cached` before every commit.
2. **Curation gates are product requirements**, not suggestions: US + `en` only, vote-count floors, quality floor. Relaxation only via the documented single-pass fallback (`04-api-and-tmdb.md`).
3. **Local-first & private:** no telemetry/analytics/accounts. All user data lives in `%LocalAppData%\tv-movie-spin\`.
4. **Drama pitfall:** never offer plain "Drama" as a banishable genre for TV (it would wipe out most prestige TV). See `05-ui-ux-and-game-loop.md`.
5. **No scope creep into a sprint.** Extras go to the roadmap Backlog with a worklog note.

## Planned file map (from Sprint 1)

```
src/                  # Vanilla TS + Vite frontend (screens, card components, API bridge)
src-tauri/            # Rust backend (commands, TMDB client, SQLite, settings)
docs/architecture/    # Architecture suite + ADRs
docs/sprint-roadmap.md
fixtures/tmdb/        # Sanitized TMDB response fixtures for tests (no real keys)
```

## Definition of done (per sprint)

- [ ] Scope implemented; exit criteria verified (tests + manual checklist)
- [ ] `npm run tauri build` succeeds and the `.exe` launches (Sprint 1+)
- [ ] No secrets/data files staged; `.gitignore` covers any new local artifacts
- [ ] `worklog.md`, `docs/sprint-roadmap.md`, `CHANGELOG.md` updated
- [ ] Committed (Conventional Commits) and pushed; PR opened or `main` updated
