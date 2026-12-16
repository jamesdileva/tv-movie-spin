# Changelog

All notable changes to TV Movie Spin are documented here.
Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [SemVer](https://semver.org/).

## [Unreleased]

### Added
- Sprint 1: Tauri v2 + Vite vanilla-TS scaffold — single-window app shell (top-bar placeholders for format/era/runtime, Settings modal stub with disabled TMDB token input, TMDB attribution footer), Rust `app_info` bridge command, strict CSP, least-privilege Tauri capability (`core:default` only; no opener/shell plugin). `npm run tauri build` produces a portable `.exe` (~4.1 MiB) and NSIS setup `.exe` (~1.3 MiB). Tooling wired: ESLint, Prettier (code files), Vitest, `cargo fmt`/`clippy -D warnings`; `npm audit` clean (Vitest upgraded past dev-only advisories). CI `build-exe` job now runs the full Windows gate on `main`/`sprint/**`/tags `v*`.
- Sprint 0: architecture suite (`docs/architecture/01`–`08`), ADRs, sprint roadmap, `AGENTS.md` sprint workflow, `README.md`, `worklog.md`, MIT `LICENSE`, `SECURITY.md`, `.gitignore`, `.env.example`, GitHub Actions CI skeleton. No app code yet — scaffold is Sprint 1.

<!-- Release sprints add entries like:
## [1.0.0] - YYYY-MM-DD
### Added
- ...
-->
