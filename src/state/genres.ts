/**
 * Genre-card pool + banish selection rules (doc 05).
 *
 * TMDB genre IDs differ between movies and TV (e.g. Sci-Fi is 878 for
 * movies but 10765 "Sci-Fi & Fantasy" for TV), so each card carries
 * per-media ID lists. Plain Drama (18) is NEVER offered: most prestige
 * TV carries Drama alongside another genre, so banishing it would wipe
 * out the good stuff. Horror and Romance/Melodrama are movies-only
 * (TV has no Horror genre ID, and TV romance is Drama by another name).
 */

export type FormatFilter = "movie" | "tv" | "both";

export interface GenreCardDef {
  id: string;
  label: string;
  /** TMDB genre IDs for movies (empty = not offered for movies). */
  movie: number[];
  /** TMDB genre IDs for TV (empty = not offered for TV). */
  tv: number[];
}

export const GENRE_CARDS: GenreCardDef[] = [
  { id: "sci-fi", label: "Sci-Fi", movie: [878], tv: [10765] },
  {
    id: "crime-thriller",
    label: "Crime / Thriller",
    movie: [80, 53],
    tv: [80],
  },
  { id: "comedy", label: "Comedy", movie: [35], tv: [35] },
  {
    id: "action-adventure",
    label: "Action / Adventure",
    movie: [28, 12],
    tv: [10759],
  },
  { id: "horror", label: "Horror", movie: [27], tv: [] },
  { id: "animated", label: "Animated", movie: [16], tv: [16] },
  { id: "mystery", label: "Mystery", movie: [9648], tv: [9648] },
  {
    id: "romance-melodrama",
    label: "Romance / Melodrama",
    movie: [10749],
    tv: [],
  },
];

export const BANISH_MIN = 2;
export const BANISH_MAX = 3;
export const BANISH_HAND_SIZE = 5;

/** Cards that can be dealt for the selected format. */
export function eligibleGenreCards(format: FormatFilter): GenreCardDef[] {
  return GENRE_CARDS.filter((c) =>
    format === "movie"
      ? c.movie.length > 0
      : format === "tv"
        ? c.tv.length > 0
        : c.movie.length > 0 || c.tv.length > 0,
  );
}

/** TMDB genre IDs to send as `without_genres` for the chosen banishes. */
export function genreIdsForBanished(
  format: FormatFilter,
  banishedIds: Iterable<string>,
): number[] {
  const wanted = new Set(banishedIds);
  const ids = new Set<number>();
  for (const card of GENRE_CARDS) {
    if (!wanted.has(card.id)) continue;
    if (format === "movie" || format === "both") {
      card.movie.forEach((id) => ids.add(id));
    }
    if (format === "tv" || format === "both") {
      card.tv.forEach((id) => ids.add(id));
    }
  }
  return [...ids].sort((a, b) => a - b);
}

/**
 * Deal a hand of `BANISH_HAND_SIZE` distinct cards using Fisher–Yates
 * with an injectable RNG (deterministic in tests).
 */
export function dealBanishHand(
  format: FormatFilter,
  rng: () => number = Math.random,
  handSize: number = BANISH_HAND_SIZE,
): GenreCardDef[] {
  const pool = [...eligibleGenreCards(format)];
  for (let i = pool.length - 1; i > 0; i--) {
    const j = Math.floor(rng() * (i + 1));
    [pool[i], pool[j]] = [pool[j], pool[i]];
  }
  return pool.slice(0, handSize);
}

/** Toggle a card in the banished set; selecting a 4th card is a no-op. */
export function toggleBanished(
  selected: ReadonlySet<string>,
  cardId: string,
): Set<string> {
  const next = new Set(selected);
  if (next.has(cardId)) {
    next.delete(cardId);
  } else if (next.size < BANISH_MAX) {
    next.add(cardId);
  }
  return next;
}

export function canConfirmBanish(selected: ReadonlySet<string>): boolean {
  return selected.size >= BANISH_MIN && selected.size <= BANISH_MAX;
}

/** Runtime cap only applies to movies (doc 05). */
export function isRuntimeCapDisabled(format: FormatFilter): boolean {
  return format === "tv";
}
