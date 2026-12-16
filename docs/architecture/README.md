# Architecture Suite — TV Movie Spin

| # | Doc | Covers |
|---|---|---|
| 01 | [Overview](01-overview.md) | Product, goals/non-goals, principles, decisions at a glance |
| 02 | [System design](02-system-design.md) | Tauri layers, modules, Tauri commands, data flow |
| 03 | [Data model](03-data-model.md) | SQLite schema, migrations, cache policy, local paths |
| 04 | [API & TMDB](04-api-and-tmdb.md) | Discover query builder, curation gates, page randomization, fallback relaxation, providers, errors |
| 05 | [UI/UX & game loop](05-ui-ux-and-game-loop.md) | Screens, 4-step loop state machine, genre cards (Drama pitfall), modifiers, mulligan, accessibility |
| 06 | [Security & config](06-security-and-config.md) | Token handling, storage, Tauri capabilities/CSP, privacy |
| 07 | [Packaging & releases](07-packaging-and-releases.md) | One-click `.exe`, bundlers, versioning, GitHub Releases, signing caveat |
| 08 | [Testing & quality](08-testing-and-quality.md) | Unit/integration/e2e strategy, fixtures (no live key in CI), lint/format, manual checklists |

Decisions (ADRs): [`decisions/`](decisions/) — append-only; supersede, never edit history.
Sprint plan: [`../sprint-roadmap.md`](../sprint-roadmap.md). Origin: [`../../card-draw-us-movie-tv-roulette-blueprint.md`](../../card-draw-us-movie-tv-roulette-blueprint.md) (verbatim idea doc).
