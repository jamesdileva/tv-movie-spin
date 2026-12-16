# Standalone App Blueprint: Card-Draw US Movie & TV Roulette

**Target Experience:** *Slay the Spire* card drafting meets a strictly curated, zero-scroll US hit watch picker. Eliminate 30-minute streaming catalog paralysis by playing a 15-second card hand that spits out one guaranteed, high-rated, mainstream US movie or TV show.  
**Delivery Target:** Single standalone, locally run Windows `.exe` (no browser tabs, no cloud accounts, zero background services).

---

## 1. Recommended Tech Stack & `.exe` Packaging

### Option A: Tauri v2 (Rust Backend + Lightweight Web Frontend) — *Recommended for Card Animations*
* **Why It Fits:** Smooth 60fps CSS 3D card-flip animations, hover tilts, and "banish burn" transitions are effortless in HTML/CSS/JS, while Tauri compiles down to a **~5–8 MB standalone `.exe`** using Windows' built-in Edge WebView2 runtime (`~30–40 MB` RAM when open, `0 MB` when closed).
* **Local Cache:** Embedded `rusqlite` (SQLite) + local JSON/poster image cache in `%LocalAppData%\CardRoulette\`.

### Option B: C# (.NET 8/9) + WPF / WinUI 3 (Self-Contained Single `.exe`)
* **Why It Fits:** Pure native Windows stack if you already use C# for your other utilities. Compiles via `dotnet publish -r win-x64 --self-contained true -p:PublishSingleFile=true` into a single portable `.exe`.

---

## 2. Core Curation Rules (Zero Foreign Filler / Zero Duds)

To ensure the randomizer *only* surfaces widely recognized, high-rated US hits rather than obscure foreign dramas or low-budget filler, enforce hard baseline filters at the data layer:

* **Strict Origin & Language Gate:**
  * `with_origin_country=US`
  * `with_original_language=en`
* **Mainstream Popularity Floor (Anti-Obscurity):**
  * **Movies:** `vote_count.gte=1500` (eliminates indie/festival obscurities while keeping every real theatrical/streaming hit).
  * **TV Shows:** `vote_count.gte=500` (TV has fewer TMDB votes per title than movies, so 500+ cleanly captures mainstream US series).
* **Quality Floor:**
  * Baseline `vote_average.gte=7.0` (raised to `8.0+` if the *"Critics' Darling"* modifier card is played).
* **Already-Watched / Veto Memory:**
  * Store a local `seen_or_vetoed` table in SQLite so the randomizer never deals you a show you've already watched or permanently dismissed.

---

## 3. Minimal UI & Game Loop (Zero Bloat)

### Top Control Bar (Strictly 3 Controls)
1. **Format Toggle:** `Movies` | `TV Shows` | `Both`
2. **Era Selector:** `All Eras` | `2020s` | `2010s` | `2000s` | `90s & Older` (or compact two-handle year slider)
3. **Movie Runtime Cap:** `Any Length` | `Under 2 Hours` (automatically disabled when `TV Shows` is selected)

### The 4-Step 15-Second Draft Loop
1. **Step 1 — The "Banish" Hand (5 Genre Cards):**
   * Deal 5 random genre/vibe cards from your enabled pool (`Sci-Fi`, `Crime/Thriller`, `Comedy`, `Action/Adventure`, `Horror`, `Animated`, `Mystery`).
   * Click **2 or 3 cards to Banish** them with a quick dissolve/burn animation—removing those genre IDs from tonight's query (`without_genres=...`).
2. **Step 2 — Optional Wildcard Modifiers (Deal 2, Play 0 or 1):**
   * **Critics' Darling:** Raises rating floor to `8.0+`.
   * **Easy Binge (TV):** Restricts TV draws to `1–3 seasons` (no 12-season commitments).
   * **Tight Pacing (Movies):** Caps runtime at `<= 115 minutes`.
   * **Crowd Pleaser:** Raises vote count floor to `5,000+` for undeniable blockbusters.
3. **Step 3 — The 3-Card Mystery Draw:**
   * Query the filtered pool, pick 3 distinct titles from randomized result pages, and deal **3 face-down mystery cards**.
   * The card backs show *only* cryptic clues: **Release Year • Genres • TMDB Rating • Runtime/Seasons** (no title or poster yet).
4. **Step 4 — Flip & Commit (1 Mulligan Rule):**
   * Click one card to flip it over and reveal the **Poster, Title, 2-Sentence Hook, YouTube Trailer link, and US Streaming Providers** (Netflix, Max, Hulu, Prime, Disney+, Apple TV+).
   * Includes **1 Mulligan button** to flip a second card if you've already seen the first—after that, you lock in and watch.

---

## 4. TMDB API Query Architecture & Local Caching

Use the free **TMDB API v3** (`api.themoviedb.org/3`) with a local SQLite cache so repeated draws are instantaneous (`< 5ms`) and work offline once cached:

```http
GET https://api.themoviedb.org/3/discover/movie
  ?api_key={USER_TMDB_KEY}
  &with_origin_country=US
  &with_original_language=en
  &vote_count.gte=1500
  &vote_average.gte=7.0
  &primary_release_date.gte=2010-01-01
  &primary_release_date.lte=2019-12-31
  &without_genres=10749,18
  &sort_by=popularity.desc
  &page={RANDOM_PAGE_1_TO_15}
