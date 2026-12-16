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
