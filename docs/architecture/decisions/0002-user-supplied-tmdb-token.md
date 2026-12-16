# ADR 0002 — User-supplied TMDB token (no bundled key)

- **Status:** Accepted (Sprint 0, 2026-12-15)

## Context

The blueprint (§6.3) flags the pitfall: hardcoding a personal TMDB key in a distributed `.exe` leaks it (extractable from the binary) and subjects the owner's key to everyone else's rate limits/abuse. This repo and its releases are **public**.

## Decision

The app ships **without any key**. On first run the user pastes their own free TMDB Read Access Token in Settings; it is stored locally (`%LocalAppData%\tv-movie-spin\`, doc 06), used only by the Rust backend over HTTPS, and never logged or committed.

## Alternatives rejected

- **Bundled/obfuscated personal key:** obfuscation is not protection for a public binary; rejected for public releases. (A private local build may still `.env`-inject a key for dev — that path is documented in doc 06 and remains gitignored.)
- **Server-side proxy:** violates local-first/no-server design and creates a key-hosting liability.

## Consequences

- First-run friction is mitigated by clear Settings UX + help link (Sprint 2/5), and by making the rest of the app (tests, CI, docs) key-free via fixtures.
- `README.md` must prominently tell users a free token is required and where to get one.