```

* **US Streaming Availability Lookup:** Once a card is flipped, call `/movie/{id}/watch/providers` (or `/tv/{id}/watch/providers`) and read `results.US.flatrate` to display exact subscription icons (e.g., *Streaming on Max & Hulu*).
* **Smart Page Randomization:** First fetch `page=1` to read `total_pages` (capped at `min(total_pages, 20)` so you stay in the top ~400 most popular US titles matching your filters), then pick a random page `1..N` and random index `0..19`.

---

## 5. SQLite Local Schema (`roulette.db`)

```sql
CREATE TABLE cached_titles (
    tmdb_id INTEGER NOT NULL,
    media_type TEXT NOT NULL, -- 'movie' or 'tv'
    title TEXT NOT NULL,
    release_year INTEGER,
    vote_average REAL,
    vote_count INTEGER,
    runtime_or_seasons TEXT,
    genre_ids TEXT, -- JSON array e.g. '[878, 53]'
    overview TEXT,
    poster_path TEXT,
    us_providers TEXT, -- JSON array e.g. '["Netflix", "Max"]'
    cached_at TEXT DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (tmdb_id, media_type)
);

CREATE TABLE user_history (
    tmdb_id INTEGER NOT NULL,
    media_type TEXT NOT NULL,
    status TEXT NOT NULL, -- 'watched', 'vetoed', 'saved'
    updated_at TEXT DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (tmdb_id, media_type)
);
```

---

## 6. Pitfalls & Caveats

1. **Over-Filtering Into Zero Results:**
   * *Problem:* Combining a narrow decade (e.g., `1990s`), `Horror`, `Under 2 Hours`, and `vote_count >= 5000` can return `0` matching titles.
   * *Mitigation:* If a query returns `< 3` titles, automatically relax `vote_count.gte` by 50% in a single silent fallback pass and display a subtle badge (*"Expanded pool slightly to find 3 matches"*).
2. **TV Shows Marked as `Drama` (`18`) By Default:**
   * *Problem:* Nearly 80% of prestige US TV shows (*Breaking Bad*, *Severance*, *The Last of Us*) carry `Drama` alongside `Sci-Fi` or `Crime` on TMDB. Banishing `Drama` globally would accidentally wipe out almost all good TV shows.
   * *Mitigation:* Exclude pure `Drama` from the Movie banish hand or map user-facing Genre Cards to smart combinations (e.g., only exclude `Drama` when `TV Shows` is *not* selected, or replace generic "Drama" with **"Romance/Melodrama"**).
3. **API Key Distribution in a Local `.exe`:**
   * *Problem:* Hardcoding a personal TMDB API key inside a distributed binary can hit rate limits if shared.
   * *Mitigation:* Allow pasting a free TMDB Read Access Token in a one-time Settings modal (saved in local config) or bundle an obfuscated personal key for private local builds.

---

## 7. Phased Build Roadmap

* **V1 (Weekend Playable `.exe`):** TMDB `discover` fetcher + SQLite cache + 5-card Genre Banish + 3-card Mystery Flip + Watched/Veto list.
* **V2:** US Streaming Provider badges (`flatrate` lookup), 1-Mulligan rule, and Wildcard Modifier cards.
* **V3:** Offline pre-warm mode (one click caches the top 1,000 US Movies & TV Shows locally so the `.exe` works with zero internet).
