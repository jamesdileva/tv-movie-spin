/**
 * Wildcard modifiers (doc 05 step 2): deal 2, play 0–1.
 * Format compatibility is enforced at deal time — Easy Binge is
 * TV-only (never dealt for Movies), Tight Pacing is movies-only
 * (never dealt for TV Shows); Both can receive any of them.
 */

import type { FormatFilter } from "./genres";

export type ModifierId =
  "critics-darling" | "easy-binge" | "tight-pacing" | "crowd-pleaser";

export interface WildcardDef {
  id: ModifierId;
  label: string;
  blurb: string;
  formats: FormatFilter[];
}

export const WILDCARDS: WildcardDef[] = [
  {
    id: "critics-darling",
    label: "Critics' Darling",
    blurb: "Rating floor raised to 8.0+",
    formats: ["movie", "tv", "both"],
  },
  {
    id: "easy-binge",
    label: "Easy Binge",
    blurb: "TV shows of 1–3 seasons only",
    formats: ["tv", "both"],
  },
  {
    id: "tight-pacing",
    label: "Tight Pacing",
    blurb: "Movies of 115 minutes or less",
    formats: ["movie", "both"],
  },
  {
    id: "crowd-pleaser",
    label: "Crowd Pleaser",
    blurb: "5,000+ votes — undeniable hits",
    formats: ["movie", "tv", "both"],
  },
];

export const WILDCARD_HAND_SIZE = 2;

export function isWildcardCompatible(
  id: ModifierId,
  format: FormatFilter,
): boolean {
  return WILDCARDS.some((w) => w.id === id && w.formats.includes(format));
}

export function eligibleWildcards(format: FormatFilter): WildcardDef[] {
  return WILDCARDS.filter((w) => w.formats.includes(format));
}

/** Fisher–Yates deal with injectable RNG (deterministic in tests). */
export function dealWildcards(
  format: FormatFilter,
  rng: () => number = Math.random,
  handSize: number = WILDCARD_HAND_SIZE,
): WildcardDef[] {
  const pool = [...eligibleWildcards(format)];
  for (let i = pool.length - 1; i > 0; i--) {
    const j = Math.floor(rng() * (i + 1));
    [pool[i], pool[j]] = [pool[j], pool[i]];
  }
  return pool.slice(0, handSize);
}

/** Clicking the played card unplays it; clicking another switches. */
export function togglePlayed(
  current: ModifierId | null,
  clicked: ModifierId,
): ModifierId | null {
  return current === clicked ? null : clicked;
}
