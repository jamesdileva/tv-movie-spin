import { describe, expect, it } from "vitest";
import { formatClueLines, genreLabel, genreNamesForClue } from "./mystery";

describe("genreLabel", () => {
  it("uses per-media TMDB genre names", () => {
    expect(genreLabel("movie", 878)).toBe("Sci-Fi");
    expect(genreLabel("tv", 10765)).toBe("Sci-Fi & Fantasy");
    expect(genreLabel("movie", 28)).toBe("Action");
    expect(genreLabel("tv", 10759)).toBe("Action & Adventure");
    expect(genreLabel("tv", 878)).toBeUndefined();
    expect(genreLabel("movie", 999999)).toBeUndefined();
  });

  it("caps clue genres at 3 and drops unknown IDs", () => {
    expect(genreNamesForClue("movie", [28, 878, 12, 53, 999999])).toEqual([
      "Action",
      "Sci-Fi",
      "Adventure",
    ]);
  });
});

describe("formatClueLines", () => {
  it("renders year • genres • rating • runtime for a movie", () => {
    const lines = formatClueLines({
      media_type: "movie",
      release_year: 2010,
      genre_ids: [28, 878, 12],
      vote_average: 8.4,
      runtime_or_seasons: "148 min",
    });
    expect(lines).toEqual([
      "2010",
      "Action • Sci-Fi • Adventure",
      "Rating 8.4",
      "148 min",
    ]);
  });

  it("renders seasons for TV and fallbacks for missing data", () => {
    expect(
      formatClueLines({
        media_type: "tv",
        release_year: null,
        genre_ids: [18, 9648],
        vote_average: 8.36,
        runtime_or_seasons: null,
      }),
    ).toEqual([
      "Year unknown",
      "Drama • Mystery",
      "Rating 8.4",
      "Seasons unknown",
    ]);

    expect(
      formatClueLines({
        media_type: "movie",
        release_year: 1999,
        genre_ids: [],
        vote_average: 7.0,
        runtime_or_seasons: null,
      })[3],
    ).toBe("Runtime unknown");
  });
});
