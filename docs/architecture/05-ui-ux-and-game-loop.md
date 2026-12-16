# 05 — UI/UX & Game Loop

Single window, zero-scroll home screen. The loop *is* the interface; there is no catalogue to browse.

## Top control bar (exactly 3 controls)

1. **Format:** `Movies | TV Shows | Both`
2. **Era:** `All Eras | 2020s | 2010s | 2000s | 90s & Older` (compact select; two-handle slider only if usability testing demands it)
3. **Runtime cap:** `Any Length | Under 2 Hours` — auto-disabled (visually + logically) when TV is selected

Plus one small logo/footer area: TMDB attribution text and a Settings gear (token entry, doc 06).

## The 4-step loop (state machine)

`idle → banish → (optional wildcard) → mystery-draw → reveal → commit`

1. **Banish hand:** deal 5 random genre/vibe cards from the enabled pool; user banishes 2–3 (click toggles; burn/dissolve animation). Banished genre IDs → `without_genres`. "Deal" confirms (require ≥ 2 banished, ≤ 3; allow explicit "banish none" via a skip affordance so one-tap returning users aren't trapped).
2. **Wildcards:** deal 2, play 0–1 (playing one dismisses the other). Modifiers: *Critics' Darling* (`vote_average ≥ 8.0`), *Easy Binge* TV seasons `1–3`, *Tight Pacing* movie runtime `≤ 115 min`, *Crowd Pleaser* `vote_count ≥ 5000`. Incompatible cards for the current format (e.g. Easy Binge on Movies-only) are not dealt.
3. **Mystery draw:** 3 face-down cards; backs show **only** clues — release year • genres • TMDB rating • runtime/seasons. No title/poster until flip.
4. **Flip & commit:** flip one → poster, title, 2-sentence hook, trailer link, US streaming badges (`flatrate`). Actions: **Watch** (marks watched/saved per chosen verb), **Veto** (never deal again), **Mulligan (1)** — flip a second card only if the first is already-seen; after the mulligan the pick locks. "Play again" returns to idle with history exclusion applied.

## Genre-card pool & the Drama pitfall ⚠️

Enabled banish pool (user-facing labels → per-media TMDB genre IDs; TMDB movie/TV genre tables differ, e.g. Sci-Fi is 878 for movies but 10765 for TV): Sci-Fi (878 / 10765), Crime/Thriller (80+53 / 80), Comedy (35 / 35), Action/Adventure (28+12 / 10759), Horror (27 / — TV has no Horror genre ID, movies-only card), Animated (16 / 16), Mystery (9648 / 9648), Romance/Melodrama (10749 / — movies-only). Single source of truth: `src/state/genres.ts` (Sprint 3).

**Never offer plain `Drama (18)` for TV.** ~80% of prestige US TV (Breaking Bad, Severance, The Last of Us) carries Drama alongside another genre; banishing Drama would wipe out most good TV. Drama appears only as "Romance/Melodrama" (movies-oriented), and the mapping above is the single source of truth — implement it in one place (`src/state/genres.ts` mirror of Rust constants) with a unit test (doc 08).

## States & feedback

- Loading: card-deal shimmer; never block > a few seconds without a cancel/retry affordance.
- Empty/relaxed pool: subtle *"Expanded pool slightly to find 3 matches"* badge (doc 04), or guidance (widen era, un-banish a genre).
- No token / offline / TMDB error: inline panel with the fix (open Settings, retry), no modal traps.
- Every reveal offers **Watched / Veto / Save** so exclusions (doc 03) are always one click.

## Accessibility & motion

- Full keyboard play: tab/arrow navigation, Enter/Space to banish/flip, visible focus rings, ARIA labels on cards (`role=button`, `aria-pressed` for banished).
- `prefers-reduced-motion`: flips/tilts degrade to fades; no essential info conveyed by motion or color alone.
- Contrast: clue text and badges readable on card backs; poster never the only carrier of the title (text title always present on reveal).

## Visual direction

Dark, cinematic, tactile: deep charcoal backdrop, warm accent (amber/gold), card backs with subtle pattern + clue typography, poster-forward reveal. CSS 3D transforms only (60 fps); hover tilt capped and disabled on reduced-motion.
