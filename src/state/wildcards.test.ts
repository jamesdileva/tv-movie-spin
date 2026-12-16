import { describe, expect, it } from "vitest";
import {
  dealWildcards,
  eligibleWildcards,
  isWildcardCompatible,
  togglePlayed,
} from "./wildcards";

describe("wildcard compatibility", () => {
  it("Easy Binge is never offered for Movies-only", () => {
    expect(isWildcardCompatible("easy-binge", "movie")).toBe(false);
    expect(isWildcardCompatible("easy-binge", "tv")).toBe(true);
    expect(isWildcardCompatible("easy-binge", "both")).toBe(true);
    expect(eligibleWildcards("movie").map((w) => w.id)).not.toContain(
      "easy-binge",
    );
  });

  it("Tight Pacing is never offered for TV-only", () => {
    expect(isWildcardCompatible("tight-pacing", "tv")).toBe(false);
    expect(isWildcardCompatible("tight-pacing", "movie")).toBe(true);
    expect(isWildcardCompatible("tight-pacing", "both")).toBe(true);
    expect(eligibleWildcards("tv").map((w) => w.id)).not.toContain(
      "tight-pacing",
    );
  });

  it("Critics' Darling and Crowd Pleaser work for every format", () => {
    for (const f of ["movie", "tv", "both"] as const) {
      expect(isWildcardCompatible("critics-darling", f)).toBe(true);
      expect(isWildcardCompatible("crowd-pleaser", f)).toBe(true);
    }
    expect(eligibleWildcards("both")).toHaveLength(4);
    expect(eligibleWildcards("movie")).toHaveLength(3);
    expect(eligibleWildcards("tv")).toHaveLength(3);
  });
});

describe("dealWildcards", () => {
  it("deals 2 distinct compatible cards", () => {
    const hand = dealWildcards("movie", () => 0.999);
    expect(hand).toHaveLength(2);
    expect(new Set(hand.map((w) => w.id)).size).toBe(2);
    expect(hand.every((w) => w.formats.includes("movie"))).toBe(true);
  });

  it("never deals Easy Binge in a Movies-only hand (any RNG)", () => {
    for (const rng of [() => 0, () => 0.5, () => 0.999]) {
      expect(dealWildcards("movie", rng).map((w) => w.id)).not.toContain(
        "easy-binge",
      );
      expect(dealWildcards("tv", rng).map((w) => w.id)).not.toContain(
        "tight-pacing",
      );
    }
  });
});

describe("togglePlayed", () => {
  it("plays, switches, and unplays", () => {
    expect(togglePlayed(null, "critics-darling")).toBe("critics-darling");
    expect(togglePlayed("critics-darling", "crowd-pleaser")).toBe(
      "crowd-pleaser",
    );
    expect(togglePlayed("crowd-pleaser", "crowd-pleaser")).toBeNull();
  });
});
