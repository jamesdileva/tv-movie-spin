# Security Policy

## Supported versions

| Version | Supported |
|---|---|
| Latest GitHub Release | ✅ |
| Older releases / `main` docs | ❌ (upgrade to latest) |

## Reporting a vulnerability

Please do **not** open a public issue for security problems.
Use GitHub **Private vulnerability reporting** on this repository
(Security → Report a vulnerability), or open a minimal public issue asking for a private contact channel.

Include: affected version, OS, steps to reproduce, and impact. Expect an acknowledgement within a few days (solo-maintainer project).

## Handling of secrets (product design)

- The TMDB Read Access Token is **user-supplied** (Settings modal), stored only in the local app data directory (`%LocalAppData%\tv-movie-spin\`), never committed to git, never logged, and only sent to TMDB over HTTPS by the Rust backend.
- The frontend must never persist the token in `localStorage`/web storage.
- No telemetry, analytics, accounts, ads, or background services. All user data (history, cache) stays on the local machine.
- If you share a debug log or database for a bug report, remove the token/config first. See `docs/architecture/06-security-and-config.md`.

## Scope note

This is a local-first desktop app with no server component. Threats are primarily: leaked API tokens, malicious poster/cache data, and supply-chain (npm/Cargo) dependencies — pinned and reviewed per sprint.
