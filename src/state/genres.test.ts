import { describe, expect, it } from "vitest";
import {
  BANISH_MAX,
  GENRE_CARDS,
  canConfirmBanish,
  dealBanishHand,
  eligibleGenreCards,
  genreIdsForBanished,
  isRuntimeCapDisabled,
  toggleBanished,
} from "./genres";

describe("genre pool (Drama pitfall)", () => {
  it("never offers plain Drama (TMDB 18) for any format", () => {
    for (const card of GENRE_CARDS) {
      expect(card.movie).not.toContain(18);
      expect(card.tv).not.toContain(18);
      expect(card.label).not.toBe("Drama");
    }
    for (const format of ["movie", "tv", "both"] as const) {
      expect(genreIdsForBanished(format, ["sci-fi", "horror"])).not.toContain(
        18,
      );
    }
  });

  it("movies-only cards are Horror and Romance/Melodrama", () => {
    const tvIds = eligibleGenreCards("tv").map((c) => c.id);
    expect(tvIds).not.toContain("horror");
    expect(tvIds).not.toContain("romance-melodrama");
    expect(eligibleGenreCards("movie")).toHaveLength(8);
    expect(eligibleGenreCards("tv")).toHaveLength(6);
    expect(eligibleGenreCards("both")).toHaveLength(8);
  });

  it("uses per-media TMDB genre IDs", () => {
    expect(genreIdsForBanished("movie", ["sci-fi"])).toEqual([878]);
    expect(genreIdsForBanished("tv", ["sci-fi"])).toEqual([10765]);
    expect(genreIdsForBanished("both", ["sci-fi"])).toEqual([878, 10765]);
    expect(genreIdsForBanished("movie", ["action-adventure"])).toEqual([
      12, 28,
    ]);
    expect(genreIdsForBanished("tv", ["action-adventure"])).toEqual([10759]);
  });

  it("banishing Horror excludes horror from movie draws", () => {
    expect(genreIdsForBanished("movie", ["horror", "comedy"])).toEqual([
      27, 35,
    ]);
    expect(genreIdsForBanished("both", ["horror"])).toEqual([27]);
  });
});

describe("dealBanishHand", () => {
  it("deals 5 distinct eligible cards (identity shuffle with rng≈1)", () => {
    const hand = dealBanishHand("both", () => 0.999);
    expect(hand).toHaveLength(5);
    expect(new Set(hand.map((c) => c.id)).size).toBe(5);
    expect(hand.map((c) => c.id)).toEqual(
      eligibleGenreCards("both")
        .slice(0, 5)
        .map((c) => c.id),
    );
  });

  it("never deals movies-only cards for TV-only format", () => {
    const hand = dealBanishHand("tv", () => 0.5);
    expect(hand.every((c) => c.tv.length > 0)).toBe(true);
  });
});

describe("toggleBanished / canConfirmBanish", () => {
  it("toggles selection and caps at BANISH_MAX", () => {
    let selected = new Set<string>();
    selected = toggleBanished(selected, "horror");
    selected = toggleBanished(selected, "comedy");
    selected = toggleBanished(selected, "mystery");
    expect(selected.size).toBe(BANISH_MAX);
    // 4th selection is a no-op.
    expect(toggleBanished(selected, "sci-fi")).toEqual(selected);
    // Deselecting frees a slot.
    selected = toggleBanished(selected, "comedy");
    expect(selected.size).toBe(2);
    expect(canConfirmBanish(selected)).toBe(true);
  });

  it("requires 2–3 banishes to confirm (skip is the 0-banish path)", () => {
    expect(canConfirmBanish(new Set())).toBe(false);
    expect(canConfirmBanish(new Set(["horror"]))).toBe(false);
    expect(canConfirmBanish(new Set(["horror", "comedy"]))).toBe(true);
    expect(canConfirmBanish(new Set(["horror", "comedy", "mystery"]))).toBe(
      true,
    );
  });
});

describe("isRuntimeCapDisabled", () => {
  it("disables the runtime cap only for TV-only", () => {
    expect(isRuntimeCapDisabled("tv")).toBe(true);
    expect(isRuntimeCapDisabled("movie")).toBe(false);
    expect(isRuntimeCapDisabled("both")).toBe(false);
  });
});
