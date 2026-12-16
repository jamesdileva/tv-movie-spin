# ADR 0001 — Tauri v2 + Vanilla TypeScript/Vite

- **Status:** Accepted (Sprint 0, 2026-12-15)
- **Deciders:** Maintainer (confirmed interactively) — criterion stated by maintainer: *"whatever makes it a one click .exe"*

## Context

The blueprint's two stacks: (A) Tauri v2 (Rust + web frontend, ~5–8 MB exe, best 60 fps CSS 3D card animations) vs (B) .NET WPF/WinUI single-file exe. Maintainer environment has Rust 1.98, Node 24, and .NET 10 available.

## Decision

**Tauri v2 + Vanilla TypeScript + Vite + `rusqlite` SQLite.**

## Rationale

- Smallest one-click portable `.exe` aligned with the blueprint target; WebView2 is built into modern Windows.
- Card game feel (3D flips, hover tilt, banish burn) is native CSS territory; hand-rolled vanilla TS keeps bundle/tooling minimal for a single-screen app — no framework lock-in.
- Rust backend gives a single, testable home for TMDB+SQLite+token logic (docs 02/04/06), with fixtures replacing live calls in CI.

## Alternatives rejected

- **.NET 10 WPF/WinUI:** viable fallback (native, familiar), but self-contained exe is far larger and card-animation work is harder. Revisit only if WebView2 distribution becomes a blocker.
- **React/Svelte:** component ergonomics, but unnecessary tooling/bundle for this scope; vanilla TS suffices, migration path remains open.
- **Electron / PySide:** heavyweight runtimes for a 5 MB-class utility.

## Consequences

Sprint 1 must prove: `npm run tauri build` yields a launchable portable `.exe`, WebView2 assumption documented (doc 07), scaffold kept minimal (no extra plugins without an ADR note).
