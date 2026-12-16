# 07 — Packaging & Releases (the one-click `.exe`)

## Build

```powershell
npm install
npm run tauri build   # Sprint 1+ exit criterion: produces a launchable .exe
```

Tauri v2 bundler output (Windows): portable `.exe` under `src-tauri/target/release/` plus optional installers under `target/release/bundle/` (`nsis` setup `.exe`, `msi`). **Primary deliverable = portable single `.exe`** (download → double-click → play, no install/admin). NSIS installer is a secondary artifact if bundling proves clean; never the sole path.

## Runtime prerequisites

- **WebView2 Runtime** (Edge): preinstalled on Windows 11; Sprint 1 must verify behavior on a clean Windows 10 profile and, if needed, ship Tauri's WebView2 bootstrapper with the installer (portable `.exe` docs must state the requirement + link). Record the outcome in `worklog.md`.
- No other installed dependencies; DB/cache live in `%LocalAppData%\tv-movie-spin\` (created on first run). Target size ~5–8 MB, ~30–40 MB RAM open / 0 MB closed (blueprint estimate — verify in Sprint 8 smoke test).

## Signing caveat ⚠️

An **unsigned** `.exe` triggers Windows SmartScreen ("unknown publisher") on first run. For a personal/GitHub-Releases distribution this is acceptable if documented (user clicks *More info → Run anyway*; hashes published per release). Code signing (e.g. an EV/OV cert or Azure Trusted Signing) is a post-V1 decision — track cost/identity needs in the roadmap backlog; never fake-sign or bundle a third party's cert.

## Versioning & releases

- **SemVer** (`CHANGELOG.md`): `vX.Y.Z`, tags match versions. Bump only at release sprints (roadmap Sprint 8 = V1.0.0).
- Release flow: `sprint/8-release` branch → verify full checklist (doc 08) → bump version in `package.json`/`tauri.conf.json`/`Cargo.toml` → tag `vX.Y.Z` → GitHub Release with `tv-movie-spin-vX.Y.Z-portable.exe` (+ optional NSIS setup) and SHA-256 checksums, changelog notes copied from `CHANGELOG.md`.
- CI: `.github/workflows/ci.yml` — docs-check on every push; Windows build job (manual until Sprint 1 paths exist, then on version tags) uploads the `.exe` artifact. **CI never needs a TMDB key** (fixtures/mocks, doc 08).
- Post-release smoke test: fresh user profile/VM → launch portable exe → paste test token → complete one full draw → confirm data folder created. Record in `worklog.md`.

## Distribution rules

- Releases attach binaries only — never `.env`, DBs, poster caches, or token/config files (`.gitignore` + pre-commit `git status` check in `AGENTS.md`).
- The portable `.exe` must run from any folder (e.g. Desktop/Downloads) with no install step; first-run token prompt is expected behavior, documented in `README.md`.
