/**
 * Mystery-clue formatting (doc 05 step 3): card backs show ONLY
 * release year • genres • TMDB rating • runtime/seasons.
 * Genre display names differ between TMDB's movie and TV tables.
 */

export type ClueMedia = "movie" | "tv";

export interface ClueView {
  media_type: ClueMedia;
  release_year: number | null;
  genre_ids: number[];
  vote_average: number;
  runtime_or_seasons: string | null;
}

const MOVIE_GENRE_NAMES: Record<number, string> = {
  28: "Action",
  12: "Adventure",
  16: "Animated",
  35: "Comedy",
  80: "Crime",
  99: "Documentary",
  18: "Drama",
  10751: "Family",
  14: "Fantasy",
  36: "History",
  27: "Horror",
  10402: "Music",
  9648: "Mystery",
  10749: "Romance",
  878: "Sci-Fi",
  53: "Thriller",
  10752: "War",
  37: "Western",
};

const TV_GENRE_NAMES: Record<number, string> = {
  10759: "Action & Adventure",
  16: "Animated",
  35: "Comedy",
  80: "Crime",
  99: "Documentary",
  18: "Drama",
  10751: "Family",
  10762: "Kids",
  9648: "Mystery",
  10763: "News",
  10764: "Reality",
  10765: "Sci-Fi & Fantasy",
  10766: "Soap",
  10767: "Talk",
  10768: "War & Politics",
  10769: "Western",
};

export function genreLabel(media: ClueMedia, id: number): string | undefined {
  return (media === "tv" ? TV_GENRE_NAMES : MOVIE_GENRE_NAMES)[id];
}

export function genreNamesForClue(
  media: ClueMedia,
  ids: number[],
  max = 3,
): string[] {
  return ids
    .map((id) => genreLabel(media, id))
    .filter((name): name is string => name !== undefined)
    .slice(0, max);
}

/** The four clue lines rendered on a face-down card back. */
export function formatClueLines(clue: ClueView): string[] {
  const genres = genreNamesForClue(clue.media_type, clue.genre_ids);
  return [
    clue.release_year !== null ? String(clue.release_year) : "Year unknown",
    genres.length > 0 ? genres.join(" • ") : "Genres unknown",
    `Rating ${clue.vote_average.toFixed(1)}`,
    clue.runtime_or_seasons ??
      (clue.media_type === "tv" ? "Seasons unknown" : "Runtime unknown"),
  ];
}
