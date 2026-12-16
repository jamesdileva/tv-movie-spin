import { describe, expect, it } from "vitest";
import {
  canFlipCard,
  canMulligan,
  chooseFlip,
  clueKey,
  createFlipState,
  flipCard,
  useMulligan,
} from "./reveal";

const A = clueKey("movie", 1);
const B = clueKey("tv", 2);
const C = clueKey("movie", 3);

describe("flip state machine", () => {
  it("keys cards by media + id", () => {
    expect(clueKey("movie", 27205)).toBe("movie:27205");
    expect(clueKey("tv", 27205)).not.toBe(clueKey("movie", 27205));
  });

  it("first flip allowed, second blocked until mulligan", () => {
    const s0 = createFlipState();
    expect(canFlipCard(s0, A)).toBe(true);

    const s1 = flipCard(s0, A);
    expect(s1.revealedKey).toBe(A);
    expect(canFlipCard(s1, A)).toBe(false);
    expect(canFlipCard(s1, B)).toBe(false);
    expect(flipCard(s1, B)).toBe(s1);
    expect(canMulligan(s1)).toBe(true);
  });

  it("mulligan spends exactly once and kills the first card", () => {
    const s1 = flipCard(createFlipState(), A);
    const s2 = useMulligan(s1);
    expect(s2.mulliganUsed).toBe(true);
    expect(s2.revealedKey).toBeNull();
    expect(s2.deadKeys.has(A)).toBe(true);
    expect(canFlipCard(s2, A)).toBe(false);
    expect(canFlipCard(s2, B)).toBe(true);
    expect(canMulligan(s2)).toBe(false);

    const s3 = flipCard(s2, B);
    expect(s3.revealedKey).toBe(B);
    expect(useMulligan(s3)).toBe(s3);
    expect(canFlipCard(s3, C)).toBe(false);
  });

  it("choosing locks the draw and records the choice", () => {
    const s1 = flipCard(createFlipState(), A);
    const locked = chooseFlip(s1, "watched");
    expect(locked.locked).toBe(true);
    expect(locked.chosenKey).toBe(A);
    expect(locked.chosenStatus).toBe("watched");
    expect(canFlipCard(locked, B)).toBe(false);
    expect(canMulligan(locked)).toBe(false);
    expect(chooseFlip(locked, "vetoed")).toBe(locked);
  });

  it("cannot mulligan or choose before any flip", () => {
    const s0 = createFlipState();
    expect(canMulligan(s0)).toBe(false);
    expect(useMulligan(s0)).toBe(s0);
    expect(chooseFlip(s0, "saved")).toBe(s0);
  });

  it("mulliganed card cannot be chosen after second flip", () => {
    let s = flipCard(createFlipState(), A);
    s = useMulligan(s);
    s = flipCard(s, B);
    const locked = chooseFlip(s, "saved");
    expect(locked.chosenKey).toBe(B);
    expect(locked.deadKeys.has(A)).toBe(true);
  });
});
